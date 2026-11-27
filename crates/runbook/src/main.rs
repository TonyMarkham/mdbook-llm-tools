//! `runbook`: tooling for an mdBook that uses the runbook theme.
//!
//! ```text
//! runbook generate [--book <dir>]   runbook-contexts.json -> runbook-contexts.js
//! runbook check    [--book <dir>]   enforce the runbook conventions
//! ```
//!
//! `--book` is the directory holding `book.toml`, and defaults to the
//! current directory.

mod check;
mod config;
mod contexts;
mod markdown;
mod paths;
mod report;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::config::THEME_DIR;
use crate::contexts::CONTEXTS_JS;
use crate::report::Report;

const USAGE: &str = "\
usage: runbook <generate|check> [--book <dir>]

  generate   write runbook/runbook-contexts.js from runbook/runbook-contexts.json
  check      enforce the runbook conventions; exits 1 on any problem

  --book <dir>   the book root holding book.toml (default: the current directory)";

fn main() -> ExitCode {
    let mut command = None;
    let mut book = PathBuf::from(".");
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--book" => match args.next() {
                Some(value) => book = PathBuf::from(value),
                None => return usage_error("--book needs a directory"),
            },
            _ if arg.starts_with("--book=") => book = PathBuf::from(&arg["--book=".len()..]),
            "generate" | "check" if command.is_none() => command = Some(arg),
            _ => return usage_error(&format!("unexpected argument '{arg}'")),
        }
    }

    let book = paths::absolute(&book);
    let code = match command.as_deref() {
        Some("generate") => generate(&book),
        Some("check") => check::run(&book),
        _ => return usage_error("a command is required"),
    };

    ExitCode::from(u8::try_from(code).unwrap_or(1))
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("runbook: {message}\n\n{USAGE}");
    ExitCode::from(2)
}

/// Validates the contexts and writes the script the page loads.
fn generate(book: &Path) -> i32 {
    let mut report = Report::new(book);
    let theme_dir = book.join(THEME_DIR);

    let Some(list) = contexts::load(&theme_dir, &mut report) else {
        eprintln!("{}", report.problems().join("\n"));
        eprintln!("generate: nothing written.");
        return 1;
    };

    let target = theme_dir.join(CONTEXTS_JS);
    if let Err(error) = std::fs::write(&target, contexts::render_js(&list)) {
        eprintln!("generate: could not write {}: {error}", target.display());
        return 1;
    }

    println!(
        "generate: wrote {} ({} contexts).",
        target.display(),
        list.len()
    );
    0
}
