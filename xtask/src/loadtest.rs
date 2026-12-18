//! `cargo xtask loadtest [--binary PATH] [--json PATH] [--require]`: RSS
//! (`VmRSS`, `VmHWM` from `/proc/<pid>/status`) and p95 latency gates on the
//! release binary (ARCHITECTURE-D0 § 9, RQ-07 D3).
//!
//! The binary runs on a loopback port with the example config rewritten so
//! that every source and health check points at a closed loopback port: no
//! packet leaves the machine, outbound fetches fail at once and do not count.
//! The load generator is open loop (fixed send instants, latency measured from
//! the scheduled instant) on plain `std::net` connections.

use std::net::SocketAddr;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::budget;
use crate::harness::{self, Cmp, Conn, Gate, Limits, Server, Unit};

/// Result of one open-loop repetition.
#[derive(Debug, Clone, PartialEq)]
pub struct RunStats {
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
    pub scheduled: usize,
    pub completed: usize,
    pub failed: usize,
}

impl RunStats {
    /// A repetition counts only when every response was 200 and at least 99 %
    /// of the scheduled requests finished (RQ-07 D3 step 4).
    pub fn valid(&self) -> bool {
        self.failed == 0 && self.scheduled > 0 && self.completed * 100 >= self.scheduled * 99
    }

    fn json(&self) -> Value {
        json!({"p50_ms": self.p50, "p95_ms": self.p95, "p99_ms": self.p99, "max_ms": self.max,
               "scheduled": self.scheduled, "completed": self.completed, "failed": self.failed,
               "valid": self.valid()})
    }
}

/// Nearest-rank percentile of an ascending slice; `q` in 0..=1.
pub fn percentile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = (q * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

/// Median of a list (mean of the middle two for an even count).
pub fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    match v.len() {
        0 => 0.0,
        n if n % 2 == 1 => v[n / 2],
        n => f64::midpoint(v[n / 2 - 1], v[n / 2]),
    }
}

pub fn summarize(mut samples_ms: Vec<f64>, scheduled: usize, failed: usize) -> RunStats {
    samples_ms.sort_by(f64::total_cmp);
    RunStats {
        p50: percentile(&samples_ms, 0.50),
        p95: percentile(&samples_ms, 0.95),
        p99: percentile(&samples_ms, 0.99),
        max: samples_ms.last().copied().unwrap_or(0.0),
        scheduled,
        completed: samples_ms.len(),
        failed,
    }
}

/// Whether the series needs the "noisy runner, repeat once" rule: the gate
/// failed and the highest p95 is more than three times the lowest.
pub fn is_noisy(p95s: &[f64], limit: f64) -> bool {
    let (Some(lo), Some(hi)) = (
        p95s.iter().copied().min_by(f64::total_cmp),
        p95s.iter().copied().max_by(f64::total_cmp),
    ) else {
        return false;
    };
    median(p95s) >= limit && hi > 3.0 * lo
}

struct WorkerOut {
    samples: Vec<f64>,
    scheduled: usize,
    failed: usize,
}

/// One open-loop repetition: `conns` keep-alive connections, `rate` requests
/// per second in total, `GET /` with `Accept-Encoding: br`.
fn open_loop(addr: SocketAddr, limits: &Limits) -> Result<RunStats, String> {
    let n = limits.connections;
    let interval = Duration::from_secs_f64(n as f64 / limits.rate);
    let warm = Duration::from_secs_f64(limits.warmup_s);
    let total = warm + Duration::from_secs_f64(limits.measure_s);
    let t0 = Instant::now() + Duration::from_millis(100);
    let outs: Vec<WorkerOut> = thread::scope(|s| {
        let handles: Vec<_> = (0..n)
            .map(|i| {
                s.spawn(move || {
                    let offset = interval.mul_f64(i as f64 / n as f64);
                    let mut out = WorkerOut {
                        samples: Vec::new(),
                        scheduled: 0,
                        failed: 0,
                    };
                    let mut conn = Conn::open(addr).ok();
                    let mut k = 0u32;
                    loop {
                        let rel = offset + interval * k;
                        if rel >= total {
                            break;
                        }
                        k += 1;
                        let sched = t0 + rel;
                        let now = Instant::now();
                        if now < sched {
                            thread::sleep(sched - now);
                        }
                        let measured = rel >= warm;
                        if measured {
                            out.scheduled += 1;
                        }
                        if conn.as_ref().is_none_or(Conn::is_closed) {
                            conn = Conn::open(addr).ok();
                        }
                        let result = conn.as_mut().map(|c| c.get("/", Some("br")));
                        let end = Instant::now();
                        match result {
                            Some(Ok(r)) if r.status == 200 => {
                                if measured {
                                    out.samples.push((end - sched).as_secs_f64() * 1000.0);
                                }
                            }
                            _ => {
                                conn = None;
                                if measured {
                                    out.failed += 1;
                                }
                            }
                        }
                    }
                    out
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    if outs.len() != n {
        return Err("a load worker panicked".to_owned());
    }
    let scheduled = outs.iter().map(|o| o.scheduled).sum();
    let failed = outs.iter().map(|o| o.failed).sum();
    let samples = outs.into_iter().flat_map(|o| o.samples).collect();
    Ok(summarize(samples, scheduled, failed))
}

/// Closed loop for `secs` on `conns` connections over every path and encoding.
/// Returns (requests, non-2xx or failed).
fn closed_loop(addr: SocketAddr, conns: usize, secs: u64, paths: &[String]) -> (usize, usize) {
    const ENC: [Option<&str>; 3] = [Some("br"), Some("gzip"), None];
    let deadline = Instant::now() + Duration::from_secs(secs);
    let outs: Vec<(usize, usize)> = thread::scope(|s| {
        let handles: Vec<_> = (0..conns)
            .map(|i| {
                s.spawn(move || {
                    let (mut total, mut bad) = (0usize, 0usize);
                    let mut conn = Conn::open(addr).ok();
                    let mut k = i;
                    while Instant::now() < deadline {
                        let path = &paths[k % paths.len()];
                        let enc = ENC[(k / paths.len()) % ENC.len()];
                        k += 1;
                        if conn.as_ref().is_none_or(Conn::is_closed) {
                            conn = Conn::open(addr).ok();
                        }
                        total += 1;
                        match conn.as_mut().map(|c| c.get(path, enc)) {
                            Some(Ok(r)) if (200..300).contains(&r.status) => {}
                            _ => {
                                bad += 1;
                                conn = None;
                            }
                        }
                    }
                    (total, bad)
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    (
        outs.iter().map(|o| o.0).sum(),
        outs.iter().map(|o| o.1).sum(),
    )
}

/// Samples `VmRSS` once a second for `secs`; with `traffic`, sends one
/// `GET /` per second. Returns the maximum in bytes.
fn sample_rss(pid: u32, secs: u64, traffic: Option<SocketAddr>) -> Result<f64, String> {
    let mut max = harness::proc_kb(pid, "VmRSS")?;
    let mut conn = traffic.and_then(|a| Conn::open(a).ok());
    for _ in 0..secs {
        if let (Some(c), Some(a)) = (conn.as_mut(), traffic)
            && c.get("/", Some("br")).is_err()
        {
            conn = Conn::open(a).ok();
        }
        thread::sleep(Duration::from_secs(1));
        max = max.max(harness::proc_kb(pid, "VmRSS")?);
    }
    Ok(max)
}

/// Runs `limits.runs` repetitions; prints one line each.
fn series(addr: SocketAddr, limits: &Limits, label: &str) -> Result<Vec<RunStats>, String> {
    let mut runs = Vec::new();
    for i in 1..=limits.runs {
        let r = open_loop(addr, limits)?;
        println!(
            "  {label} run {i}/{}: p50 {:.2} ms, p95 {:.2} ms, p99 {:.2} ms, max {:.2} ms, {}/{} ok{}",
            limits.runs,
            r.p50,
            r.p95,
            r.p99,
            r.max,
            r.completed,
            r.scheduled,
            if r.valid() { "" } else { " (INVALID)" }
        );
        runs.push(r);
    }
    Ok(runs)
}

pub fn run(args: &[String]) -> Result<(), String> {
    let (common, _) = harness::parse_common(args, "")?;
    if !cfg!(target_os = "linux") {
        if common.require {
            return Err("loadtest needs Linux (/proc)".to_owned());
        }
        println!("xtask loadtest: skipped (Linux only; pass --require to fail instead)");
        return Ok(());
    }
    let root = harness::root();
    let limits = Limits::load(&root.join("tests/budgets.json"))?;
    let (binary, musl) = harness::default_binary(common.binary);
    let json_path = common
        .json
        .unwrap_or_else(|| root.join("target/budget/load.json"));
    if !musl {
        println!(
            "note: {} is not a musl build; glibc keeps freed memory, so RSS is higher than in production",
            binary.display()
        );
    }

    let mut server = Server::start(&binary)?;
    let (addr, pid) = (server.addr, server.pid);
    let settled = server.wait_status_settled();
    println!(
        "server up on {addr} (pid {pid}); status {}",
        if settled {
            "settled"
        } else {
            "not settled in 20 s (tolerated: checks target a closed port)"
        }
    );

    // Warm-up: 200 requests to `/`.
    {
        let mut c = Conn::open(addr).map_err(|e| e.to_string())?;
        for _ in 0..200 {
            let r = c
                .get("/", Some("br"))
                .map_err(|e| format!("warm-up: {e}"))?;
            if r.status != 200 {
                return Err(format!("warm-up: GET / answered {}", r.status));
            }
        }
    }

    println!("steady RSS before (10 s, 1 req/s)");
    let rss_before = sample_rss(pid, 10, Some(addr))?;

    println!("p95 of GET / (br), {} repetitions", limits.runs);
    let mut runs = series(addr, &limits, "series 1")?;
    let mut repeated = false;
    let p95s = |r: &[RunStats]| r.iter().map(|x| x.p95).collect::<Vec<_>>();
    if is_noisy(&p95s(&runs), limits.p95_ms) {
        println!("noisy runner (highest p95 > 3x lowest, median over the limit): repeating once");
        runs = series(addr, &limits, "series 2")?;
        repeated = true;
    }

    println!("peak: 5 s closed loop, 32 connections");
    let paths = peak_paths(&root);
    let (peak_requests, peak_bad) = closed_loop(addr, 32, 5, &paths);

    println!("steady RSS after (wait 10 s, sample 5 s)");
    thread::sleep(Duration::from_secs(10));
    let rss_after = sample_rss(pid, 5, None)?;
    let hwm = harness::proc_kb(pid, "VmHWM")?;
    let clean = server.stop();
    let log = server.log();
    drop(server);

    let valid_p95s: Vec<f64> = runs.iter().filter(|r| r.valid()).map(|r| r.p95).collect();
    let invalid = runs.len() - valid_p95s.len();
    let median_p95 = median(&valid_p95s);
    let cpus = thread::available_parallelism().map_or(0, std::num::NonZero::get);
    let gates = vec![
        Gate::new(
            "p95 of / (median of runs)",
            median_p95,
            limits.p95_ms,
            Unit::Ms,
            Cmp::Below,
            format!(
                "runs {}; {} req/s, {} connections, {} s measured{}",
                p95s(&runs)
                    .iter()
                    .map(|v| format!("{v:.1}"))
                    .collect::<Vec<_>>()
                    .join(" "),
                limits.rate,
                limits.connections,
                limits.measure_s,
                if repeated {
                    "; noisy runner, repeated"
                } else {
                    ""
                }
            ),
        ),
        Gate::new(
            "Invalid load runs",
            invalid as f64,
            0.0,
            Unit::Count,
            Cmp::AtMost,
            "a run is invalid on any non-200 or under 99 % completed".to_owned(),
        ),
        Gate::new(
            "RSS steady, before load",
            rss_before,
            limits.rss_steady,
            Unit::Bytes,
            Cmp::AtMost,
            "max VmRSS over 10 s".to_owned(),
        ),
        Gate::new(
            "RSS steady, after load",
            rss_after,
            limits.rss_steady,
            Unit::Bytes,
            Cmp::AtMost,
            "max VmRSS over 5 s, 10 s after the peak phase".to_owned(),
        ),
        Gate::new(
            "RSS peak (VmHWM)",
            hwm,
            limits.rss_peak,
            Unit::Bytes,
            Cmp::AtMost,
            format!("{peak_requests} peak requests ({peak_bad} non-2xx, not gated)"),
        ),
        Gate::new(
            "Unclean shutdown (SIGTERM, 5 s)",
            if clean { 0.0 } else { 1.0 },
            0.0,
            Unit::Count,
            Cmp::AtMost,
            "exit status 0 within 5 s".to_owned(),
        ),
    ];
    let report = json!({
        "binary": binary.display().to_string(),
        "binary_is_musl": musl,
        "cpus": cpus,
        "load": {"connections": limits.connections, "rate": limits.rate,
                 "warmup_s": limits.warmup_s, "measure_s": limits.measure_s, "runs": limits.runs},
        "repeated_noisy": repeated,
        "runs": runs.iter().map(RunStats::json).collect::<Vec<_>>(),
        "rss": {"before_max_bytes": rss_before, "after_max_bytes": rss_after, "vmhwm_bytes": hwm},
        "peak": {"requests": peak_requests, "non_2xx_or_failed": peak_bad, "paths": paths},
        "status_settled": settled,
        "outbound": "none: every source and health check was rewritten to https://127.0.0.1:9/; their failures are not counted",
        "server_log_tail": log.lines().rev().take(5).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>(),
    });
    harness::finish(&gates, report, &json_path, "loadtest")
}

/// Paths of the peak phase: pages, status, the stylesheet and the font.
fn peak_paths(root: &std::path::Path) -> Vec<String> {
    let mut paths = vec!["/".to_owned(), "/en/".to_owned(), "/api/status".to_owned()];
    if let Ok(text) = std::fs::read_to_string(root.join("dist/manifest.json"))
        && let Ok(m) = budget::parse_manifest(&text)
    {
        for ext in [".css", ".woff2"] {
            if let Some(url) = m.keys().find(|u| u.ends_with(ext)) {
                paths.push(url.clone());
            }
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_rank_percentiles() {
        let v: Vec<f64> = (1..=100).map(f64::from).collect();
        assert_eq!(percentile(&v, 0.95), 95.0);
        assert_eq!(percentile(&v, 0.50), 50.0);
        assert_eq!(percentile(&v, 0.99), 99.0);
        assert_eq!(percentile(&v, 1.0), 100.0);
        assert_eq!(percentile(&[7.0], 0.95), 7.0);
        assert_eq!(percentile(&[], 0.95), 0.0);
        let w: Vec<f64> = (1..=20).map(f64::from).collect();
        assert_eq!(percentile(&w, 0.95), 19.0);
    }

    #[test]
    fn medians() {
        assert_eq!(median(&[5.0, 1.0, 3.0]), 3.0);
        assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), 2.5);
        assert_eq!(median(&[]), 0.0);
    }

    #[test]
    fn run_validity() {
        let ok = summarize(vec![1.0; 99], 100, 0);
        assert!(ok.valid());
        let short = summarize(vec![1.0; 98], 100, 0);
        assert!(!short.valid());
        let failed = summarize(vec![1.0; 100], 100, 1);
        assert!(!failed.valid());
        assert!(!summarize(Vec::new(), 0, 0).valid());
    }

    #[test]
    fn summary_values() {
        let r = summarize((1..=100).map(f64::from).collect(), 100, 0);
        assert_eq!((r.p50, r.p95, r.p99, r.max), (50.0, 95.0, 99.0, 100.0));
    }

    #[test]
    fn noisy_rule() {
        // gate fails and spread is wide: repeat
        assert!(is_noisy(&[5.0, 6.0, 25.0, 30.0, 37.0], 20.0));
        // gate passes: never repeat
        assert!(!is_noisy(&[5.0, 6.0, 7.0, 8.0, 60.0], 20.0));
        // gate fails with a narrow spread: a real failure
        assert!(!is_noisy(&[22.0, 23.0, 25.0, 26.0, 30.0], 20.0));
        assert!(!is_noisy(&[], 20.0));
    }
}
