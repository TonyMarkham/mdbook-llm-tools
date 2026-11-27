//! `book.toml`: loading it and checking the runbook theme is wired in.

use std::io::ErrorKind;
use std::path::Path;

use toml::{Table, Value};

use crate::report::Report;

/// The theme directory, relative to the book root.
pub const THEME_DIR: &str = "runbook";
/// The theme stylesheet, as `book.toml` lists it.
pub const THEME_CSS: &str = "runbook/runbook.css";
/// The generated contexts script, as `book.toml` lists it.
pub const THEME_CONTEXTS_JS: &str = "runbook/runbook-contexts.js";
/// The page script, as `book.toml` lists it.
pub const THEME_JS: &str = "runbook/runbook.js";

const BOOK_TOML: &str = "book.toml";
const DEFAULT_SRC: &str = "src";

/// Loads `book.toml`. Returns `None` and records the problem when it is
/// missing or invalid.
pub fn load(book: &Path, report: &mut Report) -> Option<Table> {
    let path = book.join(BOOK_TOML);

    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            report.add(
                &path,
                None,
                "missing; --book must point at the directory holding book.toml.",
            );
            return None;
        }
        Err(error) => {
            report.add(&path, None, format!("could not be read: {error}."));
            return None;
        }
    };

    match text.parse::<Table>() {
        Ok(table) => Some(table),
        Err(error) => {
            let line = error
                .span()
                .map(|span| text[..span.start.min(text.len())].matches('\n').count() + 1);
            report.add(
                &path,
                line,
                format!("invalid TOML: {}.", error.message().trim_end_matches('.')),
            );
            None
        }
    }
}

/// The book source directory name from `[book] src`, or `src`.
pub fn source_dir(config: Option<&Table>) -> &str {
    config
        .and_then(|table| table.get("book"))
        .and_then(Value::as_table)
        .and_then(|book| book.get("src"))
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_SRC)
}

/// Checks the settings the runbook theme depends on.
pub fn check(book: &Path, config: &Table, report: &mut Report) {
    let path = book.join(BOOK_TOML);
    let build = config.get("build").and_then(Value::as_table);
    let html = config
        .get("output")
        .and_then(Value::as_table)
        .and_then(|output| output.get("html"))
        .and_then(Value::as_table);

    let create_missing = build.and_then(|build| build.get("create-missing"));
    if !matches!(create_missing, Some(Value::Boolean(false))) {
        report.add(
            &path,
            None,
            "set [build] create-missing = false so a SUMMARY.md entry with no file fails the build.",
        );
    }

    let admonitions = html.and_then(|html| html.get("admonitions"));
    if matches!(admonitions, Some(Value::Boolean(false))) {
        report.add(
            &path,
            None,
            "[output.html] admonitions is disabled; the runbook admonitions need it.",
        );
    }

    let css = string_list(html, "additional-css");
    if !css.contains(&THEME_CSS) {
        report.add(
            &path,
            None,
            format!("[output.html] additional-css must include \"{THEME_CSS}\"."),
        );
    }

    let js = string_list(html, "additional-js");
    let contexts_at = js.iter().position(|entry| *entry == THEME_CONTEXTS_JS);
    let script_at = js.iter().position(|entry| *entry == THEME_JS);
    match (contexts_at, script_at) {
        (Some(contexts), Some(script)) if contexts > script => report.add(
            &path,
            None,
            format!(
                "[output.html] additional-js must list \"{THEME_CONTEXTS_JS}\" before \"{THEME_JS}\"."
            ),
        ),
        (Some(_), Some(_)) => {}
        _ => report.add(
            &path,
            None,
            format!("[output.html] additional-js must include \"{THEME_CONTEXTS_JS}\" and \"{THEME_JS}\"."),
        ),
    }
}

/// The string entries of an array setting, or nothing when it is absent or
/// not an array.
fn string_list<'a>(table: Option<&'a Table>, key: &str) -> Vec<&'a str> {
    table
        .and_then(|table| table.get(key))
        .and_then(Value::as_array)
        .map(|entries| entries.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}
