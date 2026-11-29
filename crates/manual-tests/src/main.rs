//! `manual-tests`: tooling for the mdbook-manual-tests skill.
//!
//! ```text
//! manual-tests stop-hook       the Claude Code Stop hook; reads the hook input on stdin
//! manual-tests history add     appends a review entry, read from stdin, to the history
//! manual-tests history show    prints the review history
//! manual-tests history clear   deletes the review history
//! ```
//!
//! The Stop hook blocks the end of a turn when pages in a `src/manual-testing/`
//! directory, or the `src/SUMMARY.md` beside one, have changed since the hook
//! last asked for them to be reviewed, and tells Claude to run the
//! mdbook-manual-tests-checker agent on them.
//!
//! The review history records what earlier reviews found and which problems
//! Claude dismissed, so the checker does not raise them again.

mod history;
mod hook;

use std::io::Read;
use std::process::ExitCode;
use std::time::SystemTime;

const USAGE: &str = "\
usage: manual-tests stop-hook
       manual-tests history (add | show | clear)

  stop-hook       the Claude Code Stop hook of the mdbook-manual-tests skill.
                  Reads the hook input as JSON on stdin, and blocks the stop
                  when manual test pages have changed since their last review.
  history add     appends a review entry, read from stdin, to the review
                  history, under the current UTC time.
  history show    prints the review history.
  history clear   deletes the review history.

The review history is <git dir>/mdbook-manual-tests/reviews.md in the
repository holding CLAUDE_PROJECT_DIR, or the current directory when that is
not set. It is never committed.";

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
        ["history", "add"] => history_add(),
        ["history", "show"] => history_show(),
        ["history", "clear"] => history_clear(),
        ["history"] => usage_error("history needs add, show or clear"),
        ["history", other, ..] => usage_error(&format!("unexpected argument '{other}'")),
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

fn history_path() -> Result<std::path::PathBuf, String> {
    history::path(&history::start_directory(std::env::var_os(
        "CLAUDE_PROJECT_DIR",
    )))
}

fn history_add() -> ExitCode {
    let mut entry = String::new();
    if let Err(error) = std::io::stdin().read_to_string(&mut entry) {
        eprintln!("manual-tests history add: could not read stdin: {error}");
        return ExitCode::from(1);
    }

    match history_path().and_then(|path| {
        history::add(&path, &entry, SystemTime::now())?;
        Ok(path)
    }) {
        Ok(path) => {
            println!("Added the review to {}.", path.display());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("manual-tests history add: {message}");
            ExitCode::from(1)
        }
    }
}

fn history_show() -> ExitCode {
    match history_path().and_then(|path| history::read(&path)) {
        Ok(Some(text)) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Ok(None) => {
            println!("There is no review history yet.");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("manual-tests history show: {message}");
            ExitCode::from(1)
        }
    }
}

fn history_clear() -> ExitCode {
    match history_path().and_then(|path| Ok((history::clear(&path)?, path))) {
        Ok((true, path)) => {
            println!("Cleared the review history at {}.", path.display());
            ExitCode::SUCCESS
        }
        Ok((false, _)) => {
            println!("There was no review history to clear.");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("manual-tests history clear: {message}");
            ExitCode::from(1)
        }
    }
}
