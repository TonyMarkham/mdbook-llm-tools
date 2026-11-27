# The mdbook-runbooks Skill

## Purpose

`mdbook-runbooks` is a Claude Code skill for operational documentation written
in mdBook. It gives a book a runbook theme, and gives Claude Code the
conventions for writing pages in it.

## What A Book Gets

- **Coloured execution-context headers.** Every command block names where it
  runs (a machine and account, the local workstation, or an LLM agent) in a
  coloured header, so the reader never has to guess.
- **Step cards.** Each numbered `### N.` step under `## Procedure` renders as
  its own card.
- **Copy and collapse buttons.** Commands and configuration get a copy button.
  Expected output does not, because it is read rather than reused.
- **Expected-result boxes.** Literal output and `[!EXPECTED]` callouts render
  in a distinct style.
- **A checker.** `runbook.py check` enforces the mechanical conventions at
  build time, including links inside pages, which mdBook itself never checks.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `reference/authoring.md` | The authoring conventions. |
| `assets/runbook.css` | The theme. |
| `assets/runbook.js` | The page enhancements. |
| `assets/runbook.py` | The context generator and the checker. |
| `assets/runbook-contexts.json` | Starter execution contexts. |
| `assets/book.toml` | Settings for a new book. |

## Files In A Book That Uses It

| Path | Edited per book |
| --- | --- |
| `runbook/runbook.css` | No. A copy from the skill. |
| `runbook/runbook.js` | No. A copy from the skill. |
| `runbook/runbook.py` | No. A copy from the skill. |
| `runbook/runbook-contexts.json` | Yes. The book's execution contexts. |
| `runbook/runbook-contexts.js` | No. Generated from the JSON. |

## Requirements

- mdBook 0.5.
- Python 3.11 or later, for `runbook.py`.
- `mdbook-mermaid`, only if the book uses Mermaid diagrams.
