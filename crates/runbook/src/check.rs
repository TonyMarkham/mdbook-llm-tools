//! `runbook check`: enforce the runbook conventions across a book.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::config::{self, THEME_CSS, THEME_DIR, THEME_JS};
use crate::contexts::{self, CONTEXTS_JS, CONTEXTS_JSON};
use crate::markdown::{self, Fence, ScannedPage};
use crate::paths;
use crate::report::Report;

const CONTEXT_PREFIX: &str = "command-";
const ROLE_PREFIX: &str = "runbook-";
const ROLE_COMMAND: &str = "runbook-command";
/// Sorted, because messages list them in this order.
const ROLES: [&str; 1] = ["runbook-command"];
/// Roles the theme used to draw, each with the skill and class that replaced
/// it and an example fence.
const RETIRED_ROLES: [(&str, &str, &str, &str); 2] = [
    (
        "runbook-code",
        "mdbook-source",
        "source",
        "```ini source path=/etc/example.conf",
    ),
    (
        "runbook-expected",
        "mdbook-expected",
        "expected-result",
        "```text expected-result",
    ),
];
/// Sorted, because messages list them in this order.
const ADMONITIONS: [&str; 12] = [
    "CAUTION",
    "ELEVATED",
    "EXPECTED",
    "IMPORTANT",
    "NEXT",
    "NOTE",
    "PURPOSE",
    "SETUP",
    "TEARDOWN",
    "TIP",
    "WARNING",
    "WHY",
];
const SUMMARY: &str = "SUMMARY.md";

/// Runs every check and prints the result. Returns the process exit code.
pub fn run(book: &Path) -> i32 {
    let mut report = Report::new(book);
    let theme_dir = book.join(THEME_DIR);

    let config = config::load(book, &mut report);
    if let Some(table) = &config {
        config::check(book, table, &mut report);
    }

    for asset in [THEME_CSS, THEME_JS] {
        let path = book.join(asset);
        if !path.is_file() {
            report.add(
                &path,
                None,
                "missing; copy it from the mdbook-runbooks skill.",
            );
        }
    }

    let loaded = contexts::load(&theme_dir, &mut report);
    let context_ids: Option<HashSet<String>> = loaded
        .as_ref()
        .map(|list| list.iter().map(|context| context.id.clone()).collect());

    if let Some(list) = &loaded {
        let generated = theme_dir.join(CONTEXTS_JS);
        let expected = contexts::render_js(list);
        match std::fs::read_to_string(&generated) {
            Ok(current) if current == expected => {}
            Ok(_) => report.add(
                &generated,
                None,
                "out of date with runbook-contexts.json; run: runbook generate",
            ),
            Err(_) => report.add(&generated, None, "missing; run: runbook generate"),
        }
    }

    let src = paths::normalize(&book.join(config::source_dir(config.as_ref())));
    let summary = src.join(SUMMARY);
    let pages = if src.is_dir() {
        markdown_files(&src)
    } else {
        Vec::new()
    };

    if !src.is_dir() {
        report.add(&src, None, "book source directory does not exist.");
    } else if !summary.is_file() {
        report.add(&summary, None, "missing.");
    } else {
        let chapters = summary_chapters(&summary, &src);
        for page in &pages {
            if *page != summary && !chapters.contains(page) {
                report.add(
                    page,
                    None,
                    "not listed in SUMMARY.md, so mdBook never builds it.",
                );
            }
        }
    }

    for page in &pages {
        let text = match std::fs::read_to_string(page) {
            Ok(text) => text,
            Err(error) => {
                report.add(page, None, format!("could not be read: {error}."));
                continue;
            }
        };

        let scanned = markdown::scan(&text);
        if let Some(line) = scanned.unclosed_fence {
            report.add(page, Some(line), "code fence is never closed.");
        }
        for fence in &scanned.fences {
            check_fence(page, fence, context_ids.as_ref(), &mut report);
        }
        check_prose(page, &src, &scanned, &mut report);
    }

    if report.is_empty() {
        println!("check: {} page(s) in {} pass.", pages.len(), book.display());
        return 0;
    }

    eprintln!("{}", report.problems().join("\n"));
    eprintln!("check: {} problem(s) in {}.", report.len(), book.display());
    1
}

/// Checks one fence's info string: language first, at most one known role,
/// and exactly one known execution context on a command block.
fn check_fence(
    page: &Path,
    fence: &Fence,
    context_ids: Option<&HashSet<String>>,
    report: &mut Report,
) {
    let tokens: Vec<&str> = fence
        .info
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|token| !token.is_empty())
        .collect();

    let Some(language) = tokens.first() else {
        return;
    };

    let mut classes = &tokens[1..];
    if language.starts_with(ROLE_PREFIX) || language.starts_with(CONTEXT_PREFIX) {
        report.add(
            page,
            Some(fence.line),
            format!(
                "fence starts with '{language}'; put a language first (for example ```bash {language})."
            ),
        );
        classes = &tokens[..];
    }

    let roles: Vec<&str> = classes
        .iter()
        .copied()
        .filter(|t| t.starts_with(ROLE_PREFIX))
        .collect();
    let contexts: Vec<&str> = classes
        .iter()
        .copied()
        .filter(|t| t.starts_with(CONTEXT_PREFIX))
        .collect();

    for role in &roles {
        if let Some((_, skill, class, example)) =
            RETIRED_ROLES.iter().find(|(retired, ..)| retired == role)
        {
            report.add(
                page,
                Some(fence.line),
                format!(
                    "'{role}' is no longer a runbook role; use the {skill} skill's '{class}' class instead (for example {example})."
                ),
            );
        } else if !ROLES.contains(role) {
            report.add(
                page,
                Some(fence.line),
                format!("unknown class '{role}'; use one of {}.", ROLES.join(", ")),
            );
        }
    }

    let known_roles: Vec<&str> = roles
        .iter()
        .copied()
        .filter(|role| ROLES.contains(role))
        .collect();
    if known_roles.len() > 1 {
        report.add(
            page,
            Some(fence.line),
            format!("fence has more than one role: {}.", known_roles.join(", ")),
        );
    }

    if known_roles.contains(&ROLE_COMMAND) {
        match contexts.as_slice() {
            [] => report.add(
                page,
                Some(fence.line),
                "runbook-command fence has no execution context class.",
            ),
            [context] => {
                let id = &context[CONTEXT_PREFIX.len()..];
                if context_ids.is_some_and(|ids| !ids.contains(id)) {
                    report.add(
                        page,
                        Some(fence.line),
                        format!(
                            "unknown execution context '{context}'; add it to {THEME_DIR}/{CONTEXTS_JSON} or fix the class."
                        ),
                    );
                }
            }
            several => report.add(
                page,
                Some(fence.line),
                format!(
                    "runbook-command fence has more than one execution context: {}.",
                    several.join(", ")
                ),
            ),
        }
    } else if !contexts.is_empty() {
        report.add(
            page,
            Some(fence.line),
            format!(
                "execution context {} on a fence without runbook-command.",
                contexts.join(", ")
            ),
        );
    }
}

/// Checks the lines outside fences: admonition tags, prose context labels
/// and links.
fn check_prose(page: &Path, src: &Path, scanned: &ScannedPage, report: &mut Report) {
    for (number, raw) in &scanned.prose {
        let stripped = markdown::strip_container_prefix(raw);
        let quoted = raw.trim_start().starts_with('>');

        if let Some(tag) = markdown::admonition_tag(stripped) {
            if quoted && !ADMONITIONS.contains(&tag) {
                report.add(
                    page,
                    Some(*number),
                    format!(
                        "unknown admonition [!{tag}]; it renders as a plain blockquote. Use one of {}.",
                        ADMONITIONS.join(", ")
                    ),
                );
            }
        }

        if markdown::has_run_from_label(&markdown::strip_inline_code(raw)) {
            report.add(
                page,
                Some(*number),
                "execution context written in prose; the fence class carries it.",
            );
        }

        for target in markdown::link_targets(raw) {
            let Some(resolved) = resolve_link(page, src, &target) else {
                continue;
            };
            if !resolved.exists() {
                report.add(
                    page,
                    Some(*number),
                    format!("link target does not exist: {target}"),
                );
            } else if resolved.extension().is_some_and(|ext| ext == "md")
                && !paths::is_inside(&resolved, src)
            {
                report.add(
                    page,
                    Some(*number),
                    format!("link leaves the book source directory: {target}"),
                );
            }
        }
    }
}

/// The file a relative link points at, or `None` for anchors, URLs with a
/// scheme, and empty targets. A leading `/` resolves against the source
/// directory.
fn resolve_link(page: &Path, src: &Path, target: &str) -> Option<PathBuf> {
    if target.is_empty() || target.starts_with('#') || markdown::has_scheme(target) {
        return None;
    }

    let end = target.find(['#', '?']).unwrap_or(target.len());
    let path = markdown::percent_decode(&target[..end]);
    if path.is_empty() {
        return None;
    }

    let base = if path.starts_with('/') {
        src
    } else {
        page.parent()?
    };
    Some(paths::normalize(&base.join(path.trim_start_matches('/'))))
}

/// Every page `SUMMARY.md` links to.
fn summary_chapters(summary: &Path, src: &Path) -> HashSet<PathBuf> {
    let Ok(text) = std::fs::read_to_string(summary) else {
        return HashSet::new();
    };

    markdown::scan(&text)
        .prose
        .iter()
        .flat_map(|(_, raw)| markdown::link_targets(raw))
        .filter_map(|target| resolve_link(summary, src, &target))
        .collect()
}

/// Every `.md` file under `directory`, sorted.
fn markdown_files(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_markdown(directory, &mut files);
    files.sort();
    files
}

fn collect_markdown(directory: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_markdown(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            files.push(path);
        }
    }
}
