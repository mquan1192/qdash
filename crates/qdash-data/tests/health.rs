//! The health scheduler against a local server on 127.0.0.1 (RQ-08): the
//! first round sets up, slow, down and the login door's 401 directly; an
//! app that is never checked stays unknown and keeps the checker "starting".
//! The hysteresis rules themselves are unit tests in `src/health.rs`.

use std::time::Duration;

use qdash_data::clock::{SystemClock, Zone};
use qdash_data::health::{Health, State, Target};
use qdash_data::http::{Http, HttpOptions};
use qdash_data::hub::Hub;
use qdash_data::store::Store;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            tokio::spawn(async move {
                let mut buf = vec![0u8; 2048];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let head = String::from_utf8_lossy(&buf[..n]).into_owned();
                let path = head.split_whitespace().nth(1).unwrap_or("/").to_owned();
                let code = match path.as_str() {
                    "/slow" => {
                        tokio::time::sleep(Duration::from_millis(1100)).await;
                        200
                    }
                    "/err" => 500,
                    "/login" => 401,
                    _ => 200,
                };
                let reply = format!(
                    "HTTP/1.1 {code} X\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok"
                );
                let _ = socket.write_all(reply.as_bytes()).await;
            });
        }
    });
    format!("http://{addr}")
}

fn target(id: &str, url: String) -> Target {
    Target {
        id: id.to_owned(),
        url,
        expect: None,
        interval: Duration::from_secs(60),
        timeout: Duration::from_secs(5),
        slow_ms: 1000,
        local: false,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn first_round_sets_each_state_and_the_json_shape() {
    let base = serve().await;
    let clock = SystemClock::shared();
    let http = Http::new(HttpOptions {
        allow_loopback_http: true,
        ..HttpOptions::default()
    });
    let store = Store::new(&std::env::temp_dir().join("qdash-health-test-no-dir/none"));
    let hub = Hub::new(clock.clone(), http.clone(), store, Zone::from_minutes(420));
    let health = Health::new(clock, http);
    let targets = vec![
        target("fast", format!("{base}/ok")),
        target("slow", format!("{base}/slow")),
        target("broken", format!("{base}/err")),
        target("door", format!("{base}/login")),
        target("never", format!("{base}/ok")),
    ];
    health.apply(
        &hub,
        targets,
        Duration::from_secs(60),
        &["never".to_owned()],
    );

    let mut status = health.status();
    for _ in 0..100 {
        status = health.status();
        if status
            .services
            .iter()
            .filter(|s| s.checked_at.is_some())
            .count()
            == 4
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let state = |id: &str| status.service(id).map(|s| s.state);
    assert_eq!(state("fast"), Some(State::Up));
    assert_eq!(state("slow"), Some(State::Slow));
    assert_eq!(state("broken"), Some(State::Down));
    assert_eq!(state("door"), Some(State::Up), "401 is a login door: up");
    assert_eq!(state("never"), Some(State::Unknown));
    assert_eq!(status.service("broken").unwrap().reason, Some("status"));
    assert!(status.service("slow").unwrap().latency_ms.unwrap() >= 1000);
    assert_eq!(status.checker.state, "starting");
    assert_eq!(
        (
            status.summary.total,
            status.summary.up,
            status.summary.slow,
            status.summary.down,
            status.summary.unknown
        ),
        (5, 2, 1, 1, 1)
    );

    let json = serde_json::to_value(&status).unwrap();
    let broken = &json["services"][2];
    assert_eq!(broken["reason"], "status");
    assert!(
        json["services"][0].get("reason").is_none(),
        "reason only when down"
    );
    assert!(
        json["services"][0].get("last_state").is_none(),
        "last_state only when stale"
    );
    hub.shutdown();
}
