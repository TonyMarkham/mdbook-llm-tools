//! The review history: what earlier reviews of manual test pages found, and
//! which of those problems Claude dismissed and why.
//!
//! The mdbook-manual-tests-checker agent reads it before a review, so it does
//! not raise a dismissed problem again or re-review text an earlier review
//! passed. It lives in `<git dir>/mdbook-manual-tests/reviews.md`, beside the
//! Stop hook's record, so it is never committed and each worktree has its own.

use std::ffi::OsString;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::hook;

const HISTORY_FILE: &str = "mdbook-manual-tests/reviews.md";
const TITLE: &str = "# Manual test review history\n";

/// Where the history lives for the repository holding `start`.
pub fn path(start: &Path) -> Result<PathBuf, String> {
    let Some(root) = hook::repository_root(start)? else {
        return Err(format!(
            "{} is not inside a git repository; the review history lives in the \
             repository's git directory.",
            start.display()
        ));
    };
    hook::git_path(&root, HISTORY_FILE)
}

/// The directory to look for the repository from: `CLAUDE_PROJECT_DIR`, else
/// the current directory.
pub fn start_directory(project_dir: Option<OsString>) -> PathBuf {
    project_dir
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
}

/// Appends `entry` to the history under a heading holding the current UTC
/// time, creating the file if needed.
pub fn add(path: &Path, entry: &str, now: SystemTime) -> Result<(), String> {
    let entry = entry.trim();
    if entry.is_empty() {
        return Err("nothing to add: give the review entry on stdin.".to_string());
    }

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
    }

    let is_new = !path.exists();
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| format!("could not open {}: {error}", path.display()))?;

    let mut text = String::new();
    if is_new {
        text.push_str(TITLE);
    }
    text.push_str(&format!("\n## {}\n\n{entry}\n", utc_timestamp(now)));

    file.write_all(text.as_bytes())
        .map_err(|error| format!("could not write {}: {error}", path.display()))
}

/// The history, or `None` when there is none yet.
pub fn read(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("could not read {}: {error}", path.display())),
    }
}

/// Deletes the history. Returns whether there was one.
pub fn clear(path: &Path) -> Result<bool, String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("could not delete {}: {error}", path.display())),
    }
}

/// `YYYY-MM-DD HH:MM UTC`.
pub fn utc_timestamp(now: SystemTime) -> String {
    let seconds = now
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0);
    let of_day = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);

    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        of_day / 3_600,
        of_day % 3_600 / 60
    )
}

/// The Gregorian date `days` after 1970-01-01 (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);

    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    #[test]
    fn formats_utc_timestamps() {
        assert_eq!(utc_timestamp(at(0)), "1970-01-01 00:00 UTC");
        // 2000-02-29 12:34:56, a leap day.
        assert_eq!(utc_timestamp(at(951_827_696)), "2000-02-29 12:34 UTC");
        // 2026-11-29 23:59:59.
        assert_eq!(utc_timestamp(at(1_795_996_799)), "2026-11-29 23:59 UTC");
    }

    #[test]
    fn adds_reads_and_clears() {
        let dir = std::env::temp_dir().join(format!("manual-tests-history-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("nested").join("reviews.md");

        assert_eq!(read(&path).unwrap(), None);
        assert!(add(&path, "  \n", at(0)).is_err());

        add(&path, "first review\n", at(0)).unwrap();
        add(&path, "second review", at(60)).unwrap();
        assert_eq!(
            read(&path).unwrap().unwrap(),
            "# Manual test review history\n\
             \n## 1970-01-01 00:00 UTC\n\nfirst review\n\
             \n## 1970-01-01 00:01 UTC\n\nsecond review\n"
        );

        assert!(clear(&path).unwrap());
        assert!(!clear(&path).unwrap());
        assert_eq!(read(&path).unwrap(), None);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
