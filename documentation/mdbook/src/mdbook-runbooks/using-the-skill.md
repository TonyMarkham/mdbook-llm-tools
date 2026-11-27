# Using The Skill

## Purpose

How to work with the skill through Claude Code.

## Asking Claude Code

Claude Code loads the skill when a request matches it. Ask in plain words:

- "Set up the runbook theme in `docs/mdbook`."
- "Create a runbook book in `docs/ops`."
- "Add an execution context for `deploy@WEB-01`."
- "Write a runbook for rotating the database password."
- "Check the runbook book."

You can also invoke it directly with `/mdbook-runbooks`.

## Setting Up A Book

When asked to set up a book, Claude Code:

1. Confirms which directory to use, and whether to create a new book or convert
   an existing one.
2. Writes or merges the `book.toml` settings, showing you the diff for an
   existing book.
3. Copies the theme files into `<book>/runbook/`.
4. Agrees the [execution contexts](execution-contexts.md) with you and writes
   them to `runbook-contexts.json`.
5. Runs `runbook.py generate`, `mdbook build` and `runbook.py check`.
6. Proposes running the check in your build or CI, and ignoring the build
   output in `.gitignore`. It changes neither without your agreement.

## Writing A Page

When asked to write or edit a page, Claude Code reads the
[authoring conventions](authoring-conventions.md) first, adds the page to
`SUMMARY.md`, then runs `mdbook build` and `runbook.py check`. It does not
report a page as done while either fails.

## Updating The Theme In A Book

The theme files in a book are copies. When the skill changes, ask Claude Code
to update the theme in the book. It copies the new files over, then runs
`generate` and `check`. Never edit the copies in a book; a change belongs in
the skill, or the next update loses it.
