# The mdbook-runbooks Skill

## Purpose

`mdbook-runbooks` is a Claude Code skill for operational documentation written
in mdBook. It gives a book a runbook theme, and gives Claude Code the
conventions for writing pages in it.

## What A Book Gets

- **Coloured execution-context headers.** Every command block names where it
  runs (a machine and account, the local workstation, or an LLM agent) in a
  coloured header, so the reader never has to guess.
- **Copy and collapse buttons.** Commands and configuration get a copy button.
  Expected output does not, because it is read rather than reused.
- **A checker.** `runbook check` enforces the mechanical conventions at
  build time, including links inside pages, which mdBook itself never checks.

Numbered steps are drawn as cards by a separate skill,
[mdbook-steps](../mdbook-steps/README.md), and expected output and
`[!EXPECTED]` callouts by another,
[mdbook-expected](../mdbook-expected/README.md). Claude Code sets both up
alongside the theme.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `reference/authoring.md` | The authoring conventions. |
| `assets/runbook.css` | The theme. |
| `assets/runbook.js` | The page enhancements. |
| `bin/runbook` | The context generator and the checker, put there by `install.sh`. |
| `assets/runbook-contexts.json` | Starter execution contexts. |
| `assets/book.toml` | Settings for a new book. |

## Files In A Book That Uses It

| Path | Edited per book |
| --- | --- |
| `runbook/runbook.css` | No. A copy from the skill. |
| `runbook/runbook.js` | No. A copy from the skill. |
| `runbook/runbook-contexts.json` | Yes. The book's execution contexts. |
| `runbook/runbook-contexts.js` | No. Generated from the JSON. |

## Requirements

- mdBook 0.5.
- The `runbook` binary, installed by `install.sh`.
- `mdbook-mermaid`, only if the book uses Mermaid diagrams.
