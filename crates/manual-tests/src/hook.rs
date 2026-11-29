//! The Stop hook: decide whether changed manual test pages need a review.
//!
//! A page needs a review when `git status` shows it changed and its content
//! differs from the last time this hook asked for a review. The hook records
//! what it asked about in `<git dir>/mdbook-manual-tests/reviewed`, outside
//! the working tree, so the next stop asks again only about pages that changed
//! since. That is also what ends the loop: once a review leads to no further
//! changes, the next stop is let through.
//!
//! The hook asks for a review; it cannot tell whether one ran. A second stop
//! with the same pages is let through either way.

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use tinyjson::JsonValue;

/// The directory, under a book's `src/`, that holds the manual testing section.
const SECTION_DIR: &str = "manual-testing";
const SUMMARY: &str = "SUMMARY.md";
const BOOK_TOML: &str = "book.toml";
const STATE_FILE: &str = "mdbook-manual-tests/reviewed";
const CHECKER: &str = "mdbook-manual-tests-checker";
/// The command that records a review in the history, from the project root.
const HISTORY_COMMAND: &str = ".claude/skills/mdbook-manual-tests/bin/manual-tests history add";
/// Stands in for the content hash of a file that has been deleted.
const DELETED: &str = "deleted";

/// Returns the block decision to print, or `None` to let the turn end.
pub fn run(input: &str, project_dir: Option<OsString>) -> Result<Option<String>, String> {
    let start = start_directory(input, project_dir)?;

    let Some(root) = repository_root(&start)? else {
        // Not a git repository: there is no way to tell what changed.
        return Ok(None);
    };

    let status = git(
        &root,
        &[
            // Never take the index lock, which could race the user's own git
            // commands.
            "--no-optional-locks",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--no-renames",
        ],
    )?;
    let mut current = BTreeMap::new();
    for path in changed_paths(&status) {
        // A nested repository shows as a directory; it has no page to hash.
        if path.ends_with('/') || root.join(&path).is_dir() {
            continue;
        }
        if section_book(&path, &root).is_some() {
            let hash = content_hash(&root.join(&path))?;
            current.insert(path, hash);
        }
    }

    let state_path = state_path(&root)?;
    let previous = read_state(&state_path)?;
    let pending: Vec<(&String, &String)> = current
        .iter()
        .filter(|(path, hash)| previous.get(*path) != Some(*hash))
        .collect();

    if pending.is_empty() {
        return Ok(None);
    }

    // Record before blocking. If the record cannot be written, the next stop
    // would ask again for the same pages, so fail without blocking instead.
    write_state(&state_path, &current)?;

    let files: Vec<(String, bool)> = pending
        .iter()
        .map(|(path, hash)| ((*path).clone(), hash.as_str() == DELETED))
        .collect();
    Ok(Some(block_decision(&reason(&files, &root))))
}

/// The directory to look for the repository from: `CLAUDE_PROJECT_DIR`, else
/// the `cwd` in the hook input, else the current directory.
fn start_directory(input: &str, project_dir: Option<OsString>) -> Result<PathBuf, String> {
    if let Some(dir) = project_dir.filter(|dir| !dir.is_empty()) {
        return Ok(PathBuf::from(dir));
    }

    let data: JsonValue = input.parse().map_err(|error| {
        format!(
            "the hook input is not JSON ({error}); is this command set up as a Claude Code hook?"
        )
    })?;
    let JsonValue::Object(object) = data else {
        return Err("the hook input is not a JSON object.".to_string());
    };

    match object.get("cwd") {
        Some(JsonValue::String(cwd)) if !cwd.is_empty() => Ok(PathBuf::from(cwd)),
        _ => Ok(PathBuf::from(".")),
    }
}

/// The root of the git repository holding `start`, or `None` when `start` is
/// not inside one.
pub fn repository_root(start: &Path) -> Result<Option<PathBuf>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(start)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|error| {
            format!("could not run git ({error}); install git and make sure it is on PATH.")
        })?;

    if !output.status.success() {
        return Ok(None);
    }

    let root = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok((!root.is_empty()).then(|| PathBuf::from(root)))
}

/// Runs git in `root` and returns its stdout.
fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|error| {
            format!("could not run git ({error}); install git and make sure it is on PATH.")
        })?;

    if !output.status.success() {
        return Err(format!(
            "git {} failed in {}: {}",
            args.join(" "),
            root.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    Ok(output.stdout)
}

/// The paths in `git status --porcelain=v1 -z --no-renames` output, relative
/// to the repository root and always written with `/`. Each entry is two
/// status letters, a space and the path, ended by a NUL. Paths that are not
/// UTF-8 are skipped: section pages are named in lowercase ASCII.
pub fn changed_paths(status: &[u8]) -> Vec<String> {
    status
        .split(|byte| *byte == 0)
        .filter(|entry| entry.len() > 3)
        .filter_map(|entry| std::str::from_utf8(&entry[3..]).ok())
        .map(str::to_string)
        .collect()
}

/// When `path` belongs to a manual testing section, the book directory it
/// belongs to, relative to the repository root (`.` for the root itself).
///
/// A path belongs to a section when `<book>/book.toml` exists and the path is
/// inside `<book>/src/manual-testing/`, or is `<book>/src/SUMMARY.md` and
/// that book has a `src/manual-testing/` directory. Requiring `book.toml`
/// keeps a `src/manual-testing/` directory in ordinary source code out.
pub fn section_book(path: &str, root: &Path) -> Option<String> {
    let parts: Vec<&str> = path.split('/').collect();

    for index in 0..parts.len() {
        if parts[index] != "src" {
            continue;
        }
        let book = if index == 0 {
            ".".to_string()
        } else {
            parts[..index].join("/")
        };
        let rest = &parts[index + 1..];
        if !root.join(&book).join(BOOK_TOML).is_file() {
            continue;
        }

        if rest.len() >= 2 && rest[0] == SECTION_DIR {
            return Some(book);
        }
        if rest == [SUMMARY] && root.join(&book).join("src").join(SECTION_DIR).is_dir() {
            return Some(book);
        }
    }

    None
}

/// A 64-bit FNV-1a hash of the file's content, as 16 hex digits, or
/// `deleted` when the file does not exist.
fn content_hash(path: &Path) -> Result<String, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(format!("{:016x}", fnv1a(&bytes))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(DELETED.to_string()),
        Err(error) => Err(format!("could not read {}: {error}", path.display())),
    }
}

pub fn fnv1a(bytes: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    bytes.iter().fold(OFFSET, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(PRIME)
    })
}

/// Where the record of the last review request lives: inside the git
/// directory, so it is never committed and each worktree has its own.
fn state_path(root: &Path) -> Result<PathBuf, String> {
    git_path(root, STATE_FILE)
}

/// The absolute path of `name` inside the git directory of the repository at
/// `root`.
pub fn git_path(root: &Path, name: &str) -> Result<PathBuf, String> {
    let output = git(root, &["rev-parse", "--git-path", name])?;
    let path = PathBuf::from(String::from_utf8_lossy(&output).trim());
    Ok(if path.is_absolute() {
        path
    } else {
        root.join(path)
    })
}

/// Reads the record: one `<hash> <path>` entry per page, each ended by a NUL,
/// because a path may hold any other character. A missing record is empty,
/// and an entry that does not parse is ignored, so at worst a page is
/// reviewed again.
pub fn read_state(path: &Path) -> Result<HashMap<String, String>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(error) => return Err(format!("could not read {}: {error}", path.display())),
    };

    Ok(parse_state(&text))
}

pub fn parse_state(text: &str) -> HashMap<String, String> {
    text.split('\0')
        .filter_map(|entry| entry.split_once(' '))
        .filter(|(hash, path)| !hash.is_empty() && !path.is_empty())
        .map(|(hash, path)| (path.to_string(), hash.to_string()))
        .collect()
}

fn write_state(path: &Path, current: &BTreeMap<String, String>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
    }

    let text: String = current
        .iter()
        .map(|(path, hash)| format!("{hash} {path}\0"))
        .collect();

    std::fs::write(path, text)
        .map_err(|error| format!("could not write {}: {error}", path.display()))
}

/// The instruction Claude receives in place of ending its turn. `files` are
/// repository-relative paths, each with whether it was deleted.
pub fn reason(files: &[(String, bool)], root: &Path) -> String {
    let mut books: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (path, deleted) in files {
        let book = section_book(path, root).unwrap_or_else(|| ".".to_string());
        let shown = if *deleted {
            format!("{path} (deleted)")
        } else {
            path.clone()
        };
        books.entry(book).or_default().push(shown);
    }

    let mut text =
        String::from("Manual test pages have changed since a review of them was last asked for.\n");
    for (book, paths) in &books {
        let shown = if book == "." {
            ". (the repository root)"
        } else {
            book
        };
        text.push_str(&format!("\nBook {shown}:\n"));
        for path in paths {
            text.push_str(&format!("  {path}\n"));
        }
    }

    text.push_str(&format!(
        "\nBefore finishing, run the {CHECKER} agent, giving it each book directory \
         above, its changed files, and every fact on those pages that came from the \
         user rather than the code, such as output they reported. Weigh each problem \
         it reports against the conventions and the code: fix the real ones, and do not \
         act on any that are not. Where a fix needs a decision only the user can make, \
         ask the user rather than guessing. Then record the review by piping the \
         checker's problems, and each one you dismissed with why, into \
         `{HISTORY_COMMAND}`, so later reviews do not raise them again. Tell the user \
         what the checker found, what you changed, and which problems you dismissed \
         and why.\n\nIf you are stopping to ask the user something these pages depend \
         on, do not review half-written pages: say so to the user, ask your question, \
         and run the checker once the pages are finished.\n\nThis hook asks again only \
         about pages that change after this point."
    ));

    text
}

fn block_decision(reason: &str) -> String {
    let mut object = HashMap::new();
    object.insert(
        "decision".to_string(),
        JsonValue::String("block".to_string()),
    );
    object.insert("reason".to_string(), JsonValue::String(reason.to_string()));

    JsonValue::Object(object)
        .stringify()
        .expect("a map of strings always serialises")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A temporary directory holding a `book.toml` in each named book
    /// directory, and a `src/manual-testing/` directory in each named
    /// section book. Removed when dropped.
    struct Tree(PathBuf);

    impl Tree {
        fn new(name: &str, books: &[&str], sections: &[&str]) -> Self {
            let root = std::env::temp_dir()
                .join(format!("manual-tests-unit-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            for book in books {
                std::fs::create_dir_all(root.join(book)).unwrap();
                std::fs::write(root.join(book).join(BOOK_TOML), "").unwrap();
            }
            for book in sections {
                std::fs::create_dir_all(root.join(book).join("src").join(SECTION_DIR)).unwrap();
            }
            Self(root)
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn changed_paths_reads_porcelain_entries() {
        let status = b" M docs/src/manual-testing/a/b.md\0?? docs/src/SUMMARY.md\0 D x.md\0";
        assert_eq!(
            changed_paths(status),
            vec![
                "docs/src/manual-testing/a/b.md",
                "docs/src/SUMMARY.md",
                "x.md"
            ]
        );
    }

    #[test]
    fn changed_paths_ignores_empty_output() {
        assert!(changed_paths(b"").is_empty());
    }

    #[test]
    fn section_book_finds_pages_in_the_section() {
        let tree = Tree::new("finds", &["docs/mdbook", "."], &[]);
        assert_eq!(
            section_book("docs/mdbook/src/manual-testing/key/generate.md", &tree.0).as_deref(),
            Some("docs/mdbook")
        );
        assert_eq!(
            section_book("src/manual-testing/README.md", &tree.0).as_deref(),
            Some(".")
        );
    }

    #[test]
    fn section_book_ignores_other_pages() {
        let tree = Tree::new("ignores", &["docs"], &[]);
        assert_eq!(section_book("docs/src/other/page.md", &tree.0), None);
        assert_eq!(section_book("docs/src/manual-testing", &tree.0), None);
        assert_eq!(section_book("crates/src/manual-testing.rs", &tree.0), None);
        // SUMMARY.md counts only when the book has a section directory.
        assert_eq!(section_book("docs/src/SUMMARY.md", &tree.0), None);
    }

    #[test]
    fn section_book_needs_a_book_toml() {
        let tree = Tree::new("toml", &[], &["app"]);
        assert_eq!(
            section_book("app/src/manual-testing/helpers.ts", &tree.0),
            None
        );
        assert_eq!(section_book("app/src/SUMMARY.md", &tree.0), None);
    }

    #[test]
    fn section_book_counts_summary_beside_a_section() {
        let tree = Tree::new("summary", &["docs"], &["docs"]);
        assert_eq!(
            section_book("docs/src/SUMMARY.md", &tree.0).as_deref(),
            Some("docs")
        );
    }

    #[test]
    fn fnv1a_matches_reference_values() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn state_round_trips_any_path() {
        let tree = Tree::new("state", &[], &[]);
        let path = tree.0.join("state");
        let mut current = BTreeMap::new();
        current.insert(
            "docs/src/manual-testing/a b.md".to_string(),
            "0123456789abcdef".to_string(),
        );
        current.insert(
            "docs/src/manual-testing/new\nline.md".to_string(),
            DELETED.to_string(),
        );

        write_state(&path, &current).unwrap();
        let read = read_state(&path).unwrap();

        assert_eq!(read.len(), 2);
        for (page, hash) in &current {
            assert_eq!(read.get(page), Some(hash));
        }
    }

    #[test]
    fn parse_state_ignores_broken_entries() {
        let state = parse_state("0123456789abcdef a.md\0broken\0\0");
        assert_eq!(state.len(), 1);
        assert_eq!(
            state.get("a.md").map(String::as_str),
            Some("0123456789abcdef")
        );
    }

    #[test]
    fn reason_groups_files_by_book() {
        let tree = Tree::new("reason", &["a", "b"], &[]);
        let files = vec![
            ("b/src/manual-testing/x/y.md".to_string(), false),
            ("a/src/manual-testing/x/README.md".to_string(), true),
        ];
        let text = reason(&files, &tree.0);
        let a = text
            .find("Book a:\n  a/src/manual-testing/x/README.md (deleted)\n")
            .unwrap();
        let b = text
            .find("Book b:\n  b/src/manual-testing/x/y.md\n")
            .unwrap();
        assert!(a < b);
        assert!(text.contains(CHECKER));
    }
}
