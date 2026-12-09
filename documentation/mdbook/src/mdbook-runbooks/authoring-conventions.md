# Authoring Conventions

## Purpose

A summary of the conventions for pages in a runbook book. The full text, which
Claude Code reads before writing any page, is `reference/authoring.md` in the
skill.

## Page Structure

- A page has `## Purpose` and, for an operational runbook, `## Procedure`.
- Steps are numbered `### N.` headings, in whatever section needs them, each
  between `<!-- BEGIN:<id> -->` and `<!-- END:<id> -->` markers, and can hold
  `### N.1.` sub-steps. The [mdbook-steps](../mdbook-steps/README.md) skill
  draws each one as a card.
- A page in a sequence ends with a `Continue` step linking to the next page.
- Only sections with real content. No empty prerequisites, rollback or
  troubleshooting sections.

## Code Blocks

| Class | Use | Copy button | Drawn by |
| --- | --- | --- | --- |
| `runbook-command` | A command the reader runs, plus one `command-<id>` context. | Yes | This theme |
| `source` | A file, lines to append to one, or a snippet the reader reproduces by hand. | Yes | [mdbook-source](../mdbook-source/README.md) |
| `expected-result` | Literal output to compare against. | No | [mdbook-expected](../mdbook-expected/README.md) |

- The language always comes first, for example `bash runbook-command command-local`.
- Name a file with `path=` on its `source` block, for example
  `ini source path=/etc/example.conf`, and add `mode=append` when the lines go
  at the end of an existing file. Do not name the file in a heading above it.
- Choose a real language for highlighting (`ini`, `dotenv`, `yaml`, `json`),
  not `text` by default.
- Never name the execution context in prose. The header shows it.

## Commands That Fail Loudly

- Wrap multi-command blocks in a `( set -eu … )` subshell, so `exit` never
  closes the reader's shell.
- Every check says what failed and what to inspect next.
- End with `PASS:`, `SKIP:` or `FAIL:`.
- Never print a credential.
- Make steps safe to rerun.
- Retry anything timing-dependent with a bounded loop.

## Expected Output

- Literal output goes in a `text expected-result` block directly below its
  command, and a result described in prose in an `[!EXPECTED]` callout. The
  [mdbook-expected](../mdbook-expected/README.md) skill draws both.
- Prefer output captured from a real run.
- When a value varies between runs, say so in a `NOTE` before the block.
- Mark unverified output with the `__unverified__` class, as in
  `text expected-result __unverified__`, and illustrative output in a
  `NOTE` before the block.

## Admonitions

- Any prose that qualifies a command or a result goes **before** its block, in
  an admonition, never after it.
- Anything that affects whether the reader runs a command goes **above** it.
  A command that needs administrator or root rights gets a `CAUTION`.
- Anything that interprets the result goes **above** the result: a `NOTE` for
  what it means, a `WARNING` for what to do when it differs or fails.
- A step most readers should skip opens with a `CAUTION`.
- Never put reassurance directly above a command block; put it inside the
  gating admonition, after the condition.
