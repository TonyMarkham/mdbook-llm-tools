//! `manual-tests`: tooling for the mdbook-manual-tests skill.
//!
//! ```text
//! manual-tests stop-hook   the Claude Code Stop hook; reads the hook input on stdin
//! ```
//!
//! The Stop hook blocks the end of a turn when pages in a `src/manual-testing/`
//! directory, or the `src/SUMMARY.md` beside one, have changed since the hook
//! last asked for them to be reviewed, and tells Claude to run the
//! mdbook-manual-tests-checker agent on them.

mod hook;

use std::io::Read;
use std::process::ExitCode;

const USAGE: &str = "\
usage: manual-tests stop-hook

  stop-hook   the Claude Code Stop hook of the mdbook-manual-tests skill. Reads
              the hook input as JSON on stdin, and blocks the stop when manual
              test pages have changed since their last review.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["-h" | "--help"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        ["stop-hook"] => stop_hook(),
        [] => usage_error("a command is required"),
        [other, ..] => usage_error(&format!("unexpected argument '{other}'")),
    }
}

/// Exits 1, not the usual 2: to a Stop hook, exit 2 means "block", so a
/// mistyped hook command would otherwise keep every turn from ending.
fn usage_error(message: &str) -> ExitCode {
    eprintln!("manual-tests: {message}\n\n{USAGE}");
    ExitCode::from(1)
}

/// Runs the hook. Exit 0 lets the turn end, unless stdout holds a block
/// decision. Any other failure exits 1, which Claude Code shows the user as a
/// hook error without blocking: a broken hook must never trap a session.
fn stop_hook() -> ExitCode {
    let mut input = String::new();
    if let Err(error) = std::io::stdin().read_to_string(&mut input) {
        eprintln!("manual-tests stop-hook: could not read the hook input: {error}");
        return ExitCode::from(1);
    }

    match hook::run(&input, std::env::var_os("CLAUDE_PROJECT_DIR")) {
        Ok(Some(decision)) => {
            println!("{decision}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("manual-tests stop-hook: {message}");
            ExitCode::from(1)
        }
    }
}
