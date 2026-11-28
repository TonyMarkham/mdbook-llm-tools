//! Runs the built `manual-tests stop-hook` against throwaway git repositories.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A git repository in the temporary directory, removed when dropped.
struct Repo {
    root: PathBuf,
}

impl Repo {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "manual-tests-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let repo = Self { root };
        repo.git(&["init", "--quiet"]);
        repo.git(&["config", "user.email", "test@example.invalid"]);
        repo.git(&["config", "user.name", "Test"]);
        repo.git(&["config", "commit.gpgsign", "false"]);
        repo
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed");
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn commit_all(&self) {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "-m", "commit"]);
    }

    /// Runs the hook as Claude Code would, from `cwd`, with no
    /// CLAUDE_PROJECT_DIR set.
    fn hook(&self, cwd: &Path) -> Output {
        self.run_hook(cwd, None)
    }

    /// Runs the hook with CLAUDE_PROJECT_DIR set, as Claude Code does.
    fn hook_with_project_dir(&self, project_dir: &Path) -> Output {
        self.run_hook(Path::new("/"), Some(project_dir))
    }

    fn run_hook(&self, cwd: &Path, project_dir: Option<&Path>) -> Output {
        let input = format!(
            r#"{{"session_id":"s","hook_event_name":"Stop","stop_hook_active":false,"cwd":{}}}"#,
            json_string(&cwd.to_string_lossy())
        );
        let mut command = Command::new(env!("CARGO_BIN_EXE_manual-tests"));
        command.arg("stop-hook").env_remove("CLAUDE_PROJECT_DIR");
        if let Some(dir) = project_dir {
            command.env("CLAUDE_PROJECT_DIR", dir);
        }
        // Stop git looking above the test repository, in case the temporary
        // directory is itself inside one.
        if let Some(parent) = self.root.parent() {
            command.env("GIT_CEILING_DIRECTORIES", parent);
        }
        let mut child = command
            .current_dir(std::env::temp_dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn json_string(text: &str) -> String {
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

fn stdout(output: &Output) -> String {
    assert!(
        output.status.success(),
        "hook exited {:?}: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn assert_allows(output: &Output) {
    assert_eq!(stdout(output), "", "expected the hook to let the turn end");
}

fn assert_blocks(output: &Output, paths: &[&str]) -> String {
    let text = stdout(output);
    assert!(
        text.contains(r#""decision":"block""#),
        "expected a block decision, got: {text}"
    );
    for path in paths {
        assert!(text.contains(path), "expected {path} in: {text}");
    }
    text
}

#[test]
fn clean_repository_is_let_through() {
    let repo = Repo::new();
    repo.write("docs/book.toml", "");
    repo.write("docs/src/manual-testing/README.md", "# Manual Testing\n");
    repo.commit_all();

    assert_allows(&repo.hook(&repo.root));
}

#[test]
fn changes_outside_a_section_are_let_through() {
    let repo = Repo::new();
    repo.write("docs/book.toml", "");
    repo.write("docs/src/SUMMARY.md", "# Summary\n");
    repo.write("docs/src/other.md", "# Other\n");
    repo.write("src/manual-testing.rs", "fn main() {}\n");

    assert_allows(&repo.hook(&repo.root));
}

#[test]
fn changed_pages_are_reviewed_once_until_they_change_again() {
    let repo = Repo::new();
    repo.write("docs/book.toml", "");
    repo.write("docs/src/SUMMARY.md", "# Summary\n");
    repo.write("docs/src/manual-testing/README.md", "# Manual Testing\n");
    repo.commit_all();

    repo.write("docs/src/manual-testing/keys/README.md", "# Keys\n");
    repo.write("docs/src/manual-testing/keys/generate.md", "# Generate\n");
    let text = assert_blocks(
        &repo.hook(&repo.root),
        &[
            "Book docs:",
            "docs/src/manual-testing/keys/README.md",
            "docs/src/manual-testing/keys/generate.md",
            "mdbook-manual-tests-checker",
        ],
    );
    assert!(
        !text.contains("SUMMARY.md"),
        "SUMMARY.md did not change: {text}"
    );

    // The review changed nothing, so the turn may end.
    assert_allows(&repo.hook(&repo.root));

    // A fix to one page asks about that page only.
    repo.write(
        "docs/src/manual-testing/keys/generate.md",
        "# Generate A Key\n",
    );
    let text = assert_blocks(
        &repo.hook(&repo.root),
        &["docs/src/manual-testing/keys/generate.md"],
    );
    assert!(
        !text.contains("keys/README.md"),
        "README.md did not change again: {text}"
    );
    assert_allows(&repo.hook(&repo.root));

    // SUMMARY.md counts once the book has a section.
    repo.write(
        "docs/src/SUMMARY.md",
        "# Summary\n\n- [Manual Testing](manual-testing/README.md)\n",
    );
    assert_blocks(&repo.hook(&repo.root), &["docs/src/SUMMARY.md"]);
}

#[test]
fn deleted_pages_are_reviewed() {
    let repo = Repo::new();
    repo.write("book.toml", "");
    repo.write("src/manual-testing/README.md", "# Manual Testing\n");
    repo.write("src/manual-testing/keys/generate.md", "# Generate\n");
    repo.commit_all();

    std::fs::remove_file(repo.root.join("src/manual-testing/keys/generate.md")).unwrap();
    assert_blocks(
        &repo.hook(&repo.root),
        &[
            "Book . (the repository root):",
            "src/manual-testing/keys/generate.md (deleted)",
        ],
    );
    assert_allows(&repo.hook(&repo.root));
}

#[test]
fn hook_finds_the_repository_from_a_subdirectory() {
    let repo = Repo::new();
    repo.write("docs/book.toml", "");
    repo.write("docs/src/manual-testing/README.md", "# Manual Testing\n");

    assert_blocks(
        &repo.hook(&repo.root.join("docs/src")),
        &["docs/src/manual-testing/README.md"],
    );
}

#[test]
fn outside_a_repository_the_turn_is_let_through() {
    let dir = std::env::temp_dir().join(format!("manual-tests-norepo-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src/manual-testing")).unwrap();
    std::fs::write(dir.join("book.toml"), "").unwrap();
    std::fs::write(
        dir.join("src/manual-testing/README.md"),
        "# Manual Testing\n",
    )
    .unwrap();

    let repo = Repo { root: dir.clone() };
    assert_allows(&repo.hook(&dir));
}

#[test]
fn input_that_is_not_json_is_an_error_not_a_block() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_manual-tests"))
        .arg("stop-hook")
        .env_remove("CLAUDE_PROJECT_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"not json").unwrap();
    let output = child.wait_with_output().unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn usage_errors_never_exit_2() {
    let output = Command::new(env!("CARGO_BIN_EXE_manual-tests"))
        .arg("bogus")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn claude_project_dir_is_used_when_set() {
    let repo = Repo::new();
    repo.write("docs/book.toml", "");
    repo.write("docs/src/manual-testing/README.md", "# Manual Testing\n");

    assert_blocks(
        &repo.hook_with_project_dir(&repo.root),
        &["docs/src/manual-testing/README.md"],
    );
    assert_allows(&repo.hook_with_project_dir(&repo.root));
}

#[test]
fn a_section_directory_outside_a_book_is_ignored() {
    let repo = Repo::new();
    repo.write("app/src/manual-testing/helpers.ts", "export {};\n");

    assert_allows(&repo.hook(&repo.root));
}

#[test]
fn renamed_pages_and_paths_with_spaces_are_reviewed() {
    let repo = Repo::new();
    repo.write("my docs/book.toml", "");
    repo.write("my docs/src/manual-testing/keys/old name.md", "# Old\n");
    repo.commit_all();

    repo.git(&[
        "mv",
        "my docs/src/manual-testing/keys/old name.md",
        "my docs/src/manual-testing/keys/new name.md",
    ]);
    assert_blocks(
        &repo.hook(&repo.root),
        &[
            "Book my docs:",
            "my docs/src/manual-testing/keys/old name.md (deleted)",
            "my docs/src/manual-testing/keys/new name.md",
        ],
    );
    assert_allows(&repo.hook(&repo.root));
}

#[test]
fn a_nested_repository_in_the_section_is_skipped() {
    let repo = Repo::new();
    repo.write("docs/book.toml", "");
    repo.write("docs/src/manual-testing/README.md", "# Manual Testing\n");
    repo.commit_all();

    let nested = repo.root.join("docs/src/manual-testing/keys/nested");
    std::fs::create_dir_all(&nested).unwrap();
    let status = Command::new("git")
        .arg("-C")
        .arg(&nested)
        .args(["init", "--quiet"])
        .status()
        .unwrap();
    assert!(status.success());

    assert_allows(&repo.hook(&repo.root));
}
