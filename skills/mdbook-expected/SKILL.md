---
name: mdbook-expected
description: Add, write and edit expected-result blocks in an mdBook — literal output in a code block marked with the expected-result class, and prose results in an [!EXPECTED] callout, each rendered as a yellow box with a header holding a collapse chevron, a tick icon and the label "Expected result". Use when adding these blocks to a book, or writing or editing a page that shows the output or result a reader should see.
---

# mdBook expected-result blocks

This skill adds a box for the result a reader should see after doing
something. It comes in two forms, and both render the same way: a yellow header
holding a collapse chevron, a tick icon and the label "EXPECTED RESULT", above a
pale yellow body. Neither has a copy button, because an expected result is
read, not reused.

| Markdown | Use for |
| --- | --- |
| ```` ```text expected-result ```` | Literal output the reader compares against. |
| ```` ```text expected-result __reconstructed__ ```` | Literal output worked out from the source, not captured from a run. |
| `> [!EXPECTED]` | A result described in prose. |

Files in this skill, relative to this `SKILL.md`:

- `assets/expected.css` — the box styles and colours.
- `assets/expected.js` — builds the boxes.

## Set up a book

Confirm with the user which book to change before changing anything.

1. Copy `assets/expected.css` and `assets/expected.js` into the book's
   `assets/` directory, next to its `book.toml`.
2. Add the CSS and JavaScript to `book.toml`, keeping every entry already there:

   ```toml
   [output.html]
   additional-css = ["assets/expected.css"]
   additional-js = ["assets/expected.js"]
   ```

   The order among other entries does not matter.
3. Run `mdbook build <book>`. It must exit 0.

A book that uses the mdbook-runbooks theme needs this skill for its expected
results; the runbook theme does not draw them itself.

## Write an expected result

For literal output, put the fence language first, then the `expected-result`
class:

````markdown
```text expected-result
PASS: example.service is active.
```
````

For a result that is a description rather than literal output, use the
`[!EXPECTED]` callout. Put the tag on the first line, and keep the `>` marker
on every line, including blank ones:

```markdown
> [!EXPECTED]
>
> The service reports `active` and listens only on `127.0.0.1:19090`.
```

- Put the expected result below the command or action it belongs to, with
  nothing between them but the admonitions that qualify the result.
- Any prose that qualifies a result goes before its block, in an admonition,
  never after it. A reader reads past a block only once they have compared
  it. Use `[!NOTE]` for a value that varies between runs or for illustrative
  output, and `[!WARNING]` for what to do when the result differs or the step
  fails.
- Prefer output captured from a real run. When the output was worked out from
  the source instead, add the `__reconstructed__` class after `expected-result`:

  ````markdown
  ```text expected-result __reconstructed__
  PASS: example.service is active.
  ```
  ````

  The box then has a red dashed border that marches around it, and its header
  says "Reconstructed from the source, not captured from a run", so no prose
  needs to say so. The moving border asks whoever runs the
  step to capture the real output: replace the block's contents with exactly
  what the run printed, and remove the class in the same edit. Never remove
  the class alone, which would leave reconstructed output looking captured.
  The border stops moving for readers who ask for reduced motion, and when
  printed.
- Mark illustrative output, such as an example that is not what this command
  prints, as such in a `[!NOTE]` before the block.
- When a value varies between runs, such as a UUID, a timestamp or a path, say
  so in a `[!NOTE]` before the block rather than inventing placeholder syntax.
- Use `text` as the language unless the output really is in a language worth
  highlighting, such as `json`.
- Only results go in these blocks. Commands and configuration go in their own
  blocks.

The tag must be exactly `[!EXPECTED]`, alone on its line. Anything else, such as
`[!EXPECT]`, renders as a plain blockquote with the tag left in it. Check every
page you change in the built book before reporting it done.

## Change the colours

The box is set by CSS properties in `expected.css`: `--expected-header` and
`--expected-header-text` for the header, `--expected-background` and
`--expected-text` for the body, `--expected-border` for the border,
`--expected-hover` for the chevron on hover, `--expected-reconstructed-outline`
for the marching border of a reconstructed box, and `--expected-radius` for
the corner radius. To change them for one book, override those properties in the
book's own stylesheet rather than editing `expected.css`, so a later update of
the skill's files does not lose the change. Keep the header text and body text
dark enough to read against their backgrounds.

## Update a book

The CSS and JavaScript in a book are copies. When this skill's versions change,
copy them over again and rebuild. Never edit the copies in a book.
