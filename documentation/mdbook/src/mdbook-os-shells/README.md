# The mdbook-os-shells Skill

## Purpose

`mdbook-os-shells` is a Claude Code skill for cross-platform shell commands in
mdBook. It adds four code block types: one each for Linux, macOS and Windows,
and one for a command that is the same on all three. Each renders with a
coloured header holding a collapse chevron, the OS icon, a label and a copy
button.

## The Blocks

```bash shell-linux
sudo apt install ripgrep
```

```zsh shell-macos
brew install ripgrep
```

```powershell shell-windows
winget install -e --id BurntSushi.ripgrep.MSVC
```

A command that is the same on every OS:

```bash shell-all
rg --version
```

## Writing A Block

Put the fence language first, then exactly one shell class:

````markdown source
```bash shell-linux
sudo apt install ripgrep
```

```zsh shell-macos
brew install ripgrep
```

```powershell shell-windows
winget install -e --id BurntSushi.ripgrep.MSVC
```
````

| Class | Header | Usual language |
| --- | --- | --- |
| `shell-linux` | Linux icon, "LINUX" | `bash` |
| `shell-macos` | Apple icon, "MACOS" | `zsh` or `bash` |
| `shell-windows` | Windows icon, "WINDOWS" | `powershell` |
| `shell-all` | All three icons, "ALL PLATFORMS" | `bash` |

When a command differs between operating systems, give one block per OS, in the
order Linux, macOS, Windows. Leave out any OS the step does not apply to.

When a command is exactly the same on all three, give one `shell-all` block
instead. It must also behave the same, and print the same, in bash, zsh and
PowerShell, which a glob, a quote or a `$variable` often does not. When a step
applies to only two of the three, give their two blocks.

Any prose that qualifies a command goes before its block, in an admonition,
never after it: nobody reads past a block until they have run it. Use
`[!CAUTION]` when the command needs administrator or root rights, or is
destructive or hard to undo; `[!WARNING]` for what to do when it fails; and
`[!NOTE]` for anything else to know before running it.

A block with an unknown shell class, such as `shell-mac`, or with more than one
renders with a red header naming the problem.

## Using The Skill

Ask Claude Code in plain words, for example "add the OS shell blocks to
`docs/mdbook`" or "show this install command for Linux, macOS and Windows".

To set up a book, Claude Code copies `os-shells.css` and `os-shells.js` into the
book's `assets/` directory, copies the three icon files into
`src/assets/os-shells/`, and adds the CSS and JavaScript to `book.toml`:

```toml source
[output.html]
additional-css = ["assets/os-shells.css"]
additional-js = ["assets/os-shells.js"]
```

It keeps any entries already in those lists. It also copies the skill's
`highlight.js` to the book's `theme/highlight.js`, which mdBook uses in place of
its built-in highlighter, then runs `mdbook build`.

That `highlight.js` is mdBook 0.5's own highlighter, Highlight.js 10.1.1, with
the PowerShell language added. mdBook's built-in copy has no PowerShell, so
without it every `powershell` block logs a console warning. If a book already
has its own `theme/highlight.js`, Claude Code says so instead of overwriting it.

The script fetches the icons from the built book, so they appear when the book
is served over HTTP, as with `mdbook serve` or GitHub Pages. A book opened
straight from disk shows the blocks without icons.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `assets/os-shells.css` | The block styles and the colours for each OS. |
| `assets/os-shells.js` | Builds the headers, and fetches the icons into them. |
| `assets/icons/linux.svg` | The Linux icon. |
| `assets/icons/macos.svg` | The macOS icon. |
| `assets/icons/windows.svg` | The Windows icon. |
| `assets/highlight.js` | mdBook's highlighter with PowerShell added. |

The copies in a book are not edited. When the skill's files change, copy them
over again.

## Changing The Colours

Each block type has six colours, set as CSS properties:
`--os-shell-<os>-header` and `-header-text` for the header,
`-background` and `-text` for the code body, `-border` for the outline and
`-hover` for the header buttons on hover, where `<os>` is `linux`, `macos`,
`windows` or `all`. `--os-shell-radius` sets the corner radius of every block. To change
them for one book, override
those properties in the book's own stylesheet rather than editing
`os-shells.css`.

## Licence

The OS icons are from Font Awesome Free 6.7.2, licensed CC BY 4.0. Each `.svg`
file carries its attribution comment, which must stay. `highlight.js` is
Highlight.js, licensed BSD-3-Clause, and keeps its licence header.
