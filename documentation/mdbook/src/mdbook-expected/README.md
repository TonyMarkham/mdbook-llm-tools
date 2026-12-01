# The mdbook-expected Skill

## Purpose

`mdbook-expected` is a Claude Code skill for showing the result a reader should
see after doing something. Literal output and results described in prose both
render as a yellow box, with a header holding a collapse chevron, a tick icon
and the label "Expected result". Neither has a copy button, because an
expected result is read, not reused. Literal output worked out from the source
rather than captured from a run is marked as unverified, with a red dashed
border that marches around the box and a note in its header.

## The Blocks

A command, then the literal output it should print:

```bash shell-linux
mdbook --version
```

```zsh shell-macos
mdbook --version
```

> [!NOTE]
>
> Your version may be newer.

```text expected-result
mdbook v0.5.4
```

Literal output worked out from the source rather than captured from a run, such
as the last line `install.sh` prints, read from the script:

> [!NOTE]
>
> The path starts with the root of the repository you installed into.

```text expected-result __unverified__
PASS: installed mdbook-base, mdbook-runbooks, mdbook-os-shells, mdbook-steps, mdbook-expected, mdbook-source, mdbook-callouts and mdbook-manual-tests to /home/you/project/.claude/skills
```

A command that prints nothing:

```bash shell-linux
true
```

```zsh shell-macos
true
```

```text expected-result
```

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

When the output was worked out from the source rather than captured from a
run, add the `__unverified__` class after `expected-result`. The box then
has a red dashed border that marches around it, and its header says
"Unverified: worked out from the source, not captured from a run".

The moving border asks whoever runs the step to capture the real output:
replace the block's contents with exactly what the run printed, and remove the
class in the same edit. Never remove the class alone, which leaves
unverified output looking captured. The border stops moving for readers who
ask for reduced motion.

````markdown source
```text expected-result __unverified__
PASS: example.service is active.
```
````

When a command prints nothing, write an empty block. The box shows a muted "No
output" in place of the output, so every page shows it the same way. Anything
that qualifies it goes in a callout before it, as for any other result:

````markdown source
> [!NOTE]
>
> If there is no record, a `WARNING:` line says so.

```text expected-result
```
````

For a result described in prose, use the `[!EXPECTED]` callout, keeping the `>`
marker on every line, including blank ones:

```markdown source
> [!EXPECTED]
>
> The built book opens in your browser.
```

- Put the expected result below the command or action it belongs to, with
  nothing between them but the admonitions that qualify the result.
- Any prose that qualifies a result goes before its block, in an admonition,
  never after it. Nobody reads past a block until they have compared it.
- Prefer output captured from a real run, and mark unverified output with
  the `__unverified__` class.
- Mark illustrative output, such as an example that is not what this command
  prints, in a `[!NOTE]` before the block.
- When a value varies between runs, such as a version, a timestamp or a path,
  say so in a `[!NOTE]` before the block rather than inventing placeholder
  syntax.
- Say what to do when the result differs or the step fails in a `[!WARNING]`
  before the block.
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
| `--expected-border` | `#c99a06` | The border. |
| `--expected-hover` | `#d9a90f` | The chevron on hover. |
| `--expected-unverified-outline` | `#d32f2f` | The marching border of an unverified box. |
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
