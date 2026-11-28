# The mdbook-expected Skill

## Purpose

`mdbook-expected` is a Claude Code skill for showing the result a reader should
see after doing something. Literal output and results described in prose both
render as a yellow box, with a header holding a collapse chevron, a tick icon
and the label "Expected result". Neither has a copy button, because an
expected result is read, not reused.

## The Blocks

A command, then the literal output it should print:

```bash shell-linux
mdbook --version
```

```zsh shell-macos
mdbook --version
```

```text expected-result
mdbook v0.5.4
```

Your version may be newer.

A result that is a description rather than literal output:

> [!EXPECTED]
>
> The built book opens in your browser, and each numbered step under
> `## Procedure` is its own card.

## Writing A Block

For literal output, put the fence language first, then the `expected-result`
class:

````markdown source
```text expected-result
mdbook v0.5.4
```
````

For a result described in prose, use the `[!EXPECTED]` callout, keeping the `>`
marker on every line, including blank ones:

```markdown source
> [!EXPECTED]
>
> The built book opens in your browser.
```

- Put the expected result directly below the command or action it belongs to.
- Prefer output captured from a real run, and mark reconstructed or
  illustrative output as such.
- When a value varies between runs, such as a version, a timestamp or a path,
  say so in a sentence below the block rather than inventing placeholder
  syntax.
- Use `text` as the language unless the output is in a language worth
  highlighting, such as `json`.

The tag must be exactly `[!EXPECTED]`, alone on its line. Anything else renders
as a plain blockquote with the tag left in it.

## Using The Skill

Ask Claude Code in plain words, for example "add the expected-result blocks to
`docs/mdbook`" or "show the output this command should print".

To set up a book, Claude Code copies `expected.css` and `expected.js` into the
book's `assets/` directory and adds them to `book.toml`:

```toml source
[output.html]
additional-css = ["assets/expected.css"]
additional-js = ["assets/expected.js"]
```

It keeps any entries already in those lists, then runs `mdbook build`.

The tick icon is drawn by the script rather than loaded from a file, so it also
shows when the book is opened straight from disk.

## Changing The Colours

| Property | Default | Sets |
| --- | --- | --- |
| `--expected-header` | `#f2c230` | The header background. |
| `--expected-header-text` | `#3a2c00` | The header text and icons. |
| `--expected-background` | `#fff4c2` | The body background. |
| `--expected-text` | `#3a2c00` | The body text. |
| `--expected-border` | `#c99a06` | The outline. |
| `--expected-hover` | `#d9a90f` | The chevron on hover. |
| `--expected-radius` | `1.2rem` | The corner radius. |

To change them for one book, override those properties in the book's own
stylesheet rather than editing `expected.css`. Keep the text dark enough to
read against its background.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `assets/expected.css` | The box styles and colours. |
| `assets/expected.js` | Builds the boxes. |

The copies in a book are not edited. When the skill's files change, copy them
over again.
