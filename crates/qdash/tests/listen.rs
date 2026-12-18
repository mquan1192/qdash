//! The listener's per-connection limits on loopback (R0 security review M1):
//! a half-open request or an idle socket is closed after the header timeout,
//! a request head larger than the buffer gets `431` without being buffered,
//! a slow body gets `408`, and the connection cap holds further clients back.
//! Short limits keep the whole file well under 5 s.

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Bytes;
use axum::extract::ConnectInfo;
use axum::routing::{get, post};
use qdash::serve::{Limits, listen};

const LIMITS: Limits = Limits {
    header_read: Duration::from_millis(300),
    request: Duration::from_millis(300),
    max_buf: 16 * 1024,
    max_connections: 2,
};

/// Starts the listener on a free loopback port in its own runtime thread.
fn start() -> SocketAddr {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async move {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            tx.send(listener.local_addr().unwrap()).unwrap();
            let app = Router::new()
                .route(
                    "/",
                    get(|ConnectInfo(peer): ConnectInfo<SocketAddr>| async move {
                        format!("peer {}", peer.ip())
                    }),
                )
                .route(
                    "/echo",
                    post(|body: Bytes| async move { body.len().to_string() }),
                );
            listen(listener, app, LIMITS, std::future::pending()).await;
        });
    });
    rx.recv().unwrap()
}

fn connect(addr: SocketAddr) -> TcpStream {
    let s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    s
}

/// Reads until the server closes the connection; returns what it sent and
/// how long that took. Panics if the socket is still open after 3 s.
fn read_to_close(s: &mut TcpStream) -> (String, Duration) {
    let start = Instant::now();
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        match s.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => out.extend_from_slice(&buf[..n]),
            Err(e) if e.kind() == ErrorKind::ConnectionReset => break,
            Err(e) => panic!("connection still open after {:?}: {e}", start.elapsed()),
        }
    }
    (String::from_utf8_lossy(&out).into_owned(), start.elapsed())
}

#[test]
fn half_open_and_idle_connections_are_closed() {
    let addr = start();
    // Unfinished request head.
    let mut half = connect(addr);
    half.write_all(b"GET / HTTP/1.1\r\nHost: x\r\nX-Slow: a")
        .unwrap();
    // A socket that never sends anything.
    let mut idle = connect(addr);
    let (_, waited) = read_to_close(&mut half);
    assert!(waited < Duration::from_secs(2), "{waited:?}");
    let (sent, waited) = read_to_close(&mut idle);
    assert!(waited < Duration::from_secs(2), "{waited:?}");
    assert!(!sent.contains("200 OK"), "{sent}");

    // A normal request still works, sees its peer, and the keep-alive
    // connection is closed once it sits idle.
    let mut ok = connect(addr);
    ok.write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
    let (sent, waited) = read_to_close(&mut ok);
    assert!(sent.starts_with("HTTP/1.1 200 OK"), "{sent}");
    assert!(sent.ends_with("peer 127.0.0.1"), "{sent}");
    assert!(waited < Duration::from_secs(2), "{waited:?}");
}

#[test]
fn large_heads_are_refused_without_buffering_them() {
    let addr = start();
    let mut s = connect(addr);
    s.write_all(b"GET / HTTP/1.1\r\nHost: x\r\nX-Big: ")
        .unwrap();
    // Four times the buffer, never finished: the server answers 431 after
    // reading at most `max_buf` and closes; the rest is never read.
    let chunk = vec![b'a'; 8 * 1024];
    let mut written = 0;
    for _ in 0..8 {
        match s.write_all(&chunk) {
            Ok(()) => written += chunk.len(),
            Err(_) => break,
        }
    }
    assert!(written >= LIMITS.max_buf, "{written}");
    let (sent, _) = read_to_close(&mut s);
    assert!(
        sent.starts_with("HTTP/1.1 431 "),
        "expected 431, got {sent:?}"
    );
}

#[test]
fn slow_bodies_time_out() {
    let addr = start();
    let mut s = connect(addr);
    s.write_all(b"POST /echo HTTP/1.1\r\nHost: x\r\nContent-Length: 100\r\n\r\nx")
        .unwrap();
    let (sent, waited) = read_to_close(&mut s);
    assert!(sent.starts_with("HTTP/1.1 408 "), "{sent:?}");
    assert!(waited < Duration::from_secs(2), "{waited:?}");
}

#[test]
fn the_connection_cap_holds_further_clients_back() {
    let addr = start();
    // Two silent sockets take both slots ...
    let mut a = connect(addr);
    let mut b = connect(addr);
    std::thread::sleep(Duration::from_millis(50));
    // ... so a third client is answered only when the header timeout has
    // freed a slot, not at once.
    let start = Instant::now();
    let mut c = connect(addr);
    c.write_all(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
        .unwrap();
    let (sent, _) = read_to_close(&mut c);
    let waited = start.elapsed();
    assert!(sent.starts_with("HTTP/1.1 200 OK"), "{sent}");
    assert!(waited >= Duration::from_millis(200), "{waited:?}");
    read_to_close(&mut a);
    read_to_close(&mut b);
}
