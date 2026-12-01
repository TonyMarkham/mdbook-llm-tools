# The mdbook-callouts Skill

## Purpose

`mdbook-callouts` is a Claude Code skill for callouts. It draws mdBook's own
admonitions, and two callouts of its own, as the same kind of box as the
os-shells and expected-result blocks: a header in the callout's colour, holding
a collapse chevron, an icon and a label, above a tinted body, with a 1px
outline in the header's colour.

## The Callouts

mdBook's five admonitions:

> [!NOTE]
>
> Anything to know before going on.

> [!TIP]
>
> An optional suggestion or easier approach.

> [!IMPORTANT]
>
> Information the reader must not overlook.

> [!WARNING]
>
> A risky condition, or what to do when something fails.

> [!CAUTION]
>
> A destructive outcome, or a reason to stop.

Why a step is done:

> [!WHY]
>
> The service must keep running while it stops starting at boot.

Commands, and their results, that need administrator or root rights:

> [!ELEVATED]
>
> ```bash shell-linux
> sudo id -u
> ```
>
> ```text expected-result
> 0
> ```

## Writing A Callout

Put the tag on the first line, alone, and keep the `>` marker on every line,
including blank ones:

```markdown source
> [!WHY]
>
> The service must keep running while it stops starting at boot.
```

`[!ELEVATED]` wraps the command blocks themselves, with their expected
results, so they keep their own headers inside the box:

````markdown source
> [!ELEVATED]
>
> ```bash shell-linux
> sudo id -u
> ```
>
> ```text expected-result
> 0
> ```
````

- Wrap every command block that needs administrator rights on Windows, or
  `sudo` or root on Linux and macOS, and its result, in an `[!ELEVATED]` box.
  Commands that need no elevation stay outside it.
- The box says that the commands need elevation, so no other callout needs to.
  A callout inside it says only how to elevate, such as which console to open.
- Callouts can nest: a `[!NOTE]` inside an `[!ELEVATED]` box keeps its own box.
  Nest them by adding a `>` for each level.

The tag must be exactly one of `NOTE`, `TIP`, `IMPORTANT`, `WARNING`,
`CAUTION`, `WHY` or `ELEVATED`, in capitals. Anything else renders as a plain
blockquote with the tag left in it.

## Using The Skill

Ask Claude Code in plain words, for example "add the callout boxes to
`docs/mdbook`" or "explain why this step is done".

To set up a book, Claude Code copies `callouts.css` and `callouts.js` into the
book's `assets/` directory and adds them to `book.toml`:

```toml source
[output.html]
admonitions = true
additional-css = ["assets/callouts.css"]
additional-js = ["assets/callouts.js"]
```

It keeps any entries already in those lists, then runs `mdbook build`.
`admonitions = true` is one of the mdbook-base settings; without it, mdBook
renders its own five admonitions as plain blockquotes too.

The icons of `[!WHY]` and `[!ELEVATED]` are drawn by the script, and those of
mdBook's admonitions come from mdBook, so they all show when the book is opened
straight from disk.

## Changing The Colours

| Property | Default | Sets |
| --- | --- | --- |
| `--callout-note` | `#0969da` | NOTE's header and outline. |
| `--callout-tip` | `#1a7f37` | TIP's header and outline. |
| `--callout-important` | `#8250df` | IMPORTANT's header and outline. |
| `--callout-warning` | `#9a6700` | WARNING's header and outline. |
| `--callout-caution` | `#cf222e` | CAUTION's header and outline. |
| `--callout-why` | `#7a5c3e` | WHY's header and outline. |
| `--callout-elevated` | `#24292f` | ELEVATED's header and outline. |
| `--callout-<kind>-background` | A pale tint of each | Each callout's body. |
| `--callout-header-text` | `#ffffff` | The header text and icons. |
| `--callout-text` | `#1f2328` | The body text. |
| `--callout-radius` | `1.2rem` | The corner radius. |

To change them for one book, override those properties in the book's own
stylesheet rather than editing `callouts.css`. Keep the text readable against
its background.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `assets/callouts.css` | The box styles and colours. |
| `assets/callouts.js` | Builds the boxes. |

The copies in a book are not edited. When the skill's files change, copy them
over again.
