//! Loader: read the file, pass 1 (`toml::from_str` into the model: syntax,
//! types, unknown and missing keys), then pass 2 ([`crate::validate`]).

use std::path::Path;
use std::time::SystemTime;

use crate::model::Config;
use crate::validate::{Report, validate};
use crate::{Loaded, Problem, Severity};

pub(crate) fn load(path: &Path) -> Result<Loaded, Vec<Problem>> {
    let file = path.display().to_string();
    let source = std::fs::read_to_string(path)
        .map_err(|e| vec![Problem::new(format!("{file}: cannot read the file: {e}"))])?;
    load_str(&source, &file)
}

pub(crate) fn load_str(source: &str, file: &str) -> Result<Loaded, Vec<Problem>> {
    let loaded_at = SystemTime::now();
    let mut report = Report::new(source, file);
    let config = match toml::from_str::<Config>(source) {
        Ok(config) => config,
        Err(e) => {
            let help = pass1_help(source, e.span(), e.message());
            report.push(Severity::Error, e.span(), e.message().trim_end(), help);
            return Err(report.finish());
        }
    };
    validate(&config, &mut report);
    let problems = report.finish();
    if problems.iter().any(Problem::is_error) {
        return Err(problems);
    }
    Ok(Loaded {
        config,
        warnings: problems,
        loaded_at,
    })
}

/// A `help:` line for pass-1 messages that mislead on their own.
fn pass1_help(source: &str, span: Option<std::ops::Range<usize>>, message: &str) -> Option<String> {
    let span = span?;
    let line_start = source[..span.start.min(source.len())]
        .rfind('\n')
        .map_or(0, |i| i + 1);
    let line = source[line_start..]
        .lines()
        .next()
        .unwrap_or("")
        .trim_start();
    // RQ-02 trap 5: `[[bookmarks.links]]` written before its first `[[bookmarks]]`
    // makes the parent a plain table, and the later `[[bookmarks]]` header reads
    // as a duplicate key.
    if message.contains("duplicate key") && line.starts_with("[[") {
        return Some(
            "a `[[parent.child]]` table must come after its `[[parent]]` header; \
             move it below the entry it belongs to"
                .to_owned(),
        );
    }
    if message.contains("string values must be quoted") || message.contains("expected `nan`") {
        return Some(
            "write text in double quotes, for example icon = \"claude\"; TOML has no null, \
             so leave an optional key out instead"
                .to_owned(),
        );
    }
    // RQ-02 trap 2: a key written below the next `[header]` belongs to that
    // table, so this one reports it missing at its own header.
    if message.starts_with("missing field") && line.starts_with('[') {
        return Some(
            "add the key to this table; a key written below a later `[header]` belongs to that table"
                .to_owned(),
        );
    }
    None
}
