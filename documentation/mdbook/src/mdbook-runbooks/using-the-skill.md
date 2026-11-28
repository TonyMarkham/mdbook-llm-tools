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
2. Sets the book up with the [mdbook-base](../mdbook-base/README.md) skill,
   which creates it or brings it up to the base settings and wide layout, then
   merges in the theme's own `book.toml` settings, showing you the diff for an
   existing book.
3. Copies the theme files into `<book>/runbook/`.
4. Agrees the [execution contexts](execution-contexts.md) with you and writes
   them to `runbook-contexts.json`.
5. Sets up the [mdbook-steps](../mdbook-steps/README.md),
   [mdbook-expected](../mdbook-expected/README.md) and
   [mdbook-source](../mdbook-source/README.md) skills in the same book, so
   numbered steps render as cards, expected results as boxes and files with
   their path, unless you do not want them.
6. Runs `runbook generate`, `mdbook build` and `runbook check`.
7. Proposes running the check in your build or CI. It changes nothing there
   without your agreement.

## Writing A Page

When asked to write or edit a page, Claude Code reads the
[authoring conventions](authoring-conventions.md) first, adds the page to
`SUMMARY.md`, then runs `mdbook build` and `runbook check`. It does not
report a page as done while either fails.

## Updating The Theme In A Book

The theme files in a book are copies. When the skill changes, ask Claude Code
to update the theme in the book. It copies the new files over, then runs
`generate` and `check`. Never edit the copies in a book; a change belongs in
the skill, or the next update loses it.

Step cards, expected results and code blocks used to be part of the theme
files, and are now the [mdbook-steps](../mdbook-steps/README.md),
[mdbook-expected](../mdbook-expected/README.md) and
[mdbook-source](../mdbook-source/README.md) skills. Updating a book from the
older theme files removes all three, so Claude Code sets those skills up in the
same change unless you do not want them. It also changes every
`runbook-expected` fence to `expected-result` and every `runbook-code` fence to
`source`, which `runbook check` reports until it is done.
