//! Runs the built `manual-tests history` commands against throwaway git
//! repositories.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A temporary directory, a git repository unless asked otherwise, removed
/// when dropped.
struct Dir(PathBuf);

impl Dir {
    fn new(git: bool) -> Self {
        let root = std::env::temp_dir().join(format!(
            "manual-tests-history-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        if git {
            let status = Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["init", "--quiet"])
                .status()
                .unwrap();
            assert!(status.success());
        }
        Self(root)
    }

    /// Runs `manual-tests history <command>` from `cwd`, with
    /// CLAUDE_PROJECT_DIR set to `project_dir` when given.
    fn run(&self, command: &str, cwd: &Path, project_dir: Option<&Path>, stdin: &str) -> Output {
        let mut process = Command::new(env!("CARGO_BIN_EXE_manual-tests"));
        process
            .args(["history", command])
            .current_dir(cwd)
            .env_remove("CLAUDE_PROJECT_DIR")
            .env("GIT_CEILING_DIRECTORIES", self.0.parent().unwrap())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(dir) = project_dir {
            process.env("CLAUDE_PROJECT_DIR", dir);
        }
        let mut child = process.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn history_file(&self) -> PathBuf {
        self.0.join(".git/mdbook-manual-tests/reviews.md")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn adds_shows_and_clears_in_the_git_directory() {
    let dir = Dir::new(true);

    let shown = dir.run("show", &dir.0, None, "");
    assert!(shown.status.success());
    assert_eq!(stdout(&shown), "There is no review history yet.\n");

    let added = dir.run(
        "add",
        &dir.0,
        None,
        "docs/src/manual-testing/a.md: problem\n",
    );
    assert!(added.status.success(), "{added:?}");
    let text = std::fs::read_to_string(dir.history_file()).unwrap();
    assert!(text.starts_with("# Manual test review history\n\n## "));
    assert!(text.ends_with(" UTC\n\ndocs/src/manual-testing/a.md: problem\n"));

    let shown = dir.run("show", &dir.0, None, "");
    assert_eq!(stdout(&shown), text);

    let cleared = dir.run("clear", &dir.0, None, "");
    assert!(cleared.status.success());
    assert!(stdout(&cleared).starts_with("Cleared the review history at "));
    assert!(!dir.history_file().exists());

    let cleared = dir.run("clear", &dir.0, None, "");
    assert!(cleared.status.success());
    assert_eq!(stdout(&cleared), "There was no review history to clear.\n");
}

#[test]
fn finds_the_repository_from_a_subdirectory_or_the_project_dir() {
    let dir = Dir::new(true);

    let added = dir.run("add", &dir.0.join("sub"), None, "from a subdirectory");
    assert!(added.status.success(), "{added:?}");

    let elsewhere = std::env::temp_dir();
    let added = dir.run("add", &elsewhere, Some(&dir.0), "from the project dir");
    assert!(added.status.success(), "{added:?}");

    let text = std::fs::read_to_string(dir.history_file()).unwrap();
    assert!(text.contains("from a subdirectory\n"));
    assert!(text.contains("from the project dir\n"));
}

#[test]
fn refuses_an_empty_entry() {
    let dir = Dir::new(true);

    let added = dir.run("add", &dir.0, None, " \n");
    assert_eq!(added.status.code(), Some(1));
    assert!(!dir.history_file().exists());
}

#[test]
fn fails_outside_a_git_repository() {
    let dir = Dir::new(false);

    let added = dir.run("add", &dir.0, None, "entry");
    assert_eq!(added.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&added.stderr).contains("not inside a git repository"));
}
