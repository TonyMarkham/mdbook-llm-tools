# The mdbook-base Skill

## Purpose

`mdbook-base` is a Claude Code skill that creates an mdBook, or brings an
existing one up to the settings every book here uses, whatever its pages are
about. [mdbook-runbooks](../mdbook-runbooks/README.md) and
[mdbook-manual-tests](../mdbook-manual-tests/README.md) set their book up with
it before adding their own settings.

To use it, ask in plain words, for example "create an mdBook in `docs/mdbook`"
or "give `docs/mdbook` the base settings".

## What It Gives A Book

| Setting | Effect |
| --- | --- |
| `[build] create-missing = false` | A `SUMMARY.md` entry with no file fails the build, instead of creating an empty page. |
| `[build] use-default-preprocessors = false` and `[preprocessor.links]` | Each `README.md` is published as `README.html`, so a link to a `README.md` works in the built book. |
| `admonitions = true` | `> [!NOTE]`, `> [!WARNING]` and the other callouts render as boxes. |
| `smart-punctuation = true` | Straight quotes and dashes in prose become typographic ones. Code is untouched. |
| `definition-lists = true` | Definition lists render. |
| `no-section-label = true` | No "1.2." numbers in the sidebar. |
| `sidebar-header-nav = false` | The sidebar lists pages only, not the headings inside them. |
| `[output.html.fold]` | Sidebar sections fold, and start folded except the one holding the current page. |
| `[output.html.print] enable = false` | No print page and no printer icon. mdBook's print page starts printing as soon as it opens. |
| `assets/layout.css` | The wide layout described below. |

The settings are in the skill's `assets/book.toml`:

```toml source path=assets/book.toml
# Settings every book gets from the mdbook-base skill. The title is the
# book's own; mdbook init writes it.
[book]
language = "en"
src = "src"

[build]
build-dir = "book"
# A SUMMARY.md entry with no matching file fails the build instead of
# silently creating an empty page.
create-missing = false
# mdBook's index preprocessor publishes each README.md as index.html, but
# leaves a link to a README.md pointing at README.html, which then does not
# exist. Turning the default preprocessors off, and the links preprocessor
# back on below, publishes README.md as README.html, so the link works.
use-default-preprocessors = false

[preprocessor.links]

[output.html]
smart-punctuation = true
definition-lists = true
admonitions = true
additional-css = ["assets/layout.css"]
# No "1.2." section numbers in the sidebar.
no-section-label = true
# The sidebar lists pages only, not the headings inside them.
sidebar-header-nav = false

[output.html.fold]
enable = true
level = 0

# No print page: opening it starts printing straight away.
[output.html.print]
enable = false
```

## Creating Or Updating A Book

For a new book, Claude Code runs `mdbook init` with flags that keep it from
prompting, then merges in the settings above, keeping the title:

```bash shell-all
mdbook init docs/mdbook --title "My Book" --ignore none
```

For an existing book, it adds only the settings the book is missing and shows
you the diff first. It never changes a value the book already sets, such as
its `src`, without asking.

In both cases it copies `layout.css` into the book's `assets/` directory, runs
`mdbook build`, and proposes ignoring the build output, `book/`, in
`.gitignore`.

## Links To A README.md

mdBook's default index preprocessor publishes each `README.md` as
`index.html`, but leaves every link to a `README.md` pointing at
`README.html`, which does not exist. The base settings turn the default
preprocessors off, and the links preprocessor, which handles `{{#include}}`,
back on, so each `README.md` is published as `README.html` and every link to
one works: in the built book, on GitHub, and opened straight from disk.

The cost is that a summary page's address ends in `README.html`, such as
`manual-testing/config-file/README.html`, instead of the directory,
`manual-testing/config-file/`. A link to the directory no longer opens it.
Before adding the setting to an existing book, Claude Code tells you this and
lists the book's links to a directory, and adds it only once you agree.

## The Layout

`layout.css` sets three mdBook CSS properties:

| Property | Default | Sets |
| --- | --- | --- |
| `--content-max-width` | `115rem` | The widest the text column gets. mdBook's own default is `75rem`. |
| `--sidebar-target-width` | `500px` | The sidebar's width. |
| `--page-padding` | `3rem`, or `1.6rem` on a screen narrower than 60rem | The space around the content. |

To change them for one book, override them in the book's own stylesheet rather
than editing `layout.css`.

> [!NOTE]
>
> The layout used to be part of the runbook theme's `runbook.css`. A runbook
> book updated from an older copy of the theme loses it until mdbook-base is
> set up in it.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `assets/book.toml` | The base settings. |
| `assets/layout.css` | The wide layout. |

The copy of `layout.css` in a book is not edited. When the skill's file
changes, copy it over again.
