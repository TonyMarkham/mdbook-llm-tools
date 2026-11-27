//! Problem collection.

use std::path::{Path, PathBuf};

use crate::paths;

/// Collects problems as `path:line: message` lines, with paths shown
/// relative to the book root.
pub struct Report {
    book: PathBuf,
    problems: Vec<String>,
}

impl Report {
    /// Creates an empty report for the book at `book`.
    pub fn new(book: &Path) -> Self {
        Self {
            book: book.to_path_buf(),
            problems: Vec::new(),
        }
    }

    /// Records one problem at `path`, optionally at a 1-based line number.
    pub fn add(&mut self, path: &Path, line: Option<usize>, message: impl AsRef<str>) {
        let shown = paths::display(&self.book, path);
        let location = match line {
            Some(number) => format!("{shown}:{number}"),
            None => shown,
        };
        self.problems
            .push(format!("{location}: {}", message.as_ref()));
    }

    /// The number of problems recorded so far.
    pub fn len(&self) -> usize {
        self.problems.len()
    }

    /// True when no problem has been recorded.
    pub fn is_empty(&self) -> bool {
        self.problems.is_empty()
    }

    /// Every recorded problem, in the order recorded.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
