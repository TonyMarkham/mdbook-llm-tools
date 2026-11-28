# The mdbook-source Skill

## Purpose

`mdbook-source` is a Claude Code skill for source the reader reproduces by
hand: a whole file, lines to append to a file, or a snippet. Each block gets a
header holding a collapse chevron, an icon, its label and a copy button, above
code that keeps mdBook's syntax highlighting. The header names the file, so the
page no longer needs a heading or a sentence to do it.

## The Blocks

A whole file, with `path=`:

```ini source path=/etc/systemd/system/example.service
[Unit]
Description=Example service
After=network-online.target

[Service]
# Runs as its own unprivileged account.
User=example
ExecStart=/usr/local/bin/example --config /etc/example/config.yaml
```

Lines to append to an existing file, with `path=` and `mode=append`:

```bash source path=/home/deploy/.bashrc mode=append
export C_RED=$'\033[1;31m'
export C_GREEN=$'\033[1;32m'
export C_RESET=$'\033[0m'
```

A snippet that does not belong to one file, with no `path=`:

```rust source
fn main() {
    println!("Hello from a snippet");
}
```

## Writing A Block

Put the fence language first, then the `source` class, then any options:

````markdown source
```ini source path=/etc/systemd/system/example.service
[Service]
ExecStart=/usr/local/bin/example
```

```bash source path=/home/deploy/.bashrc mode=append
export C_GREEN=$'\033[1;32m'
```

```rust source
fn main() {}
```
````

| Option | Meaning | Header |
| --- | --- | --- |
| `path=<file>` | The block is that whole file. | Teal, with the path |
| `path=<file> mode=append` | The lines go at the end of that existing file. | Lavender, "APPEND TO" and the path |
| No `path=` | A snippet that does not belong to one file. | Teal, "SOURCE" |

- Choose the fence language for syntax highlighting, such as `ini`, `bash`,
  `yaml`, `json` or `toml`. Use `text` only when nothing better applies.
- mdBook turns each word after the language into a class, so a path cannot
  contain spaces or commas. Name such a file in the sentence above a block with
  no `path=` instead.
- Commands the reader runs and output they compare against do not go in a
  source block.

A block with an unknown mode, more than one `path=` or `mode=`, or
`mode=append` without a path renders with a red header naming the problem.

## Using The Skill

Ask Claude Code in plain words, for example "add source blocks to
`docs/mdbook`" or "show this config file with its path".

To set up a book, Claude Code copies `source.css` and `source.js` into the
book's `assets/` directory and adds them to `book.toml`:

```toml source
[output.html]
additional-css = ["assets/source.css"]
additional-js = ["assets/source.js"]
```

It keeps any entries already in those lists, then runs `mdbook build`. The icons
are drawn by the script, so they also show when the book is opened straight
from disk.

## Changing The Colours

| Property | Default | Sets |
| --- | --- | --- |
| `--source-file-header` | `#b9ddd6` | The header of whole files and snippets. |
| `--source-file-header-text` | `#0d4a44` | Their header text and icons. |
| `--source-file-border` | `#7fbfb3` | Their outline. |
| `--source-file-hover` | `#a3d2c9` | Their buttons on hover. |
| `--source-append-header` | `#d9d0f0` | The header of lines to append. |
| `--source-append-header-text` | `#3b2d6b` | Their header text and icons. |
| `--source-append-border` | `#a99bd1` | Their outline. |
| `--source-append-hover` | `#c8bce8` | Their buttons on hover. |
| `--source-background` | `#f6f8fa` | The code body; dark under mdBook's `coal`, `navy` and `ayu` themes. |
| `--source-radius` | `1.2rem` | The corner radius. |

To change them for one book, override those properties in the book's own
stylesheet rather than editing `source.css`.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `assets/source.css` | The block styles and colours. |
| `assets/source.js` | Builds the headers. |

The copies in a book are not edited. When the skill's files change, copy them
over again.
