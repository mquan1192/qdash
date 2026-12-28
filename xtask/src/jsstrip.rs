//! Comment and indentation strip for the shipped JavaScript (R2-20b): the
//! modules, the inline bootstrap and the service worker lose their comments,
//! leading indentation, trailing spaces, blank lines, repeated spaces
//! between tokens and the spaces around a punctuator that joins with
//! nothing ([`is_tight`]).
//!
//! Token-aware, but not a minifier: strings, template literals (with
//! `${…}` nested to any depth) and regular expression literals are copied as
//! they are, and every line break between statements stays, so automatic
//! semicolon insertion sees what it saw before. A block comment that spans
//! lines becomes one line break; one inside a line becomes one space when it
//! separated two tokens. `/*! … */` comments (licences) are kept.
//!
//! Regex or division: a `/` that is not a comment starts a regular
//! expression when the previous token cannot end a value: the start, an
//! operator or punctuator other than `)` and `]`, or a keyword such as
//! `return` or `typeof` (not after a `.`). The two cases this rule gets
//! wrong, a regex right after `if (…)` and a division right after a postfix
//! `++` / `--`, are not written in `web/`; the second fails the build
//! ("regex not closed") rather than passing through, and the first copies
//! the regex as code, which only matters if it holds a quote or `//`.

/// Keywords after which an expression (so a regex) can start.
const EXPRESSION_AFTER: [&str; 14] = [
    "return",
    "typeof",
    "instanceof",
    "in",
    "of",
    "new",
    "delete",
    "void",
    "throw",
    "case",
    "do",
    "else",
    "yield",
    "await",
];

/// What the previous significant token allows next.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Prev {
    /// An expression may start: a `/` opens a regex.
    Operator,
    /// A value just ended: a `/` divides.
    Value,
}

/// The output and whether nothing but white space was seen on its line.
struct Out {
    text: String,
    line_start: bool,
}

impl Out {
    fn token(&mut self, c: char) {
        self.text.push(c);
        self.line_start = false;
    }

    fn tokens(&mut self, s: &[char]) {
        self.text.extend(s);
        self.line_start = false;
    }

    /// A punctuator of code: the space before a tight one goes. A space at
    /// the end of the text is always code: strings, regexes and template
    /// text end with their own closing character.
    fn punct(&mut self, c: char) {
        if is_tight(c) && !self.line_start && self.text.ends_with(' ') {
            self.text.pop();
        }
        self.token(c);
    }

    /// One white space character between tokens is kept, none after a tight
    /// punctuator; indentation and the rest of a run are not.
    fn space(&mut self, c: char) {
        if !self.line_start && !self.text.ends_with(|p| is_space(p) || is_tight(p)) {
            self.text.push(c);
        }
    }

    /// Ends a line: trailing spaces go, and a line that held nothing is not
    /// written. Only code white space can be trailing here: string and
    /// template contents always end with their closing quote.
    fn newline(&mut self) {
        let kept = self.text.trim_end_matches(is_space).len();
        self.text.truncate(kept);
        if !self.text.is_empty() && !self.text.ends_with('\n') {
            self.text.push('\n');
        }
        self.line_start = true;
    }
}

/// `text` without comments, indentation, trailing spaces and blank lines;
/// ends with one line break unless empty. `name` is used in errors.
pub(crate) fn strip_js(name: &str, text: &str) -> Result<String, String> {
    let s: Vec<char> = text.chars().collect();
    let err = |what: &str, at: usize| {
        let line = 1 + s[..at.min(s.len())].iter().filter(|c| **c == '\n').count();
        format!("{name}:{line}: {what}")
    };
    let mut out = Out {
        text: String::with_capacity(text.len()),
        line_start: true,
    };
    let mut prev = Prev::Operator;
    let mut after_dot = false;
    // One entry per open `${`: the depth of `{` opened inside it.
    let mut substitutions: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let next = s.get(i + 1).copied();
        match c {
            '\n' => {
                out.newline();
                i += 1;
                continue;
            }
            c if is_space(c) => {
                out.space(c);
                i += 1;
                continue;
            }
            '/' if next == Some('/') => {
                while i < s.len() && s[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            '/' if next == Some('*') => {
                let end =
                    find(&s, i + 2, &['*', '/']).ok_or_else(|| err("comment not closed", i))? + 2;
                if s.get(i + 2) == Some(&'!') {
                    out.tokens(&s[i..end]);
                } else if s[i..end].contains(&'\n') {
                    out.newline();
                } else if !out.line_start
                    && !out
                        .text
                        .ends_with(|c: char| c.is_whitespace() || is_bracket(c))
                    && s.get(end)
                        .is_some_and(|c| !c.is_whitespace() && !is_bracket(*c))
                {
                    // `a/**/b` and `+/**/+` must not join.
                    out.text.push(' ');
                }
                i = end;
                continue;
            }
            '/' if prev == Prev::Operator => {
                i = regex(&s, i, &mut out).ok_or_else(|| err("regex not closed", i))?;
                prev = Prev::Value;
            }
            '"' | '\'' => {
                i = string(&s, i, &mut out).ok_or_else(|| err("string not closed", i))?;
                prev = Prev::Value;
            }
            '`' => {
                out.token('`');
                let (end, open) =
                    template(&s, i + 1, &mut out).ok_or_else(|| err("template not closed", i))?;
                if open {
                    substitutions.push(0);
                    prev = Prev::Operator;
                } else {
                    prev = Prev::Value;
                }
                i = end;
            }
            '{' => {
                if let Some(depth) = substitutions.last_mut() {
                    *depth += 1;
                }
                out.punct('{');
                prev = Prev::Operator;
                i += 1;
            }
            '}' => {
                out.punct('}');
                i += 1;
                prev = Prev::Operator;
                match substitutions.last_mut() {
                    Some(0) => {
                        substitutions.pop();
                        let (end, open) = template(&s, i, &mut out)
                            .ok_or_else(|| err("template not closed", i))?;
                        if open {
                            substitutions.push(0);
                        } else {
                            prev = Prev::Value;
                        }
                        i = end;
                    }
                    Some(depth) => *depth -= 1,
                    None => {}
                }
            }
            c if is_ident(c) => {
                let start = i;
                while i < s.len() && is_ident(s[i]) {
                    i += 1;
                }
                let word: String = s[start..i].iter().collect();
                out.tokens(&s[start..i]);
                prev = if !after_dot && EXPRESSION_AFTER.contains(&word.as_str()) {
                    Prev::Operator
                } else {
                    Prev::Value
                };
            }
            ')' | ']' => {
                out.punct(c);
                prev = Prev::Value;
                i += 1;
            }
            _ => {
                out.punct(c);
                prev = Prev::Operator;
                i += 1;
            }
        }
        after_dot = c == '.';
    }
    if !substitutions.is_empty() {
        return Err(err("template not closed", s.len()));
    }
    out.newline();
    Ok(out.text)
}

/// Horizontal white space (line breaks are handled apart).
fn is_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\r' | '\u{b}' | '\u{c}' | '\u{a0}' | '\u{feff}'
    )
}

/// Punctuators next to which no token can join.
fn is_bracket(c: char) -> bool {
    matches!(c, '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';')
}

/// Punctuators that mean the same with or without a space beside them. Not
/// `+`, `-` and `/` (`a + +b`, a comment), `.` (`1 .x`), nor `<` and `!`
/// (`a < !--b` would open an HTML comment in the inline bootstrap).
fn is_tight(c: char) -> bool {
    is_bracket(c) || matches!(c, '=' | '>' | '&' | '|' | '?' | ':')
}

/// Identifier and number characters; any non-ASCII character counts, so a
/// Vietnamese identifier or a stray symbol is copied as a word.
fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$' || !c.is_ascii()
}

/// Index of the first `pat` at or after `from`.
fn find(s: &[char], from: usize, pat: &[char]) -> Option<usize> {
    (from..s.len().saturating_sub(pat.len() - 1)).find(|&j| s[j..].starts_with(pat))
}

/// Copies the string opened at `s[i]`; returns the index after it.
fn string(s: &[char], i: usize, out: &mut Out) -> Option<usize> {
    let quote = s[i];
    let mut j = i + 1;
    while j < s.len() {
        match s[j] {
            '\\' => j += 2,
            '\n' => return None,
            c if c == quote => {
                out.tokens(&s[i..=j]);
                return Some(j + 1);
            }
            _ => j += 1,
        }
    }
    None
}

/// Copies the regex opened at `s[i]` (its flags follow as a word); returns
/// the index after the closing `/`.
fn regex(s: &[char], i: usize, out: &mut Out) -> Option<usize> {
    let mut class = false;
    let mut j = i + 1;
    while j < s.len() {
        match s[j] {
            '\\' => j += 1,
            '\n' => return None,
            '[' => class = true,
            ']' => class = false,
            '/' if !class => {
                out.tokens(&s[i..=j]);
                return Some(j + 1);
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// Copies template text from `s[i]` up to and including the closing
/// backtick (`false`) or the `${` of a substitution (`true`).
fn template(s: &[char], i: usize, out: &mut Out) -> Option<(usize, bool)> {
    let mut j = i;
    while j < s.len() {
        match s[j] {
            '\\' => j += 2,
            '`' => {
                out.tokens(&s[i..=j]);
                return Some((j + 1, false));
            }
            '$' if s.get(j + 1) == Some(&'{') => {
                out.tokens(&s[i..j + 2]);
                return Some((j + 2, true));
            }
            _ => j += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(js: &str) -> String {
        strip_js("t.js", js).unwrap()
    }

    #[test]
    fn comments_indentation_and_blank_lines_go() {
        let js = "// head\n\nfunction f(a) {\n  // inside\n  return a; // trailing\n}\n\n\n/* block */\nconst b = 1;   \n";
        assert_eq!(strip(js), "function f(a){\nreturn a;\n}\nconst b=1;\n");
        assert_eq!(strip(""), "");
        assert_eq!(strip("// only\n\n"), "");
        assert_eq!(strip("x()"), "x()\n");
    }

    #[test]
    fn a_url_in_a_string_is_not_a_comment() {
        let js = "const u = \"https://x\"; // gone\nconst v = 'a//b' + \"/*\";\n";
        assert_eq!(
            strip(js),
            "const u=\"https://x\";\nconst v='a//b' + \"/*\";\n"
        );
    }

    #[test]
    fn end_of_comment_inside_a_string_stays() {
        assert_eq!(
            strip("/* a */ const s = \"*/\"; /* b */\n"),
            "const s=\"*/\";\n"
        );
        assert_eq!(strip("const s = '\\'*/'; // x\n"), "const s='\\'*/';\n");
    }

    #[test]
    fn regex_literals_are_copied() {
        assert_eq!(strip("const r = /\\/\\*/;\n"), "const r=/\\/\\*/;\n");
        assert_eq!(strip("x.split(/\\s+/) // c\n"), "x.split(/\\s+/)\n");
        // A slash in a class does not close the regex.
        assert_eq!(
            strip("const m = /^(\\d) ?[/.-] ?(\\d)$/.exec(q); // c\n"),
            "const m=/^(\\d) ?[/.-] ?(\\d)$/.exec(q);\n"
        );
        // Quotes in a regex do not open strings.
        assert_eq!(strip("f(/[\"'`]/g) // c\n"), "f(/[\"'`]/g)\n");
        assert_eq!(
            strip("return /\\d/.test(s); // c\n"),
            "return /\\d/.test(s);\n"
        );
        assert_eq!(
            strip("if (typeof /x/ === \"object\") y();\n"),
            "if(typeof /x/===\"object\")y();\n"
        );
    }

    #[test]
    fn division_is_not_a_regex() {
        assert_eq!(strip("const d = a / b / c; // c\n"), "const d=a / b / c;\n");
        assert_eq!(
            strip("const e = (a + 1) / 2 / x[0] / 3; // c\n"),
            "const e=(a + 1)/ 2 / x[0]/ 3;\n"
        );
        assert_eq!(strip("o.return / 2 // c\n"), "o.return / 2\n");
        assert_eq!(strip("n/1e3-m // c\n"), "n/1e3-m\n");
    }

    #[test]
    fn templates_and_their_substitutions() {
        assert_eq!(
            strip("const t = `${ \"//\" }`; // c\n"),
            "const t=`${\"//\"}`;\n"
        );
        // Template text keeps its line breaks and indentation.
        let js = "const h = `<a>\n    // not a comment\n\n  </a>`;\n";
        assert_eq!(strip(js), js.replacen(" = ", "=", 1));
        // Nested templates, braces and comments inside substitutions.
        assert_eq!(
            strip("const n = `a${ {b: `c${d /* e */}f`}.b }g`; // h\n"),
            "const n=`a${{b:`c${d}f`}.b}g`;\n"
        );
        // A regex may start a substitution; a division may follow one.
        assert_eq!(
            strip("const r = `${/x/.source}` / 2;\n"),
            "const r=`${/x/.source}` / 2;\n"
        );
        assert_eq!(strip("f(`$`, `\\``) // c\n"), "f(`$`,`\\``)\n");
    }

    #[test]
    fn block_comments_keep_line_breaks_and_separators() {
        // A multi-line comment is a line break (ASI after `return`).
        assert_eq!(strip("return /*\n*/ x;\n"), "return\nx;\n");
        assert_eq!(strip("a/**/b\n"), "a b\n");
        assert_eq!(strip("a /* c */ b\n"), "a b\n");
        assert_eq!(strip("a + /**/+b\n"), "a + +b\n");
        assert_eq!(strip("x = a  +   b;\n"), "x=a + b;\n");
        assert_eq!(strip("f(/* c */)\n"), "f()\n");
        assert_eq!(strip("  /** doc */\n  f();\n"), "f();\n");
    }

    #[test]
    fn spaces_around_tight_punctuators_go() {
        assert_eq!(
            strip("import { a, b } from \"./c.js\";\n"),
            "import{a,b}from \"./c.js\";\n"
        );
        assert_eq!(
            strip("const f = (a) => a ?? .5;\n"),
            "const f=(a)=>a??.5;\n"
        );
        assert_eq!(strip("x = c ? .5 : 1;\n"), "x=c?.5:1;\n");
        // Spaces that keep two tokens apart, and line breaks, stay.
        assert_eq!(strip("a < !--b;\nreturn !c\n"), "a < !--b;\nreturn !c\n");
        assert_eq!(strip("a - -b; c in d\n"), "a - -b;c in d\n");
        assert_eq!(strip("s = ` = ${ a } = `;\n"), "s=` = ${a} = `;\n");
    }

    #[test]
    fn licence_comments_stay() {
        assert_eq!(
            strip("/*! (c) X, MIT */\n// gone\nf();\n"),
            "/*! (c) X, MIT */\nf();\n"
        );
    }

    #[test]
    fn mistakes_are_reported_with_the_line() {
        for (js, what) in [
            ("a;\n/* open", "t.js:2: comment not closed"),
            ("const s = \"x;\n", "t.js:1: string not closed"),
            ("const r = /x;\n", "t.js:1: regex not closed"),
            ("const t = `x;\n", "t.js:1: template not closed"),
            ("const t = `${x;\n", "t.js:2: template not closed"),
        ] {
            assert_eq!(strip_js("t.js", js).unwrap_err(), what, "{js}");
        }
    }

    #[test]
    fn stripping_twice_changes_nothing() {
        let js =
            "/* a */\nconst x = `${ y /* z */ }` / 2;  // w\n\n  if (a) {\n    b(/\\/\\*/);\n  }\n";
        let once = strip(js);
        assert_eq!(strip(&once), once);
    }

    /// Every script of `web/` strips, and stripping is stable on the result.
    #[test]
    fn the_shipped_scripts_strip() {
        let web = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../web");
        let mut files = vec![web.join("sw.js")];
        let mut dirs = vec![web.join("js")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "js") {
                    files.push(path);
                }
            }
        }
        assert!(files.len() > 10);
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            let name = path.display().to_string();
            let once = strip_js(&name, &text).unwrap();
            assert!(once.len() <= text.len(), "{name}");
            assert_eq!(strip_js(&name, &once).unwrap(), once, "{name}");
        }
    }
}
