# Checking A Book

## Purpose

What `runbook check` enforces, and how to run it.

## Running It

```bash runbook-command command-local
.claude/skills/mdbook-runbooks/bin/runbook check --book <book>
```

It exits `0` when the book passes. Otherwise it prints one
`path:line: message` line per problem and exits `1`.

Run it after `mdbook build`, and on every build or CI run. It only protects
the book when it runs every time.

## What It Checks

- **Code fences.**
  - Every `runbook-command` block has exactly one execution context, and that
    context is defined.
  - No execution context appears without `runbook-command`.
  - No fence uses `runbook-code` or `runbook-expected`, which the theme no
    longer draws. The message names each one's replacement: `source` from
    mdbook-source, or `expected-result` from mdbook-expected.
  - There are no misspelt `runbook-*` classes.
  - The language comes first.
  - Every fence is closed.
- **Links.** Every relative link and image in every page points at a file that
  exists, including reference-style links. mdBook only checks `SUMMARY.md`
  entries, never links inside pages.
- **Unlisted pages.** Every page is listed in `SUMMARY.md`. mdBook never builds
  an unlisted page, so links to it break in the built site.
- **Admonitions.** Only `NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION` and
  `EXPECTED` are used. Any other tag renders as a plain blockquote.
- **Prose context labels.** No `**Run from:**` lines; the fence class carries
  the execution context.
- **Book settings.** `create-missing = false`, admonitions enabled, and the
  theme's CSS and JavaScript listed in `book.toml`, with
  `runbook-contexts.js` before `runbook.js`.
- **Theme files.** `runbook.css` and `runbook.js` are present, and
  `runbook-contexts.js` matches `runbook-contexts.json`.

## What It Does Not Check

- `#anchor` fragments in links.
- Links split across lines, and links written as HTML.
- Anything that needs judgment: whether a failure message names what to
  inspect, whether an admonition is on the right side of its command, whether
  expected output was really observed. Those are covered in the
  [authoring conventions](authoring-conventions.md).
