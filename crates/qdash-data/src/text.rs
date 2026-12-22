//! Text the publishers write: HTML references inside titles and table cells,
//! and whole-word search in Vietnamese.

use std::borrow::Cow;

/// Named references met in Vietnamese pages and titles: the markup ones, the
/// usual punctuation, and the Latin-1 letters (`&agrave;`).
const NAMED: &[(&str, char)] = &[
    ("amp", '&'),
    ("lt", '<'),
    ("gt", '>'),
    ("quot", '"'),
    ("apos", '\''),
    ("nbsp", '\u{a0}'),
    ("hellip", '…'),
    ("ndash", '–'),
    ("mdash", '—'),
    ("lsquo", '‘'),
    ("rsquo", '’'),
    ("sbquo", '‚'),
    ("ldquo", '“'),
    ("rdquo", '”'),
    ("bdquo", '„'),
    ("laquo", '«'),
    ("raquo", '»'),
    ("bull", '•'),
    ("middot", '·'),
    ("deg", '°'),
    ("copy", '©'),
    ("reg", '®'),
    ("trade", '™'),
    ("times", '×'),
    ("euro", '€'),
    ("pound", '£'),
    ("yen", '¥'),
    ("sect", '§'),
    ("frac12", '½'),
    ("frac14", '¼'),
    ("frac34", '¾'),
    ("sup2", '²'),
    ("sup3", '³'),
    ("plusmn", '±'),
    ("Agrave", 'À'),
    ("Aacute", 'Á'),
    ("Acirc", 'Â'),
    ("Atilde", 'Ã'),
    ("Egrave", 'È'),
    ("Eacute", 'É'),
    ("Ecirc", 'Ê'),
    ("Igrave", 'Ì'),
    ("Iacute", 'Í'),
    ("ETH", 'Ð'),
    ("Ograve", 'Ò'),
    ("Oacute", 'Ó'),
    ("Ocirc", 'Ô'),
    ("Otilde", 'Õ'),
    ("Ugrave", 'Ù'),
    ("Uacute", 'Ú'),
    ("Yacute", 'Ý'),
    ("agrave", 'à'),
    ("aacute", 'á'),
    ("acirc", 'â'),
    ("atilde", 'ã'),
    ("egrave", 'è'),
    ("eacute", 'é'),
    ("ecirc", 'ê'),
    ("igrave", 'ì'),
    ("iacute", 'í'),
    ("ograve", 'ò'),
    ("oacute", 'ó'),
    ("ocirc", 'ô'),
    ("otilde", 'õ'),
    ("ugrave", 'ù'),
    ("uacute", 'ú'),
    ("yacute", 'ý'),
];

/// The longest reference name read, in bytes.
const MAX_NAME: usize = 10;

/// Replaces HTML references once (`&amp;quot;` becomes `&quot;`). What is
/// not a known reference stays as it came: this is display text, never
/// markup, and templates escape it.
pub fn unescape_html(s: &str) -> Cow<'_, str> {
    if !s.contains('&') {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some((head, after)) = rest.split_once('&') {
        out.push_str(head);
        // Only as far as the longest name: a search to the end of the text at
        // every `&` would take minutes on a hostile one.
        let end = after.bytes().take(MAX_NAME + 1).position(|b| b == b';');
        let found = end.and_then(|i| {
            let tail = after.get(i.saturating_add(1)..)?;
            Some((reference(after.get(..i)?)?, tail))
        });
        match found {
            Some((c, tail)) => {
                out.push(c);
                rest = tail;
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

fn reference(name: &str) -> Option<char> {
    let Some(number) = name.strip_prefix('#') else {
        return NAMED.iter().find(|(n, _)| *n == name).map(|(_, c)| *c);
    };
    let code = match number.strip_prefix(['x', 'X']) {
        Some(hex) if hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
            u32::from_str_radix(hex, 16).ok()?
        }
        None if number.bytes().all(|b| b.is_ascii_digit()) => number.parse().ok()?,
        _ => return None,
    };
    char::from_u32(code).filter(|c| *c != '\0')
}

/// A letter, a digit or `_`.
pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether `text` holds `phrase` between word boundaries: a boundary lies
/// where a word character meets a non-word character or an end of the text.
/// A phrase that ends in a space thus needs a word after it. Both must be in
/// the same case.
pub fn has_phrase(text: &str, phrase: &str) -> bool {
    let (Some(first), Some(last)) = (phrase.chars().next(), phrase.chars().next_back()) else {
        return false;
    };
    text.match_indices(phrase).any(|(at, _)| {
        let before = text.get(..at).and_then(|t| t.chars().next_back());
        let after = at
            .checked_add(phrase.len())
            .and_then(|end| text.get(end..))
            .and_then(|t| t.chars().next());
        before.is_some_and(is_word) != is_word(first) && after.is_some_and(is_word) != is_word(last)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_are_replaced_once() {
        assert_eq!(unescape_html("Gi&aacute; v&agrave;ng"), "Giá vàng");
        assert_eq!(unescape_html("&#273;&#x1EC9; &amp;quot;"), "đỉ &quot;");
        assert_eq!(
            unescape_html("A & B &nope; &#0; &#xZZ; &"),
            "A & B &nope; &#0; &#xZZ; &"
        );
        assert!(matches!(unescape_html("không có gì"), Cow::Borrowed(_)));
    }

    #[test]
    fn phrases_need_word_boundaries() {
        assert!(has_phrase("tổng thống mỹ nói", "mỹ"));
        assert!(has_phrase("mỹ", "mỹ"));
        assert!(has_phrase("“mỹ”", "mỹ"));
        assert!(!has_phrase("mỹphẩm", "mỹ"));
        assert!(!has_phrase("ngành", "nga"));
        assert!(has_phrase("ngành và nga", "nga"));
        // A trailing space asks for a following word.
        assert!(has_phrase("giá đất tăng", "đất "));
        assert!(!has_phrase("giá đất ", "đất "));
        assert!(!has_phrase("gì", ""));
    }
}
