//! Lexical path handling. Paths are normalised without touching the
//! filesystem, so links to files that do not exist can still be compared.

use std::path::{Component, Path, PathBuf};

/// Makes `path` absolute against the current directory and removes `.` and
/// `..` components.
pub fn absolute(path: &Path) -> PathBuf {
    match std::path::absolute(path) {
        Ok(absolute) => normalize(&absolute),
        Err(_) => normalize(path),
    }
}

/// Removes `.` and `..` components. A `..` at the root stays at the root.
pub fn normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();

    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }

    normalized
}

/// Joins a relative path's components with `/`, whatever the platform.
pub fn to_slash(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Shows `path` relative to `book` when it is inside it, otherwise as given.
pub fn display(book: &Path, path: &Path) -> String {
    let normalized = normalize(path);

    match normalized.strip_prefix(book) {
        Ok(relative) if relative.as_os_str().is_empty() => ".".to_string(),
        Ok(relative) => to_slash(relative),
        Err(_) => path.display().to_string(),
    }
}

/// True when `path` is strictly inside `directory`.
pub fn is_inside(path: &Path, directory: &Path) -> bool {
    path != directory && path.starts_with(directory)
}
