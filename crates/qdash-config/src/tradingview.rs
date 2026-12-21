//! TradingView's own widget pages, framed directly (B4, release 1.1.1).
//!
//! A widget page lives at `<host>/embed-widget/<widget>/` on a TradingView
//! host and reads its settings from the address: JSON in the fragment
//! (`#` + `encodeURIComponent(JSON.stringify(settings))`, as TradingView's
//! embed scripts write it), the language also as `?locale=`. The config
//! writes such an address with the settings as plain JSON after `#`
//! (`config/example/qdash.toml`); qdash sets `colorTheme` from the page's
//! theme and `locale` from its language, and writes the fragment encoded.
//!
//! The frame is a third-party origin, so its sandbox may keep
//! `allow-same-origin` (the origin is TradingView's, never the page's), and
//! TradingView sees the page as the frame's ancestor (an opaque origin made
//! it refuse its quotes socket in 1.1.0).

use serde_json::{Map, Value};

use crate::Lang;

/// The hosts of TradingView's widget pages (the first is the one its embed
/// scripts use; the second is their fallback).
pub const HOSTS: &[&str] = &[
    "https://www.tradingview-widget.com",
    "https://s.tradingview.com",
];

/// The path every widget page starts with.
const PATH: &str = "/embed-widget/";

/// `url` names a TradingView widget page (its settings are then checked
/// and themed).
pub fn is_widget(url: &str) -> bool {
    HOSTS.iter().any(|host| {
        url.strip_prefix(host)
            .and_then(|rest| rest.strip_prefix(PATH))
            .is_some_and(|rest| {
                let id = rest.split(['/', '?', '#']).next().unwrap_or("");
                !id.is_empty()
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            })
    })
}

/// The settings in the fragment of a widget page's address: a JSON object,
/// plain (as the config writes it, `"100%"` included) or percent-encoded.
pub fn settings(url: &str) -> Result<Map<String, Value>, String> {
    let Some((_, fragment)) = url.split_once('#') else {
        return Err("no settings after `#`".to_owned());
    };
    let parsed = match serde_json::from_str::<Value>(fragment) {
        Ok(value) => Ok(value),
        Err(_) if fragment.starts_with('%') => {
            let text = percent_decode(fragment)
                .ok_or("the settings are not valid percent-encoded UTF-8")?;
            serde_json::from_str::<Value>(&text).map_err(|e| e.to_string())
        }
        Err(e) => Err(e.to_string()),
    };
    match parsed {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err("the settings after `#` are not a JSON object".to_owned()),
        Err(e) => Err(format!("the settings after `#` are not JSON: {e}")),
    }
}

/// TradingView's name of the page language.
pub fn locale(lang: Lang) -> &'static str {
    match lang {
        Lang::Vi => "vi_VN",
        Lang::En => "en",
    }
}

/// The address the frame loads: `url` with `colorTheme` (`dark` or
/// `light`) and `locale` set in its settings and `?locale=` in its query,
/// the fragment percent-encoded. `None` when `url` is not a widget page or
/// its settings do not parse (the config check refuses both).
pub fn address(url: &str, lang: Lang, dark: bool) -> Option<String> {
    if !is_widget(url) {
        return None;
    }
    let mut map = settings(url).ok()?;
    let locale = locale(lang);
    map.insert(
        "colorTheme".to_owned(),
        Value::from(if dark { "dark" } else { "light" }),
    );
    map.insert("locale".to_owned(), Value::from(locale));
    let base = url.split_once('#').map_or(url, |(b, _)| b);
    let (path, query) = base.split_once('?').unwrap_or((base, ""));
    let mut pairs: Vec<&str> = query
        .split('&')
        .filter(|p| !p.is_empty() && *p != "locale" && !p.starts_with("locale="))
        .collect();
    let locale_pair = format!("locale={locale}");
    pairs.push(&locale_pair);
    let json = Value::Object(map).to_string();
    Some(format!(
        "{path}?{}#{}",
        pairs.join("&"),
        encode_component(&json)
    ))
}

/// `%XX` sequences to bytes, then UTF-8; anything else is kept.
fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// JavaScript's `encodeURIComponent`: everything but `A–Z a–z 0–9
/// - _ . ! ~ * ' ( )` as `%XX` of its UTF-8 bytes.
fn encode_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHART: &str = "https://www.tradingview-widget.com/embed-widget/mini-symbol-overview/\
                         #{\"symbol\":\"OANDA:XAUUSD\",\"isTransparent\":true}";

    #[test]
    fn widget_pages_are_recognised() {
        assert!(is_widget(CHART));
        assert!(is_widget(
            "https://s.tradingview.com/embed-widget/tickers/?locale=en#%7B%7D"
        ));
        for other in [
            "https://www.tradingview.com/embed-widget/tickers/#{}",
            "https://www.tradingview-widget.com/widget/tickers/#{}",
            "https://www.tradingview-widget.com/embed-widget//#{}",
            "https://www.tradingview-widget.com.evil.example/embed-widget/tickers/#{}",
            "https://embed.windy.com/embed2.html",
        ] {
            assert!(!is_widget(other), "{other}");
        }
    }

    #[test]
    fn settings_parse_plain_or_encoded() {
        assert_eq!(settings(CHART).unwrap()["symbol"], "OANDA:XAUUSD");
        let encoded = "https://s.tradingview.com/embed-widget/tickers/#%7B%22a%22%3A1%7D";
        assert_eq!(settings(encoded).unwrap()["a"], 1);
        assert!(settings("https://s.tradingview.com/embed-widget/tickers/").is_err());
        assert!(settings("https://s.tradingview.com/embed-widget/tickers/#[1]").is_err());
        assert!(settings("https://s.tradingview.com/embed-widget/tickers/#{x").is_err());
        assert!(settings("https://s.tradingview.com/embed-widget/tickers/#%E0%A4").is_err());
    }

    #[test]
    fn the_address_carries_theme_and_language() {
        let vi = address(CHART, Lang::Vi, false).unwrap();
        assert_eq!(
            vi,
            "https://www.tradingview-widget.com/embed-widget/mini-symbol-overview/?locale=vi_VN\
             #%7B%22colorTheme%22%3A%22light%22%2C%22isTransparent%22%3Atrue%2C\
             %22locale%22%3A%22vi_VN%22%2C%22symbol%22%3A%22OANDA%3AXAUUSD%22%7D"
        );
        let en = address(&vi, Lang::En, true).unwrap();
        assert!(en.contains("/?locale=en#"), "{en}");
        let back = settings(&en).unwrap();
        assert_eq!(back["colorTheme"], "dark");
        assert_eq!(back["locale"], "en");
        assert_eq!(back["symbol"], "OANDA:XAUUSD");
        // other query pairs stay, an old locale goes
        let q = "https://s.tradingview.com/embed-widget/tickers/?a=1&locale=fr#{}";
        assert!(
            address(q, Lang::Vi, false)
                .unwrap()
                .starts_with("https://s.tradingview.com/embed-widget/tickers/?a=1&locale=vi_VN#")
        );
        assert_eq!(
            address("https://embed.windy.com/x#{}", Lang::Vi, true),
            None
        );
    }
}
