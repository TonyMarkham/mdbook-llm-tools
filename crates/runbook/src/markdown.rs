//! Line-level Markdown scanning: code fences, inline code, links and
//! admonition markers. Deliberately simple; see the limits noted on each
//! function.

/// A fenced code block's opening line.
pub struct Fence {
    /// The 1-based line number of the opening fence.
    pub line: usize,
    /// The info string after the fence marker, trimmed.
    pub info: String,
}

/// A page split into code fences and the lines outside them.
pub struct ScannedPage {
    /// Every fenced code block's opening line.
    pub fences: Vec<Fence>,
    /// Every line outside a fenced block, with its 1-based line number.
    pub prose: Vec<(usize, String)>,
    /// The line of a fence that is never closed, if any.
    pub unclosed_fence: Option<usize>,
}

/// Splits a page into fences and prose. Fences inside blockquotes and list
/// items are found; a fence must be closed by the same character, at least
/// as many times, with nothing after it.
pub fn scan(text: &str) -> ScannedPage {
    let mut fences = Vec::new();
    let mut prose = Vec::new();
    let mut open: Option<(char, usize, usize)> = None;

    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        let marker = fence_marker(strip_container_prefix(raw));

        match open {
            None => match marker {
                Some((character, length, info)) if !(character == '`' && info.contains('`')) => {
                    open = Some((character, length, number));
                    fences.push(Fence {
                        line: number,
                        info: info.trim().to_string(),
                    });
                }
                _ => prose.push((number, raw.to_string())),
            },
            Some((open_character, open_length, _)) => {
                if let Some((character, length, info)) = marker {
                    if character == open_character
                        && length >= open_length
                        && info.trim().is_empty()
                    {
                        open = None;
                    }
                }
            }
        }
    }

    ScannedPage {
        fences,
        prose,
        unclosed_fence: open.map(|(_, _, line)| line),
    }
}

/// Removes leading blockquote markers and indentation.
pub fn strip_container_prefix(line: &str) -> &str {
    let mut rest = line;
    loop {
        let trimmed = rest.trim_start_matches([' ', '\t']);
        match trimmed.strip_prefix('>') {
            Some(after) => rest = after,
            None => return trimmed,
        }
    }
}

/// A run of three or more backticks or tildes at the start of `line`, as
/// (character, run length, text after the run).
fn fence_marker(line: &str) -> Option<(char, usize, &str)> {
    let character = line.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let length = line.chars().take_while(|c| *c == character).count();
    (length >= 3).then(|| (character, length, &line[length..]))
}

/// Removes inline code spans, so their contents are never read as links.
/// A backtick run with no closing run of the same length is left as text.
pub fn strip_inline_code(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] != b'`' {
            let next = line[index..]
                .find('`')
                .map_or(line.len(), |offset| index + offset);
            out.push_str(&line[index..next]);
            index = next;
            continue;
        }

        let run = bytes[index..].iter().take_while(|b| **b == b'`').count();
        if let Some(close) = find_backtick_run(bytes, index + run, run) {
            index = close + run;
        } else {
            out.push_str(&line[index..index + run]);
            index += run;
        }
    }

    out
}

/// The start of the next backtick run of exactly `length`, from `from`.
fn find_backtick_run(bytes: &[u8], from: usize, length: usize) -> Option<usize> {
    let mut index = from;
    while index < bytes.len() {
        if bytes[index] == b'`' {
            let run = bytes[index..].iter().take_while(|b| **b == b'`').count();
            if run == length {
                return Some(index);
            }
            index += run;
        } else {
            index += 1;
        }
    }
    None
}

/// Link targets in one line: inline links and images written on that line,
/// and a reference definition starting it. Inline code is ignored, and
/// `<…>` targets are unwrapped.
pub fn link_targets(line: &str) -> Vec<String> {
    let text = strip_inline_code(line);
    let mut targets = inline_link_targets(&text);

    if let Some(target) = reference_definition_target(&text) {
        targets.push(target);
    }

    targets
}

/// Targets of `](target)` and `](target "title")`.
fn inline_link_targets(text: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut search_from = 0;

    while let Some(offset) = text[search_from..].find("](") {
        let start = search_from + offset + 2;
        match parse_inline_destination(&text[start..]) {
            Some((target, consumed)) => {
                targets.push(target);
                search_from = start + consumed;
            }
            None => search_from = start,
        }
    }

    targets
}

/// Parses `target)` or `target "title")` after `](`, returning the target
/// and how many bytes were consumed.
fn parse_inline_destination(rest: &str) -> Option<(String, usize)> {
    let trimmed = rest.trim_start();
    let mut consumed = rest.len() - trimmed.len();

    let (target, after) = if let Some(inside) = trimmed.strip_prefix('<') {
        let end = inside.find('>')?;
        (inside[..end].to_string(), &inside[end + 1..])
    } else {
        let end = trimmed
            .find(|c: char| c == ')' || c.is_whitespace())
            .unwrap_or(trimmed.len());
        if end == 0 {
            return None;
        }
        (trimmed[..end].to_string(), &trimmed[end..])
    };
    consumed += trimmed.len() - after.len();

    let mut tail = after.trim_start();
    if let Some(quote) = tail.chars().next().filter(|c| *c == '"' || *c == '\'') {
        if tail.len() < after.len() {
            let inside = &tail[1..];
            let close = inside.find(quote)?;
            tail = &inside[close + 1..];
        }
    }
    let tail = tail.trim_start();

    tail.strip_prefix(')')?;
    consumed += after.len() - tail.len() + 1;
    Some((target, consumed))
}

/// The target of a reference definition such as `[name]: target`, indented
/// by at most three spaces.
fn reference_definition_target(text: &str) -> Option<String> {
    let indent = text.chars().take_while(|c| c.is_whitespace()).count();
    if indent > 3 {
        return None;
    }

    let rest = text.trim_start().strip_prefix('[')?;
    let close = rest.find(']')?;
    if close == 0 {
        return None;
    }
    let rest = rest[close + 1..].strip_prefix(':')?.trim_start();

    if let Some(inside) = rest.strip_prefix('<') {
        let end = inside.find('>')?;
        return Some(inside[..end].to_string());
    }

    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    (end > 0).then(|| rest[..end].to_string())
}

/// True when `target` starts with a URL scheme such as `https:`.
pub fn has_scheme(target: &str) -> bool {
    let mut characters = target.chars();
    if !characters.next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    for character in characters {
        if character == ':' {
            return true;
        }
        if !(character.is_ascii_alphanumeric() || matches!(character, '+' | '.' | '-')) {
            return false;
        }
    }
    false
}

/// Decodes `%XX` escapes. Invalid escapes are kept as written.
pub fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && bytes[index + 1].is_ascii_hexdigit()
            && bytes[index + 2].is_ascii_hexdigit()
        {
            // Both bytes are ASCII hex digits, so the slice is on character
            // boundaries and always parses.
            if let Ok(byte) = u8::from_str_radix(&text[index + 1..index + 3], 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }

    String::from_utf8_lossy(&out).into_owned()
}

/// The tag of an admonition marker line such as `[!NOTE]`.
pub fn admonition_tag(stripped: &str) -> Option<&str> {
    let tag = stripped.trim_end().strip_prefix("[!")?.strip_suffix(']')?;
    (!tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphabetic())).then_some(tag)
}

/// True when the line labels an execution context in bold prose, such as
/// `**Run from:**`, matched without regard to case.
pub fn has_run_from_label(line: &str) -> bool {
    let mut search_from = 0;

    while let Some(offset) = line[search_from..].find("**") {
        let start = search_from + offset + 2;
        let rest = line[start..].trim_start();
        let lower = rest.get(..8).map(str::to_ascii_lowercase);
        if lower.as_deref() == Some("run from") {
            let after = rest[8..].trim_start();
            let after = after.strip_prefix(':').unwrap_or(after).trim_start();
            if after.starts_with("**") {
                return true;
            }
        }
        search_from = start;
    }

    false
}
