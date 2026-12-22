//! The shared client against a local test server on
//! 127.0.0.1 (no real network): limits, redirects, ETag, error kinds.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use qdash_data::http::{BodyLimit, ErrorKind, Http, HttpOptions, Request};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// One canned answer.
#[derive(Clone)]
struct Reply {
    delay: Duration,
    head: String,
    body: Vec<u8>,
}

impl Reply {
    fn ok(body: &[u8]) -> Self {
        Self::status(200, &[], body)
    }

    fn status(code: u16, headers: &[(&str, &str)], body: &[u8]) -> Self {
        let mut head = format!(
            "HTTP/1.1 {code} X\r\ncontent-length: {}\r\nconnection: close\r\n",
            body.len()
        );
        for (k, v) in headers {
            head.push_str(&format!("{k}: {v}\r\n"));
        }
        Self {
            delay: Duration::ZERO,
            head,
            body: body.to_vec(),
        }
    }

    /// A body without a length, ended by closing the connection.
    fn close_delimited(body: &[u8]) -> Self {
        Self {
            delay: Duration::ZERO,
            head: "HTTP/1.1 200 OK\r\nconnection: close\r\n".to_owned(),
            body: body.to_vec(),
        }
    }

    fn after(mut self, d: Duration) -> Self {
        self.delay = d;
        self
    }
}

type Handler = Arc<dyn Fn(&str) -> Reply + Send + Sync>;

/// A tiny HTTP/1.1 server; records every request head.
struct Server {
    base: String,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Server {
    async fn start(handler: impl Fn(&str) -> Reply + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let handler: Handler = Arc::new(handler);
        let log = seen.clone();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    return;
                };
                let handler = handler.clone();
                let log = log.clone();
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 1024];
                    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        match sock.read(&mut chunk).await {
                            Ok(0) | Err(_) => return,
                            Ok(n) => buf.extend_from_slice(&chunk[..n]),
                        }
                    }
                    let head = String::from_utf8_lossy(&buf).into_owned();
                    log.lock().unwrap().push(head.clone());
                    let reply = handler(&head);
                    tokio::time::sleep(reply.delay).await;
                    let _ = sock.write_all(reply.head.as_bytes()).await;
                    let _ = sock.write_all(b"\r\n").await;
                    let _ = sock.write_all(&reply.body).await;
                    let _ = sock.shutdown().await;
                });
            }
        });
        Self { base, seen }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    fn requests(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }
}

fn client(opts: HttpOptions) -> Http {
    Http::with_roots(
        HttpOptions {
            allow_loopback_http: true,
            ..opts
        },
        rustls::RootCertStore::empty(),
    )
}

fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim().eq_ignore_ascii_case(name).then(|| v.trim())
    })
}

#[tokio::test]
async fn get_sends_user_agent_and_returns_status_body_etag() {
    let srv = Server::start(|head| {
        if header(head, "if-none-match") == Some("\"v1\"") {
            Reply::status(304, &[("etag", "\"v1\"")], b"")
        } else {
            Reply::status(200, &[("etag", "\"v1\"")], b"hello")
        }
    })
    .await;
    let http = client(HttpOptions::default());
    let r = http.get(&srv.url("/a.js")).await.unwrap();
    assert_eq!((r.status, &r.body[..]), (200, &b"hello"[..]));
    assert_eq!(r.etag.as_deref(), Some("\"v1\""));
    let head = &srv.requests()[0];
    assert!(head.starts_with("GET /a.js HTTP/1.1"));
    assert_eq!(
        header(head, "user-agent"),
        Some(concat!("qdash/", env!("CARGO_PKG_VERSION")))
    );

    let r = http
        .send(Request::get(&srv.url("/a.js")).if_none_match(Some("\"v1\"")))
        .await
        .unwrap();
    assert_eq!(r.status, 304);
}

#[tokio::test]
async fn plain_http_only_for_a_local_request() {
    let srv = Server::start(|_| Reply::ok(b"ok")).await;
    // the production client: no loopback exception
    let http = Http::with_roots(HttpOptions::default(), rustls::RootCertStore::empty());
    let refused = http.get(&srv.url("/healthz")).await.unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::Url);
    assert!(srv.requests().is_empty());
    // a check marked local (QHOME_LOCAL_<ID>) may use plain http
    let r = http
        .send(Request::get(&srv.url("/healthz")).local(true))
        .await
        .unwrap();
    assert_eq!(r.status, 200);
    // still no credentials in the URL
    let creds = srv.url("/healthz").replace("http://", "http://u:p@");
    let err = http
        .send(Request::get(&creds).local(true))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Url);
    // and never another scheme
    let err = http
        .send(Request::get("ftp://example.org/").local(true))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Url);
}

#[tokio::test]
async fn redirects_are_returned_not_followed_by_default() {
    let target = Server::start(|_| Reply::ok(b"should never be read")).await;
    let location = target.url("/plain-http");
    let srv = Server::start(move |_| Reply::status(302, &[("location", &location)], b"")).await;
    let http = client(HttpOptions::default());
    let r = http.get(&srv.url("/moved")).await.unwrap();
    assert_eq!(r.status, 302);
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(
        target.requests().is_empty(),
        "the redirect target was contacted"
    );
}

#[tokio::test]
async fn total_timeout_covers_slow_headers() {
    let srv = Server::start(|_| Reply::ok(b"late").after(Duration::from_secs(5))).await;
    let http = client(HttpOptions {
        timeout: Duration::from_millis(200),
        ..HttpOptions::default()
    });
    let started = std::time::Instant::now();
    let err = http.get(&srv.url("/slow")).await.unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Timeout);
    assert!(started.elapsed() < Duration::from_secs(2));
    // A per-request limit (health: 5 s) overrides the default.
    let err = client(HttpOptions::default())
        .send(Request::get(&srv.url("/slow")).timeout(Duration::from_millis(100)))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Timeout);
}

#[tokio::test]
async fn refused_connection_is_connect() {
    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let err = client(HttpOptions::default())
        .get(&format!("http://127.0.0.1:{port}/"))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Connect, "{err}");
    assert_eq!(err.kind().key(), "connect");
}

#[tokio::test]
async fn body_cap_with_and_without_a_length() {
    let big = vec![b'x'; 4096];
    let sized = big.clone();
    let srv = Server::start(move |head| {
        if head.starts_with("GET /sized") {
            Reply::ok(&sized)
        } else {
            Reply::close_delimited(&sized)
        }
    })
    .await;
    let http = client(HttpOptions {
        max_body: 1024,
        ..HttpOptions::default()
    });
    for path in ["/sized", "/unsized"] {
        let err = http.get(&srv.url(path)).await.unwrap_err();
        assert_eq!(err.kind(), ErrorKind::TooLarge, "{path}");
    }
    // Health reads at most N bytes and drops them: not an error.
    let r = http
        .send(Request::get(&srv.url("/unsized")).body(BodyLimit::Discard(1024)))
        .await
        .unwrap();
    assert_eq!((r.status, r.body.len()), (200, 0));
    let r = http
        .send(Request::get(&srv.url("/sized")).body(BodyLimit::Keep(big.len())))
        .await
        .unwrap();
    assert_eq!(r.body.len(), big.len());
}

#[tokio::test]
async fn a_request_may_name_its_own_agent() {
    let srv = Server::start(|_| Reply::ok(b"")).await;
    let http = client(HttpOptions::default());
    let url = srv.url("/");
    http.send(Request::get(&url).user_agent("Mozilla/5.0 (x)"))
        .await
        .unwrap();
    assert_eq!(
        header(&srv.requests()[0], "user-agent"),
        Some("Mozilla/5.0 (x)")
    );
    let err = http
        .send(Request::get(&url).user_agent("a\r\nb: c"))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Url);
}

#[tokio::test]
async fn same_site_follows_only_redirects_that_stay() {
    let other = Server::start(|_| Reply::ok(b"should never be read")).await;
    let away = other.url("/x");
    let srv = Server::start(move |head| {
        let to = |l: &str| Reply::status(301, &[("location", l)], b"");
        match head.split(' ').nth(1).unwrap() {
            "/moved" => to("/new"),
            "/new" => Reply::ok(b"here"),
            "/away" => to(&away),
            "/scheme-relative" => to("//evil.example/"),
            "/loop" => to("/loop"),
            _ => Reply::status(404, &[], b""),
        }
    })
    .await;
    let http = client(HttpOptions::default());
    let get = async |path: &str| {
        let url = srv.url(path);
        http.send(Request::get(&url).same_site()).await.unwrap()
    };
    let r = get("/moved").await;
    assert_eq!((r.status, &r.body[..]), (200, &b"here"[..]));
    for path in ["/away", "/scheme-relative"] {
        let r = get(path).await;
        assert_eq!(r.status, 301, "{path}");
        let err = r.ok().unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Http);
        assert!(err.detail().contains("redirect to"), "{err}");
    }
    assert!(other.requests().is_empty(), "another host was contacted");
    let before = srv.requests().len();
    assert_eq!(get("/loop").await.status, 301);
    assert_eq!(srv.requests().len() - before, 4, "the first and 3 hops");
}

#[tokio::test]
async fn https_to_a_server_that_is_not_tls_is_a_tls_error() {
    // Answers plain text at once, before any TLS handshake.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let _ = sock.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n").await;
            let _ = sock.shutdown().await;
        }
    });
    let err = client(HttpOptions::default())
        .get(&format!("https://127.0.0.1:{port}/"))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Tls, "{err}");
    assert_eq!(err.kind().health_reason(), "tls");
}
