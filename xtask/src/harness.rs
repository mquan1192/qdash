//! Shared pieces of `xtask budget` and `xtask loadtest` (RQ-07): the limits
//! file, the gate table, a start/stop wrapper for the release binary, and a
//! small HTTP/1.1 client on `std::net` (no extra crates, no external network).

use std::fmt::Write as _;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use qdash_config::model::Sources;
use serde_json::{Value, json};

/// The workspace root (the folder that holds `Cargo.toml` and `dist/`).
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

// ---------------------------------------------------------------- limits

/// Limits and method values read from `tests/budgets.json` (RQ-07 D1).
#[derive(Debug, Clone, PartialEq)]
pub struct Limits {
    pub js_bytes: f64,
    pub css_bytes: f64,
    pub html_bytes: f64,
    pub font_files: f64,
    pub font_bytes: f64,
    pub rss_steady: f64,
    pub rss_peak: f64,
    pub p95_ms: f64,
    pub binary_bytes: f64,
    /// Every shipped script, lazy ones too (R2-PLAN § 4.1 tripwire).
    pub js_total_bytes: f64,
    pub runs: usize,
    pub connections: usize,
    pub rate: f64,
    pub warmup_s: f64,
    pub measure_s: f64,
}

impl Limits {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let num = |section: &str, key: &str| -> Result<f64, String> {
            v.get(section)
                .and_then(|s| s.get(key))
                .and_then(Value::as_f64)
                .ok_or_else(|| format!("missing number {section}.{key}"))
        };
        let load = |key: &str| -> Result<f64, String> {
            v.pointer(&format!("/method/load/{key}"))
                .and_then(Value::as_f64)
                .ok_or_else(|| format!("missing number method.load.{key}"))
        };
        let limits = Self {
            js_bytes: num("budgets", "js_first_load_bytes")?,
            css_bytes: num("budgets", "css_bytes")?,
            html_bytes: num("budgets", "html_bytes")?,
            font_files: num("budgets", "font_files")?,
            font_bytes: num("budgets", "font_bytes")?,
            rss_steady: num("budgets", "rss_steady_bytes")?,
            rss_peak: num("budgets", "rss_peak_bytes")?,
            p95_ms: num("budgets", "p95_ms")?,
            binary_bytes: num("tripwires", "binary_bytes")?,
            js_total_bytes: num("tripwires", "js_total_bytes")?,
            runs: num("method", "runs")? as usize,
            connections: load("connections")? as usize,
            rate: load("rate")?,
            warmup_s: load("warmup_s")?,
            measure_s: load("measure_s")?,
        };
        if limits.runs == 0 || limits.connections == 0 || limits.rate <= 0.0 {
            return Err("method: runs, connections and rate must be positive".to_owned());
        }
        Ok(limits)
    }
}

// ---------------------------------------------------------------- gates

/// How a value is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Bytes,
    Count,
    Ms,
}

/// How a value is compared with its limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    /// value <= limit
    AtMost,
    /// value < limit
    Below,
}

/// One row of the result table.
#[derive(Debug, Clone)]
pub struct Gate {
    pub name: String,
    pub value: f64,
    pub limit: f64,
    pub unit: Unit,
    pub cmp: Cmp,
    pub note: String,
}

impl Gate {
    pub fn new(name: &str, value: f64, limit: f64, unit: Unit, cmp: Cmp, note: String) -> Self {
        Self {
            name: name.to_owned(),
            value,
            limit,
            unit,
            cmp,
            note,
        }
    }

    pub fn pass(&self) -> bool {
        match self.cmp {
            Cmp::AtMost => self.value <= self.limit,
            Cmp::Below => self.value < self.limit,
        }
    }

    /// Within 10 % of the limit (RQ-07 D7 marks such a row "close").
    pub fn close(&self) -> bool {
        self.pass() && self.limit > 0.0 && self.value > self.limit * 0.9
    }
}

/// `12 345` bytes as `12.3 KB`; 1 KB = 1 000 bytes, 1 MB = 1 000 000 bytes.
pub fn fmt_value(value: f64, unit: Unit) -> String {
    match unit {
        Unit::Bytes if value >= 1_000_000.0 => format!("{:.1} MB", value / 1e6),
        Unit::Bytes if value >= 1000.0 => format!("{:.1} KB", value / 1e3),
        Unit::Bytes => format!("{value:.0} B"),
        Unit::Count => format!("{value:.0}"),
        Unit::Ms => format!("{value:.1} ms"),
    }
}

/// The table printed by both commands.
pub fn render_table(gates: &[Gate]) -> String {
    let mut rows: Vec<[String; 5]> = vec![[
        "Gate".into(),
        "Value".into(),
        "Limit".into(),
        "Result".into(),
        "Notes".into(),
    ]];
    for g in gates {
        let op = match g.cmp {
            Cmp::AtMost => "<=",
            Cmp::Below => "<",
        };
        let result = if !g.pass() {
            "FAIL"
        } else if g.close() {
            "pass (close)"
        } else {
            "pass"
        };
        rows.push([
            g.name.clone(),
            fmt_value(g.value, g.unit),
            format!("{op} {}", fmt_value(g.limit, g.unit)),
            result.to_owned(),
            g.note.clone(),
        ]);
    }
    let mut widths = [0usize; 4];
    for row in &rows {
        for (w, cell) in widths.iter_mut().zip(row.iter()) {
            *w = (*w).max(cell.chars().count());
        }
    }
    let mut out = String::new();
    for row in &rows {
        let _ = writeln!(
            out,
            "{:<w0$}  {:>w1$}  {:<w2$}  {:<w3$}  {}",
            row[0],
            row[1],
            row[2],
            row[3],
            row[4],
            w0 = widths[0],
            w1 = widths[1],
            w2 = widths[2],
            w3 = widths[3],
        );
    }
    let failed = gates.iter().filter(|g| !g.pass()).count();
    let _ = write!(out, "{} pass, {failed} fail", gates.len() - failed);
    out
}

pub fn gates_json(gates: &[Gate]) -> Value {
    Value::Array(
        gates
            .iter()
            .map(|g| {
                json!({
                    "gate": g.name, "value": g.value, "limit": g.limit,
                    "compare": if g.cmp == Cmp::AtMost { "<=" } else { "<" },
                    "unit": match g.unit { Unit::Bytes => "bytes", Unit::Count => "count", Unit::Ms => "ms" },
                    "pass": g.pass(), "close": g.close(), "note": g.note,
                })
            })
            .collect(),
    )
}

/// Prints the table, writes the JSON report, and fails when a gate failed.
pub fn finish(
    gates: &[Gate],
    mut report: Value,
    json_path: &Path,
    command: &str,
) -> Result<(), String> {
    println!("{}", render_table(gates));
    report["command"] = json!(command);
    report["gates"] = gates_json(gates);
    report["pass"] = json!(gates.iter().all(Gate::pass));
    if let Some(dir) = json_path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    fs::write(json_path, text + "\n").map_err(|e| format!("{}: {e}", json_path.display()))?;
    println!("report: {}", json_path.display());
    let failed: Vec<&str> = gates
        .iter()
        .filter(|g| !g.pass())
        .map(|g| g.name.as_str())
        .collect();
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} gate(s) failed: {}",
            failed.len(),
            failed.join(", ")
        ))
    }
}

// ---------------------------------------------------------------- arguments

/// Flags shared by both commands.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CommonArgs {
    pub binary: Option<PathBuf>,
    pub json: Option<PathBuf>,
    pub require: bool,
}

pub fn parse_common(
    args: &[String],
    extra_flag: &str,
) -> Result<(CommonArgs, Option<PathBuf>), String> {
    let mut out = CommonArgs::default();
    let mut extra = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut path = |name: &str| -> Result<PathBuf, String> {
            it.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{name} needs a path"))
        };
        match a.as_str() {
            "--binary" => out.binary = Some(path("--binary")?),
            "--json" | "--report" => out.json = Some(path("--json")?),
            "--require" => out.require = true,
            f if f == extra_flag && !extra_flag.is_empty() => extra = Some(path(extra_flag)?),
            other => return Err(format!("unexpected argument: {other}")),
        }
    }
    Ok((out, extra))
}

/// The binary to measure: `--binary`, else the musl release build, else the
/// host release build (its RSS is not the production figure).
pub fn default_binary(given: Option<PathBuf>) -> (PathBuf, bool) {
    if let Some(p) = given {
        let musl = p.to_string_lossy().contains("musl");
        return (p, musl);
    }
    let r = root();
    let musl = r.join("target/x86_64-unknown-linux-musl/release/qdash");
    if musl.exists() {
        return (musl, true);
    }
    (r.join("target/release/qdash"), false)
}

// ---------------------------------------------------------------- server

/// The release binary running on a loopback port with a derived config.
pub struct Server {
    child: Option<Child>,
    pub addr: SocketAddr,
    pub pid: u32,
    dir: PathBuf,
}

/// Replaces `listen`, `data_dir`, every source URL and every health check
/// target of the example config so the binary talks to nothing but itself:
/// outbound fetches go to a closed loopback port and fail at once.
pub fn derive_config(example: &str, listen: &str, data_dir: &str) -> Result<String, String> {
    const DEAD: &str = "https://127.0.0.1:9/";
    let mut out = String::new();
    let mut table = String::new();
    for line in example.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            trimmed.trim().clone_into(&mut table);
            out.push_str(line);
            out.push('\n');
            if table == "[[apps]]" {
                let _ = writeln!(out, "check = {{ url = \"{DEAD}health\" }}");
            }
            continue;
        }
        if trimmed.starts_with("listen = ") && !line.starts_with(' ') {
            let _ = writeln!(out, "listen = \"{listen}\"");
        } else if trimmed.starts_with("data_dir = ") {
            let _ = writeln!(out, "data_dir = \"{data_dir}\"");
        } else if table == "[[apps]]" && trimmed.starts_with("check = ") {
            if !trimmed.trim_end().ends_with('}') {
                return Err(
                    "the example config has a multi-line `check`; xtask cannot rewrite it"
                        .to_owned(),
                );
            }
            // dropped: replaced by the loopback check written after `[[apps]]`
        } else if table == "[sources]" && trimmed.contains("url = \"") {
            let (head, rest) = line
                .split_once("url = \"")
                .ok_or("source line without url")?;
            let tail = rest.split_once('"').map_or("", |(_, t)| t);
            let key = head.split('=').next().unwrap_or("x").trim();
            let _ = writeln!(out, "{head}url = \"{DEAD}{key}\"{tail}");
        } else {
            out.push_str(line);
            out.push('\n');
            // the addresses built into qdash: without this the binary asks
            // the real publishers during a measurement
            let source = table
                .strip_prefix("[sources.")
                .and_then(|t| t.strip_suffix(']'));
            if let (Some(id), "mode = \"native\"") = (source, trimmed.trim_end()) {
                let urls: Vec<String> = Sources::upstreams(id)
                    .iter()
                    .map(|name| format!("{name} = \"{DEAD}{name}\""))
                    .collect();
                if !urls.is_empty() {
                    let _ = writeln!(out, "urls = {{ {} }}", urls.join(", "));
                }
            }
        }
    }
    Ok(out)
}

impl Server {
    /// Starts `binary serve` with the derived config; returns when `/healthz`
    /// answers 200 (10 s limit).
    pub fn start(binary: &Path) -> Result<Self, String> {
        if !binary.exists() {
            return Err(format!(
                "{}: not found; build it with `cargo build --release -p qdash`",
                binary.display()
            ));
        }
        let example = fs::read_to_string(root().join("config/example/qdash.toml"))
            .map_err(|e| format!("config/example/qdash.toml: {e}"))?;
        let port = TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .map_err(|e| format!("no free loopback port: {e}"))?
            .port();
        let addr: SocketAddr = ([127, 0, 0, 1], port).into();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let dir = std::env::temp_dir().join(format!("qdash-xtask-{}-{nanos}", std::process::id()));
        let data = dir.join("data");
        fs::create_dir_all(&data).map_err(|e| format!("{}: {e}", data.display()))?;
        let config = derive_config(&example, &addr.to_string(), &data.to_string_lossy())?;
        let config_path = dir.join("qdash.toml");
        fs::write(&config_path, config).map_err(|e| format!("{}: {e}", config_path.display()))?;
        let log = fs::File::create(dir.join("server.log")).map_err(|e| e.to_string())?;
        let log2 = log.try_clone().map_err(|e| e.to_string())?;
        let child = Command::new(binary)
            .arg("serve")
            .arg("--config")
            .arg(&config_path)
            .env("QDASH_LISTEN", addr.to_string())
            .stdin(Stdio::null())
            .stdout(log)
            .stderr(log2)
            .spawn()
            .map_err(|e| format!("{}: {e}", binary.display()))?;
        let pid = child.id();
        let mut server = Self {
            child: Some(child),
            addr,
            pid,
            dir,
        };
        server.wait_healthy()?;
        Ok(server)
    }

    fn wait_healthy(&mut self) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(child) = self.child.as_mut()
                && let Ok(Some(status)) = child.try_wait()
            {
                return Err(format!(
                    "the server exited at start ({status}); log:\n{}",
                    self.log()
                ));
            }
            if let Ok(mut c) = Conn::open(self.addr)
                && c.get("/healthz", Some("identity"))
                    .is_ok_and(|r| r.status == 200)
            {
                return Ok(());
            }
            if Instant::now() > deadline {
                return Err(format!(
                    "/healthz not 200 within 10 s; log:\n{}",
                    self.log()
                ));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn log(&self) -> String {
        fs::read_to_string(self.dir.join("server.log")).unwrap_or_default()
    }

    /// Waits (20 s limit) until `/api/status` shows the checker running and no
    /// service `unknown`. Returns false on timeout (not fatal: the checks
    /// target a closed port and the page does not depend on them).
    pub fn wait_status_settled(&self) -> bool {
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if let Ok(mut c) = Conn::open(self.addr)
                && let Ok(r) = c.get("/api/status", Some("identity"))
                && let Ok(v) = serde_json::from_slice::<Value>(&r.body)
                && status_settled(&v)
            {
                return true;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        false
    }

    /// SIGTERM, then wait up to 5 s. Returns whether it exited cleanly in time.
    pub fn stop(&mut self) -> bool {
        let Some(mut child) = self.child.take() else {
            return true;
        };
        let _ = Command::new("kill")
            .args(["-TERM", &self.pid.to_string()])
            .status();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return status.success(),
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return false;
                }
            }
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// True when the checker has left `starting` and no service is `unknown`.
pub fn status_settled(v: &Value) -> bool {
    let starting = v.pointer("/checker/state").and_then(Value::as_str) == Some("starting");
    let unknown = v.pointer("/summary/unknown").and_then(Value::as_u64) != Some(0);
    !starting && !unknown
}

// ---------------------------------------------------------------- /proc

/// `VmRSS` or `VmHWM` of a process, in bytes.
pub fn proc_kb(pid: u32, key: &str) -> Result<f64, String> {
    let text = fs::read_to_string(format!("/proc/{pid}/status"))
        .map_err(|e| format!("/proc/{pid}/status: {e}"))?;
    parse_status_kb(&text, key).ok_or_else(|| format!("/proc/{pid}/status has no {key}"))
}

/// Value of a `Key:  1234 kB` line, converted to bytes (kB of 1 024).
pub fn parse_status_kb(text: &str, key: &str) -> Option<f64> {
    text.lines().find_map(|line| {
        let rest = line.strip_prefix(key)?.strip_prefix(':')?;
        let kb: f64 = rest.trim().strip_suffix("kB")?.trim().parse().ok()?;
        Some(kb * 1024.0)
    })
}

// ---------------------------------------------------------------- HTTP

/// A parsed response.
#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// One keep-alive HTTP/1.1 connection.
pub struct Conn {
    reader: BufReader<TcpStream>,
    closed: bool,
}

impl Conn {
    pub fn open(addr: SocketAddr) -> std::io::Result<Self> {
        let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        Ok(Self {
            reader: BufReader::new(stream),
            closed: false,
        })
    }

    /// True when the server announced `Connection: close` or sent no length.
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// `GET path` with `Accept-Encoding: encoding` (`None` sends none).
    pub fn get(&mut self, path: &str, encoding: Option<&str>) -> std::io::Result<Response> {
        let mut req =
            format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: keep-alive\r\n");
        if let Some(e) = encoding {
            let _ = write!(req, "Accept-Encoding: {e}\r\n");
        }
        req.push_str("\r\n");
        self.reader.get_mut().write_all(req.as_bytes())?;
        self.read_response()
    }

    fn line(&mut self) -> std::io::Result<String> {
        let mut s = String::new();
        if self.reader.read_line(&mut s)? == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        Ok(s.trim_end_matches(['\r', '\n']).to_owned())
    }

    fn read_response(&mut self) -> std::io::Result<Response> {
        let bad = |m: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, m.to_owned());
        let status_line = self.line()?;
        let status = status_line
            .split(' ')
            .nth(1)
            .and_then(|s| s.parse::<u16>().ok())
            .ok_or_else(|| bad("bad status line"))?;
        let mut headers = Vec::new();
        loop {
            let l = self.line()?;
            if l.is_empty() {
                break;
            }
            let (k, v) = l.split_once(':').ok_or_else(|| bad("bad header"))?;
            headers.push((k.trim().to_owned(), v.trim().to_owned()));
        }
        let find = |name: &str| {
            headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.clone())
        };
        let mut body = Vec::new();
        if find("transfer-encoding").is_some_and(|v| v.to_ascii_lowercase().contains("chunked")) {
            loop {
                let size_line = self.line()?;
                let size_hex = size_line.split(';').next().unwrap_or("").trim();
                let size =
                    usize::from_str_radix(size_hex, 16).map_err(|_| bad("bad chunk size"))?;
                if size == 0 {
                    while !self.line()?.is_empty() {}
                    break;
                }
                let start = body.len();
                body.resize(start + size, 0);
                self.reader.read_exact(&mut body[start..])?;
                let _ = self.line()?;
            }
        } else if let Some(len) = find("content-length") {
            let len: usize = len.parse().map_err(|_| bad("bad content-length"))?;
            body.resize(len, 0);
            self.reader.read_exact(&mut body)?;
        } else if status != 204 && status != 304 {
            self.reader.read_to_end(&mut body)?;
            self.closed = true;
        }
        if find("connection").is_some_and(|v| v.eq_ignore_ascii_case("close")) {
            self.closed = true;
        }
        Ok(Response {
            status,
            headers,
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_LIMITS: &str = include_str!("../../tests/budgets.json");

    #[test]
    fn limits_file_parses() {
        let l = Limits::parse(EXAMPLE_LIMITS).expect("tests/budgets.json");
        assert_eq!(l.js_bytes, 60000.0);
        assert_eq!(l.css_bytes, 40000.0);
        assert_eq!(l.html_bytes, 60000.0);
        assert_eq!(l.font_files, 2.0);
        assert_eq!(l.font_bytes, 80000.0);
        assert_eq!(l.rss_steady, 40_000_000.0);
        assert_eq!(l.rss_peak, 80_000_000.0);
        assert_eq!(l.p95_ms, 20.0);
        assert_eq!(l.js_total_bytes, 50000.0);
        assert_eq!((l.runs, l.connections), (5, 8));
    }

    #[test]
    fn limits_missing_key_is_named() {
        let err = Limits::parse(r#"{"budgets":{}}"#).unwrap_err();
        assert!(err.contains("budgets.js_first_load_bytes"), "{err}");
    }

    #[test]
    fn gate_comparisons() {
        let at = |v, l| Gate::new("x", v, l, Unit::Bytes, Cmp::AtMost, String::new());
        assert!(at(60.0, 60.0).pass());
        assert!(!at(60.1, 60.0).pass());
        let lt = |v, l| Gate::new("x", v, l, Unit::Ms, Cmp::Below, String::new());
        assert!(lt(19.9, 20.0).pass());
        assert!(!lt(20.0, 20.0).pass());
        assert!(at(55.0, 60.0).close());
        assert!(!at(30.0, 60.0).close());
        assert!(!at(61.0, 60.0).close());
    }

    #[test]
    fn value_formats() {
        assert_eq!(fmt_value(21_400.0, Unit::Bytes), "21.4 KB");
        assert_eq!(fmt_value(11_300_000.0, Unit::Bytes), "11.3 MB");
        assert_eq!(fmt_value(672.0, Unit::Bytes), "672 B");
        assert_eq!(fmt_value(5.14, Unit::Ms), "5.1 ms");
    }

    #[test]
    fn table_lists_failures_and_totals() {
        let gates = vec![
            Gate::new("a", 1.0, 2.0, Unit::Count, Cmp::AtMost, "ok".into()),
            Gate::new("b", 3.0, 2.0, Unit::Count, Cmp::AtMost, "too big".into()),
        ];
        let t = render_table(&gates);
        assert!(t.contains("FAIL"));
        assert!(t.ends_with("1 pass, 1 fail"), "{t}");
    }

    #[test]
    fn proc_status_is_converted_to_bytes() {
        let text = "Name:\tqdash\nVmHWM:\t    9000 kB\nVmRSS:\t    8192 kB\n";
        assert_eq!(parse_status_kb(text, "VmRSS"), Some(8192.0 * 1024.0));
        assert_eq!(parse_status_kb(text, "VmHWM"), Some(9000.0 * 1024.0));
        assert_eq!(parse_status_kb(text, "VmSwap"), None);
    }

    #[test]
    fn config_is_rewritten_to_loopback() {
        let example = "listen = \"127.0.0.1:8080\"\ndata_dir = \"/var/lib/qdash\"\n\
[sources]\nalmanac = { mode = \"native\", url = \"https://qhome.cloud/x\" }\n\
[[apps]]\nid = \"a\"\ncheck = { url = \"https://qhome.cloud/h\", expect = [200] }\n\
[[apps]]\nid = \"b\"\nhref = \"https://x.qhome.cloud\"\n";
        let out = derive_config(example, "127.0.0.1:1234", "/tmp/d").unwrap();
        assert!(out.contains("listen = \"127.0.0.1:1234\""));
        assert!(out.contains("data_dir = \"/tmp/d\""));
        assert!(out.contains("url = \"https://127.0.0.1:9/almanac\" }"));
        assert!(!out.contains("https://qhome.cloud/h"));
        assert_eq!(
            out.matches("check = { url = \"https://127.0.0.1:9/health\" }")
                .count(),
            2
        );
        assert!(out.contains("href = \"https://x.qhome.cloud\""));
    }

    #[test]
    fn no_built_in_address_is_left_in_the_example() {
        let example = fs::read_to_string(root().join("config/example/qdash.toml")).unwrap();
        let out = derive_config(&example, "127.0.0.1:1234", "/tmp/d").unwrap();
        for id in ["weather", "markets", "news"] {
            for name in Sources::upstreams(id) {
                let dead = format!("{name} = \"https://127.0.0.1:9/{name}\"");
                assert!(out.contains(&dead), "{id}/{name}");
            }
        }
    }

    #[test]
    fn status_settled_rules() {
        let v = json!({"checker":{"state":"running"},"summary":{"unknown":0}});
        assert!(status_settled(&v));
        let v = json!({"checker":{"state":"starting"},"summary":{"unknown":0}});
        assert!(!status_settled(&v));
        let v = json!({"checker":{"state":"running"},"summary":{"unknown":2}});
        assert!(!status_settled(&v));
    }

    #[test]
    fn common_args() {
        let a: Vec<String> = ["--binary", "b", "--json", "j", "--require"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let (c, _) = parse_common(&a, "").unwrap();
        assert_eq!(c.binary, Some(PathBuf::from("b")));
        assert_eq!(c.json, Some(PathBuf::from("j")));
        assert!(c.require);
        assert!(parse_common(&["--nope".to_owned()], "").is_err());
    }
}
