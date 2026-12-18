//! Client address behind a reverse proxy (ARCHITECTURE-D0 § 10, "Proxy").
//!
//! TLS ends at a proxy in front of the app. `X-Forwarded-For` and
//! `X-Forwarded-Proto` are honoured **only** when the TCP peer is one of the
//! configured `trusted_proxies`; from anyone else they are ignored, so a
//! visitor cannot choose the address that rate limits and logs see. No
//! address is trusted by default and none is built in: the list comes from
//! config.
//!
//! The result is for rate limits and logs only. URLs are built from
//! `public_origin` in config, never from these headers or `Host`.
//!
//! Wiring: serve the router with
//! `into_make_service_with_connect_info::<SocketAddr>()` and add the list as
//! an extension, `router.layer(Extension(TrustedProxies::parse(&cfg)?))`.
//! Without the extension nothing is trusted; without the connect info the
//! address is unknown (`ip: None`).

use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;

/// Most `X-Forwarded-For` hops looked at; a longer chain is not walked
/// further (the client is then the last hop reached).
const MAX_HOPS: usize = 16;

/// A configured address or network, `192.0.2.1` or `2001:db8::/32`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Net {
    addr: IpAddr,
    prefix: u8,
}

impl Net {
    fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim();
        let (addr, prefix) = match text.split_once('/') {
            Some((a, p)) => (a, Some(p)),
            None => (text, None),
        };
        let addr: IpAddr = addr
            .parse()
            .map_err(|_| format!("{text:?} is not an IP address or network"))?;
        let addr = addr.to_canonical();
        let max = if addr.is_ipv4() { 32 } else { 128 };
        let prefix = match prefix {
            None => max,
            Some(p) => p
                .parse::<u8>()
                .ok()
                .filter(|p| *p <= max)
                .ok_or_else(|| format!("{text:?} has a bad prefix length"))?,
        };
        let net = Self { addr, prefix };
        if net.masked(addr) != bits(addr) {
            return Err(format!(
                "{text:?} has host bits set; write the network address"
            ));
        }
        Ok(net)
    }

    fn masked(&self, ip: IpAddr) -> u128 {
        let width = if ip.is_ipv4() { 32 } else { 128 };
        let host_bits = u32::from(width - self.prefix);
        let mask = u128::MAX.checked_shl(host_bits).unwrap_or(0);
        bits(ip) & mask
    }

    fn contains(&self, ip: IpAddr) -> bool {
        let ip = ip.to_canonical();
        ip.is_ipv4() == self.addr.is_ipv4() && self.masked(ip) == self.masked(self.addr)
    }
}

fn bits(ip: IpAddr) -> u128 {
    match ip {
        IpAddr::V4(v4) => u128::from(u32::from(v4)),
        IpAddr::V6(v6) => u128::from(v6),
    }
}

/// The proxies whose forwarding headers are believed (config
/// `trusted_proxies`). Empty by default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrustedProxies(Vec<Net>);

impl TrustedProxies {
    /// Trusts nobody: forwarding headers are always ignored.
    pub fn none() -> Self {
        Self::default()
    }

    /// Parses addresses (`192.0.2.10`, `::1`) and networks
    /// (`198.51.100.0/24`, `2001:db8::/32`). Fails with every bad entry.
    pub fn parse<I, S>(entries: I) -> Result<Self, Vec<String>>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut nets = Vec::new();
        let mut problems = Vec::new();
        for entry in entries {
            match Net::parse(entry.as_ref()) {
                Ok(net) => nets.push(net),
                Err(e) => problems.push(e),
            }
        }
        if problems.is_empty() {
            Ok(Self(nets))
        } else {
            Err(problems)
        }
    }

    /// Whether `ip` is one of the trusted proxies.
    pub fn contains(&self, ip: IpAddr) -> bool {
        self.0.iter().any(|net| net.contains(ip))
    }
}

/// The client as far as it can be known. Extract it in a handler:
/// `async fn h(client: ClientIp)`; it never rejects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientIp {
    /// The client address: the TCP peer, or, when the peer is a trusted
    /// proxy, the nearest untrusted hop of `X-Forwarded-For`. `None` when
    /// the server runs without connect info.
    pub ip: Option<IpAddr>,
    /// `X-Forwarded-Proto` from a trusted proxy: `Some(true)` for `https`,
    /// `Some(false)` for `http`, else `None`.
    pub https: Option<bool>,
}

impl ClientIp {
    /// Works out the client from the TCP peer and the request headers.
    ///
    /// `X-Forwarded-For` is read from right to left (each proxy appends the
    /// address it saw), skipping trusted proxies; the first untrusted hop is
    /// the client. A malformed hop stops the walk: the client is then the
    /// last trusted hop, never a value a visitor could have written.
    pub fn resolve(peer: IpAddr, headers: &HeaderMap, trusted: &TrustedProxies) -> Self {
        let peer = peer.to_canonical();
        if !trusted.contains(peer) {
            return Self {
                ip: Some(peer),
                https: None,
            };
        }
        let hops: Vec<&str> = headers
            .get_all("x-forwarded-for")
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(','))
            .map(str::trim)
            .collect();
        let mut client = peer;
        for hop in hops.iter().rev().take(MAX_HOPS) {
            if !trusted.contains(client) {
                break;
            }
            match parse_hop(hop) {
                Some(ip) => client = ip,
                None => break,
            }
        }
        let https = headers
            .get_all("x-forwarded-proto")
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(','))
            .next_back()
            .map(|p| p.trim().to_ascii_lowercase())
            .and_then(|p| match p.as_str() {
                "https" => Some(true),
                "http" => Some(false),
                _ => None,
            });
        Self {
            ip: Some(client),
            https,
        }
    }
}

/// One `X-Forwarded-For` entry: `192.0.2.1`, `2001:db8::1`, or with a port,
/// `192.0.2.1:443`, `[2001:db8::1]:443`.
fn parse_hop(hop: &str) -> Option<IpAddr> {
    let ip = hop
        .parse::<IpAddr>()
        .ok()
        .or_else(|| hop.parse::<SocketAddr>().ok().map(|s| s.ip()))
        .or_else(|| hop.strip_prefix('[')?.strip_suffix(']')?.parse().ok())?;
    Some(ip.to_canonical())
}

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let Some(ConnectInfo(peer)) = parts.extensions.get::<ConnectInfo<SocketAddr>>() else {
            return Ok(Self {
                ip: None,
                https: None,
            });
        };
        let none = TrustedProxies::none();
        let trusted = parts.extensions.get::<TrustedProxies>().unwrap_or(&none);
        Ok(Self::resolve(peer.ip(), &parts.headers, trusted))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    // Documentation ranges only (RFC 5737, RFC 3849): no real network.
    const PROXY: &str = "192.0.2.10";
    const CLIENT: &str = "198.51.100.7";
    const OTHER: &str = "203.0.113.9";

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (name, value) in pairs {
            h.append(*name, HeaderValue::from_str(value).unwrap());
        }
        h
    }

    fn trusted(list: &[&str]) -> TrustedProxies {
        TrustedProxies::parse(list).unwrap()
    }

    #[test]
    fn headers_from_an_untrusted_peer_are_ignored() {
        let h = headers(&[("x-forwarded-for", OTHER), ("x-forwarded-proto", "https")]);
        let got = ClientIp::resolve(ip(CLIENT), &h, &trusted(&[PROXY]));
        assert_eq!(
            got,
            ClientIp {
                ip: Some(ip(CLIENT)),
                https: None
            }
        );
        // Nothing is trusted by default.
        let got = ClientIp::resolve(ip(PROXY), &h, &TrustedProxies::none());
        assert_eq!(got.ip, Some(ip(PROXY)));
    }

    #[test]
    fn a_trusted_peer_forwards_the_client() {
        let h = headers(&[("x-forwarded-for", CLIENT), ("x-forwarded-proto", "https")]);
        let got = ClientIp::resolve(ip(PROXY), &h, &trusted(&[PROXY]));
        assert_eq!(
            got,
            ClientIp {
                ip: Some(ip(CLIENT)),
                https: Some(true)
            }
        );
    }

    #[test]
    fn a_spoofed_left_part_is_skipped() {
        // The visitor sent "X-Forwarded-For: 203.0.113.9"; the proxy appended
        // the address it saw.
        let h = headers(&[("x-forwarded-for", &format!("{OTHER}, {CLIENT}"))]);
        let got = ClientIp::resolve(ip(PROXY), &h, &trusted(&[PROXY]));
        assert_eq!(got.ip, Some(ip(CLIENT)));
    }

    #[test]
    fn a_chain_of_trusted_proxies_is_walked() {
        let h = headers(&[
            ("x-forwarded-for", &format!("{OTHER}, {CLIENT}")),
            ("x-forwarded-for", "192.0.2.77"),
        ]);
        let got = ClientIp::resolve(ip(PROXY), &h, &trusted(&["192.0.2.0/24"]));
        assert_eq!(got.ip, Some(ip(CLIENT)));
        // Every hop trusted: the leftmost one.
        let h = headers(&[("x-forwarded-for", "192.0.2.5, 192.0.2.6")]);
        let got = ClientIp::resolve(ip(PROXY), &h, &trusted(&["192.0.2.0/24"]));
        assert_eq!(got.ip, Some(ip("192.0.2.5")));
    }

    #[test]
    fn malformed_hops_stop_at_the_last_trusted_address() {
        let h = headers(&[("x-forwarded-for", &format!("{OTHER}, not-an-ip"))]);
        let got = ClientIp::resolve(ip(PROXY), &h, &trusted(&[PROXY]));
        assert_eq!(got.ip, Some(ip(PROXY)));
        let h = headers(&[("x-forwarded-for", "")]);
        assert_eq!(
            ClientIp::resolve(ip(PROXY), &h, &trusted(&[PROXY])).ip,
            Some(ip(PROXY))
        );
    }

    #[test]
    fn ports_brackets_and_mapped_addresses() {
        let t = trusted(&[PROXY, "2001:db8::/32"]);
        let h = headers(&[(
            "x-forwarded-for",
            "[2001:db8:ffff::1]:443, 198.51.100.7:5000",
        )]);
        assert_eq!(ClientIp::resolve(ip(PROXY), &h, &t).ip, Some(ip(CLIENT)));
        let h = headers(&[("x-forwarded-for", "[2001:db9::1]")]);
        let mapped = ip(&format!("::ffff:{PROXY}"));
        assert_eq!(
            ClientIp::resolve(mapped, &h, &t).ip,
            Some(ip("2001:db9::1"))
        );
        let h = headers(&[
            ("x-forwarded-proto", "http, HTTPS"),
            ("x-forwarded-for", CLIENT),
        ]);
        assert_eq!(ClientIp::resolve(ip(PROXY), &h, &t).https, Some(true));
        let h = headers(&[("x-forwarded-proto", "gopher")]);
        assert_eq!(ClientIp::resolve(ip(PROXY), &h, &t).https, None);
    }

    #[test]
    fn config_entries_are_checked() {
        let t = trusted(&["192.0.2.0/24", "2001:db8::/32", "::1", "0.0.0.0/0"]);
        assert!(t.contains(ip("192.0.2.200")));
        assert!(t.contains(ip("2001:db8:1::5")));
        assert!(t.contains(ip("::1")));
        assert!(t.contains(ip("8.8.8.8")));
        assert!(!trusted(&["192.0.2.0/24"]).contains(ip("192.0.3.1")));
        assert!(!trusted(&["2001:db8::/32"]).contains(ip("192.0.2.1")));
        let problems =
            TrustedProxies::parse(["192.0.2.1/24", "proxy.example", "10.0.0.0/33", "::/129"])
                .unwrap_err();
        assert_eq!(problems.len(), 4, "{problems:?}");
        assert!(problems[0].contains("host bits"), "{problems:?}");
    }

    #[tokio::test]
    async fn extractor_reads_connect_info_and_the_extension() {
        let request = axum::http::Request::builder()
            .header("x-forwarded-for", CLIENT)
            .body(())
            .unwrap();
        let (mut parts, ()) = request.into_parts();
        let got = ClientIp::from_request_parts(&mut parts, &()).await.unwrap();
        assert_eq!(
            got,
            ClientIp {
                ip: None,
                https: None
            }
        );

        let peer: SocketAddr = format!("{PROXY}:40000").parse().unwrap();
        parts.extensions.insert(ConnectInfo(peer));
        let got = ClientIp::from_request_parts(&mut parts, &()).await.unwrap();
        assert_eq!(got.ip, Some(ip(PROXY)), "no extension: nobody is trusted");

        parts.extensions.insert(trusted(&[PROXY]));
        let got = ClientIp::from_request_parts(&mut parts, &()).await.unwrap();
        assert_eq!(got.ip, Some(ip(CLIENT)));
    }
}
