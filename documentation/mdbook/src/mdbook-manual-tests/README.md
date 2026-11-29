# The mdbook-manual-tests Skill

## Purpose

`mdbook-manual-tests` is a Claude Code skill for manual test procedures: tests
a person runs by hand because running them changes the machine, such as
starting a service, writing keys into a home directory or changing a setting.
Claude writes the procedures, from the project's code and what you tell it, and
you run them, comparing what you see against the expected results.

It puts the tests in a Manual Testing section of an mdBook, split so that no
page gets long: a directory per feature, sub-directories grouping a feature's
tests where that makes sense, and a page per test. Each test is
written once, rather than once for Linux, once for macOS and once for Windows.
Every command is an OS shell block, so you always see which platforms it is
for: one `shell-all` block when it is the same on all three, and one block per
OS when it is not.

To use it, ask in plain words, for example "write manual tests for the key
generation feature into `docs/mdbook`".

## What It Builds

```text
src/
  SUMMARY.md
  manual-testing/
    README.md                 the testing summary for the whole section
    <feature>/
      README.md               the testing summary for this feature
      <test>.md               one page per test
      <group>/                a group of related tests, at any depth
        README.md             the testing summary for this group
        <test>.md
```

- The section `README.md` summarises the testing: what it covers, the
  platforms, the features in test order and what every test needs.
- Each feature `README.md` summarises that feature's tests, not the feature
  itself: what they check, the order to run them and what they share. Each
  group `README.md` does the same for its group.
- Each test page has Purpose, Platforms, Prerequisites, Setup, Procedure and
  Cleanup. Setup records the state the test changes, in `### S1.` steps, and
  Cleanup puts it back, in `### C1.` steps. Both are drawn as the same cards
  as the Procedure's `### 1.` steps.
- A test that applies to only some platforms says which, and why, on its page
  and in the `README.md` of the directory holding it.
- `SUMMARY.md` lists the section exactly as the directories are laid out.

The full rules are in the skill's `reference/conventions.md`.

The book itself comes from the [mdbook-base](../mdbook-base/README.md) skill,
which creates it, or brings an existing one up to its settings, before the
section is added. Among them, page headings such as each test's Setup and
numbered steps stay out of the sidebar, and the feature sections fold.

A test page uses blocks from four other skills, which the skill sets up in the
book if it does not have them yet:

| Skill | Used for |
| --- | --- |
| [mdbook-steps](../mdbook-steps/README.md) | The numbered steps of each test's Setup, Procedure and Cleanup, drawn as the same cards. |
| [mdbook-os-shells](../mdbook-os-shells/README.md) | Every command: one `shell-all` block when it is the same on Linux, macOS and Windows, one block per OS otherwise. |
| [mdbook-expected](../mdbook-expected/README.md) | The expected result of each step. |
| [mdbook-source](../mdbook-source/README.md) | Files and configuration the tester writes by hand. |

## What Claude Does And Does Not Do

- It reads the project's code and proposes the features and tests, and writes
  nothing until you agree to the list.
- It never runs a test, its Setup or its Cleanup. Those change the machine, so
  you run them.
- Because it does not run them, the expected output it writes is reconstructed
  from the code, and each such block says so. When you tell it what a step
  really printed, it replaces the block and removes that sentence.
- When the code does not settle what a step should show, it asks you rather
  than guessing.

## The Checker

The `mdbook-manual-tests-checker` agent reviews the pages Claude wrote. It
checks the writing, not the outcome of a test run:

- the layout, `SUMMARY.md` and the summary tables all list the same pages, in
  the same order;
- every test page has its sections, one behaviour, real expected results, and
  a Cleanup that restores what Setup recorded;
- nothing is repeated once per platform, and every platform-specific test says
  why;
- commands, options, paths and output match the project's code; and
- links resolve.

It reports only problems that matter to the tester, their machine or the book,
and ignores minutiae such as wording and formatting. Each fix changes a page
and asks for another review, so a checker that flagged small things would keep
a session going for hours.

It cannot change a page. Besides Read, Grep and Glob, it has Bash, which its
instructions limit to commands that only find and read files, such as `find`
and `grep`, because some versions of Claude Code have no Grep or Glob tool. It
reports each problem as `path:line: problem — rule`, lists anything it could
not trace to the code under "Needs confirmation" for you to settle, and ends
with a `PASS:` or `FAIL:` line.

Claude passes it the facts you gave, such as output you captured, so it does
not report them as untraced.

## The Review History

After each review, Claude records it with `bin/manual-tests history add`: the
files reviewed, the problems fixed, the ones dismissed and why, and any waiting
on you. The checker reads the history with `bin/manual-tests history show`
before its next review, so it does not raise a dismissed problem again, or
re-review text an earlier review passed, unless that text has changed.

The history is `mdbook-manual-tests/reviews.md` inside the repository's git
directory (usually `.git/`), so it is never committed, and each clone or
worktree has its own.

To start afresh, run `/mdbook-manual-tests-clear-history`, which deletes it.
Claude only runs that skill when you invoke it.

## The Stop Hook

The skill declares a Stop hook in its own frontmatter, so nothing is added to
your `.claude/settings.json`. Claude Code registers the hook when the skill is
first used in a session, and keeps it for the rest of the session.

At the end of each turn, the hook runs `bin/manual-tests stop-hook`, which:

1. lists the files `git status` shows as changed under the
   `src/manual-testing/` directory of any book (a directory with a
   `book.toml`), plus the `src/SUMMARY.md` beside one;
2. lets the turn end if none of them has changed since the hook last asked for
   a review; and
3. otherwise blocks the turn from ending, and tells Claude to run the checker on
   those files, fix the problems it judges real, ask you about anything only
   you can decide, record the review in the history, and tell you what it
   found, what it changed, and which problems it dismissed and why.

The hook records what it asked about in `mdbook-manual-tests/reviewed` inside
the repository's git directory (usually `.git/`), so it is never committed. The
next stop asks only about pages changed since then.

The hook asks for a review; it cannot tell whether one ran. A second stop with
the same pages is let through either way, so that a review which changes
nothing, or a turn waiting on your answer, can end.

If the hook itself fails, for example because git is not installed, Claude Code
shows the error and the turn still ends: the hook never traps a session.

The hook does not run before the skill is first used in a session, in a fresh
worktree or clone where the install has not been run, or for a book inside a
git submodule. The skill tells Claude to run the checker itself whenever it has
changed pages and the hook did not ask.

> [!NOTE]
>
> On Windows, Claude Code runs hook commands in Git Bash. Without Git Bash it
> falls back to PowerShell, where the hook command does not run, so ask Claude
> to run the checker before you accept changes to the section.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads, and the Stop hook. |
| `reference/conventions.md` | The layout, page structure and writing rules, read by both the skill and the checker. |
| `bin/manual-tests` | The Stop hook and review history binary, put there by the install scripts and never committed. |

The checker agent is installed separately, as
`.claude/agents/mdbook-manual-tests-checker.md`. Claude Code loads agents when a
session starts, so after installing, start a new session before using the
skill.
