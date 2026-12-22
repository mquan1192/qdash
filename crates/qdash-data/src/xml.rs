//! A small, non-validating XML reader for Atom, RSS and the bank's
//! rates, safe on hostile
//! input: no DTD (a `<!DOCTYPE` is refused, so no entity can be declared
//! or fetched), only the five predefined entities and character
//! references, CDATA as text, comments and processing instructions
//! skipped, namespaces resolved, and hard limits on size, depth and node
//! count. Never recursive while reading. A truncated document is a `parse`
//! error.

use std::borrow::Cow;

use crate::http::{ErrorKind, FetchError};

/// Largest document read.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;
/// Deepest element nesting (an Atom feed needs 5).
pub const MAX_DEPTH: usize = 32;
/// Elements and text nodes together (a 15-entry feed has about 500).
pub const MAX_NODES: usize = 20_000;
/// Attributes on one element.
pub const MAX_ATTRS: usize = 32;

const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Namespace URI; `None` outside any namespace.
    pub ns: Option<String>,
    pub local: String,
    /// Attributes without a prefix (`xmlns` declarations excluded).
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Element(Element),
    /// Character data and CDATA, entities decoded.
    Text(String),
}

impl Element {
    pub fn is(&self, ns: &str, local: &str) -> bool {
        self.ns.as_deref() == Some(ns) && self.local == local
    }

    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| match n {
            Node::Element(e) => Some(e),
            Node::Text(_) => None,
        })
    }

    pub fn child(&self, ns: &str, local: &str) -> Option<&Element> {
        self.elements().find(|e| e.is(ns, local))
    }

    /// The first child without a namespace called `local`.
    pub fn find(&self, local: &str) -> Option<&Element> {
        self.elements().find(|e| e.ns.is_none() && e.local == local)
    }

    /// Every element without a namespace called `local`, at any depth, in
    /// document order.
    pub fn descendants(&self, local: &str) -> Vec<&Element> {
        let mut out = Vec::new();
        let mut open: Vec<&Element> = vec![self];
        while let Some(e) = open.pop() {
            if e.ns.is_none() && e.local == local {
                out.push(e);
            }
            let from = open.len();
            open.extend(e.elements());
            if let Some(new) = open.get_mut(from..) {
                new.reverse();
            }
        }
        out
    }

    /// The character data directly inside, joined.
    pub fn text(&self) -> String {
        self.children
            .iter()
            .filter_map(|n| match n {
                Node::Text(t) => Some(t.as_str()),
                Node::Element(_) => None,
            })
            .collect()
    }

    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

fn err(detail: impl Into<String>) -> FetchError {
    FetchError::new(ErrorKind::Parse, format!("XML: {}", detail.into()))
}

struct Open {
    el: Element,
    qname: String,
    scope_len: usize,
}

struct Reader {
    stack: Vec<Open>,
    /// `(prefix, uri)`; prefix `""` is the default namespace, uri `""`
    /// undeclares it.
    scopes: Vec<(String, String)>,
    root: Option<Element>,
    nodes: usize,
}

impl Reader {
    fn count(&mut self) -> Result<(), FetchError> {
        self.nodes = self.nodes.saturating_add(1);
        if self.nodes > MAX_NODES {
            return Err(FetchError::new(ErrorKind::TooLarge, "XML: too many nodes"));
        }
        Ok(())
    }

    fn text(&mut self, t: Cow<'_, str>) -> Result<(), FetchError> {
        let Some(top) = self.stack.last_mut() else {
            return if t.trim().is_empty() {
                Ok(())
            } else {
                Err(err("text outside the root element"))
            };
        };
        if t.is_empty() {
            return Ok(());
        }
        if let Some(Node::Text(prev)) = top.el.children.last_mut() {
            prev.push_str(&t);
            return Ok(());
        }
        top.el.children.push(Node::Text(t.into_owned()));
        self.count()
    }

    fn close(&mut self, el: Element) -> Result<(), FetchError> {
        match self.stack.last_mut() {
            Some(parent) => parent.el.children.push(Node::Element(el)),
            None => self.root = Some(el),
        }
        Ok(())
    }

    fn lookup(&self, prefix: &str) -> Option<&str> {
        self.scopes
            .iter()
            .rev()
            .find(|(p, _)| p == prefix)
            .map(|(_, u)| u.as_str())
    }

    /// A start tag's inside (between `<` and `>`, the `/` of an empty
    /// element removed).
    fn start(&mut self, inner: &str, empty: bool) -> Result<(), FetchError> {
        if self.stack.is_empty() && self.root.is_some() {
            return Err(err("a second root element"));
        }
        if self.stack.len() >= MAX_DEPTH {
            return Err(err("elements nested too deep"));
        }
        self.count()?;
        let name_end = inner
            .find(|c: char| c.is_ascii_whitespace())
            .unwrap_or(inner.len());
        let (qname, attr_text) = inner.split_at_checked(name_end).unwrap_or((inner, ""));
        check_name(qname)?;
        let raw_attrs = attributes(attr_text)?;
        let scope_len = self.scopes.len();
        let mut attrs = Vec::new();
        for (k, v) in raw_attrs {
            if k == "xmlns" {
                self.scopes.push((String::new(), v.into_owned()));
            } else if let Some(p) = k.strip_prefix("xmlns:") {
                if v.is_empty() || p == "xmlns" || p == "xml" {
                    return Err(err("a bad namespace declaration"));
                }
                self.scopes.push((p.to_owned(), v.into_owned()));
            } else if !k.contains(':') {
                attrs.push((k.to_owned(), v.into_owned()));
            }
        }
        let (prefix, local) = match qname.split_once(':') {
            Some((p, l)) => (p, l),
            None => ("", qname),
        };
        let ns = match self.lookup(prefix) {
            Some("") | None if prefix.is_empty() => None,
            Some(uri) => Some(uri.to_owned()),
            None => return Err(err("an unbound namespace prefix")),
        };
        let el = Element {
            ns,
            local: local.to_owned(),
            attrs,
            children: Vec::new(),
        };
        if empty {
            self.scopes.truncate(scope_len);
            self.close(el)
        } else {
            self.stack.push(Open {
                el,
                qname: qname.to_owned(),
                scope_len,
            });
            Ok(())
        }
    }

    fn end(&mut self, qname: &str) -> Result<(), FetchError> {
        let top = self
            .stack
            .pop()
            .ok_or_else(|| err("an end tag without a start tag"))?;
        if top.qname != qname {
            return Err(err("mismatched end tag"));
        }
        self.scopes.truncate(top.scope_len);
        self.close(top.el)
    }
}

/// Reads a whole document into its root element.
pub fn parse(body: &[u8]) -> Result<Element, FetchError> {
    if body.len() > MAX_BYTES {
        return Err(FetchError::new(
            ErrorKind::TooLarge,
            "XML: the document is too large",
        ));
    }
    let text = std::str::from_utf8(body).map_err(|_| err("not UTF-8"))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut r = Reader {
        stack: Vec::new(),
        scopes: vec![("xml".to_owned(), XML_NS.to_owned())],
        root: None,
        nodes: 0,
    };
    // `rest` is what is left to read; each step takes a piece off its
    // head (no byte offsets, so no cut inside a character).
    let mut rest = text;
    while !rest.is_empty() {
        if !rest.starts_with('<') {
            let end = rest.find('<').unwrap_or(rest.len());
            let (chars, tail) = rest.split_at_checked(end).unwrap_or((rest, ""));
            r.text(unescape(chars)?)?;
            rest = tail;
            continue;
        }
        if let Some(body) = rest.strip_prefix("<?") {
            (_, rest) = body
                .split_once("?>")
                .ok_or_else(|| err("an unterminated processing instruction"))?;
        } else if let Some(body) = rest.strip_prefix("<!--") {
            (_, rest) = body
                .split_once("-->")
                .ok_or_else(|| err("an unterminated comment"))?;
        } else if let Some(body) = rest.strip_prefix("<![CDATA[") {
            let (data, tail) = body
                .split_once("]]>")
                .ok_or_else(|| err("an unterminated CDATA section"))?;
            if r.stack.is_empty() {
                return Err(err("CDATA outside the root element"));
            }
            r.text(Cow::Borrowed(data))?;
            rest = tail;
        } else if rest.starts_with("<!") {
            // `<!DOCTYPE`, `<!ENTITY` and the like: no DTD is read, so
            // no entity is ever declared, expanded or fetched.
            return Err(err("a DTD or markup declaration is not accepted"));
        } else if let Some(body) = rest.strip_prefix("</") {
            let (name, tail) = body
                .split_once('>')
                .ok_or_else(|| err("the document is truncated"))?;
            r.end(name.trim_end())?;
            rest = tail;
        } else {
            let (inner, tail) = start_tag(rest)?;
            let (inner, empty) = match inner.strip_suffix('/') {
                Some(i) => (i, true),
                None => (inner, false),
            };
            r.start(inner, empty)?;
            rest = tail;
        }
    }
    if !r.stack.is_empty() {
        return Err(err("the document is truncated"));
    }
    r.root.ok_or_else(|| err("no root element"))
}

/// The start tag at the head of `s` (`<` … `>`; quoted values may hold
/// `>`): what is between the brackets, and the text after it.
fn start_tag(s: &str) -> Result<(&str, &str), FetchError> {
    let mut quote = None;
    for (i, c) in s.char_indices().skip(1) {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), '<') => return Err(err("`<` in an attribute value")),
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => {
                let (head, tail) = s.split_at_checked(i).unwrap_or((s, ""));
                let inner = head.strip_prefix('<').unwrap_or(head);
                return Ok((inner, tail.strip_prefix('>').unwrap_or(tail)));
            }
            (None, '<') => return Err(err("`<` inside a tag")),
            (None, _) => {}
        }
    }
    Err(err("the document is truncated"))
}

/// Letters, digits, `_`, `-`, `.`, non-ASCII, and at most one inner `:`.
fn check_name(name: &str) -> Result<(), FetchError> {
    let ok = !name.is_empty()
        && !name.starts_with([':', '-', '.'])
        && !name.ends_with(':')
        && name.matches(':').count() <= 1
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':') || !c.is_ascii()
        });
    if ok {
        Ok(())
    } else {
        Err(err("a bad element or attribute name"))
    }
}

/// `name="value"` pairs; no duplicates, at most [`MAX_ATTRS`].
fn attributes(mut s: &str) -> Result<Vec<(&str, Cow<'_, str>)>, FetchError> {
    let mut out: Vec<(&str, Cow<'_, str>)> = Vec::new();
    loop {
        let trimmed = s.trim_start_matches(|c: char| c.is_ascii_whitespace());
        if trimmed.is_empty() {
            return Ok(out);
        }
        if trimmed.len() == s.len() {
            return Err(err("attributes are not separated by spaces"));
        }
        s = trimmed;
        let (name, v) = s
            .split_once('=')
            .ok_or_else(|| err("an attribute without a value"))?;
        let name = name.trim_end_matches(|c: char| c.is_ascii_whitespace());
        check_name(name)?;
        let v = v.trim_start_matches(|c: char| c.is_ascii_whitespace());
        let mut chars = v.chars();
        let quote = chars
            .next()
            .filter(|&c| c == '"' || c == '\'')
            .ok_or_else(|| err("an unquoted attribute value"))?;
        let (raw, tail) = chars
            .as_str()
            .split_once(quote)
            .ok_or_else(|| err("an unterminated attribute value"))?;
        let value = unescape(raw)?;
        if out.iter().any(|(k, _)| *k == name) {
            return Err(err("a duplicate attribute"));
        }
        out.push((name, value));
        if out.len() > MAX_ATTRS {
            return Err(err("too many attributes"));
        }
        s = tail;
    }
}

/// Decodes `&lt; &gt; &amp; &quot; &apos;` and `&#…;` / `&#x…;`; any
/// other entity is an error (nothing is ever looked up or expanded).
pub fn unescape(s: &str) -> Result<Cow<'_, str>, FetchError> {
    if !s.contains('&') {
        return Ok(Cow::Borrowed(s));
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some((head, after)) = rest.split_once('&') {
        out.push_str(head);
        let (name, tail) = after
            .split_once(';')
            .filter(|(name, _)| name.len() <= 10)
            .ok_or_else(|| err("a bare `&`"))?;
        let c = match name {
            "lt" => '<',
            "gt" => '>',
            "amp" => '&',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let code = if let Some(hex) = name.strip_prefix("#x") {
                    digits(hex, 16)
                } else if let Some(dec) = name.strip_prefix('#') {
                    digits(dec, 10)
                } else {
                    None
                };
                code.and_then(char::from_u32)
                    .filter(|&c| is_xml_char(c))
                    .ok_or_else(|| err("an unknown entity or a bad character reference"))?
            }
        };
        out.push(c);
        rest = tail;
    }
    out.push_str(rest);
    Ok(Cow::Owned(out))
}

fn digits(s: &str, radix: u32) -> Option<u32> {
    if s.is_empty() || !s.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    u32::from_str_radix(s, radix).ok()
}

/// XML 1.0 `Char`.
fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r')
        || ('\u{20}'..='\u{d7ff}').contains(&c)
        || ('\u{e000}'..='\u{fffd}').contains(&c)
        || c >= '\u{10000}'
}
