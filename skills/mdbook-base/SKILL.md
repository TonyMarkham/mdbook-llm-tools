---
name: mdbook-base
description: Create an mdBook, or bring an existing one up to the base settings every book here uses — create-missing = false, admonitions, smart punctuation, no section numbers, page headings kept out of the sidebar, folding sidebar sections, the print page, and a wide layout from assets/layout.css. Use when creating a new mdBook, when another mdbook skill needs a book set up first, or when changing a book's general book.toml settings or page width.
---

# mdBook base

This skill creates an mdBook and gives it the settings every book here uses,
whatever its pages are about. Other skills build on it: mdbook-runbooks and
mdbook-manual-tests set a book up with this skill before adding their own
settings.

Files in this skill, relative to this `SKILL.md`:

- `assets/book.toml` — the base settings.
- `assets/layout.css` — the wide layout: a wider text column, a wider sidebar
  and more space around the content.

## What the settings do

| Setting | Effect |
| --- | --- |
| `[build] create-missing = false` | A `SUMMARY.md` entry with no file fails the build, instead of creating an empty page. |
| `admonitions = true` | `> [!NOTE]`, `> [!WARNING]` and the other callouts render as boxes. |
| `smart-punctuation = true` | Straight quotes and dashes in prose become typographic ones. Code is untouched. |
| `definition-lists = true` | Definition lists render. |
| `no-section-label = true` | No "1.2." numbers in the sidebar. |
| `sidebar-header-nav = false` | The sidebar lists pages only, not the headings inside them. |
| `[output.html.fold]` | Sidebar sections fold, and start folded except the one holding the current page. |
| `[output.html.print]` | The print page, with a page break between chapters. |
| `assets/layout.css` | A text column up to 115rem wide (mdBook's default is 75rem), a 500px sidebar and 3rem of padding. |

## Create a book

Confirm with the user where the book goes and its title before creating
anything.

1. Run `mdbook init <dir> --title "<title>" --ignore none`. Both flags keep it
   from prompting.
2. Merge `assets/book.toml` into the `book.toml` it wrote, keeping its `title`
   and any `authors`.
3. Copy `assets/layout.css` into the book's `assets/` directory, next to its
   `book.toml`.
4. Run `mdbook build <dir>`. It must exit 0.
5. Propose ignoring the build output, `<dir>/book/`, in the repository's
   `.gitignore`. Change it only once the user agrees.

## Set up an existing book

1. Compare the book's `book.toml` with `assets/book.toml`. Add each setting it
   is missing, and add `assets/layout.css` to `additional-css`, keeping every
   entry already there.
2. Never change a value the book already sets, such as its `src` or
   `build-dir`, without asking: tell the user which values differ from the
   base and what the base value would do.
3. Show the user the diff before writing it.
4. Copy `assets/layout.css` into the book's `assets/` directory.
5. Run `mdbook build <book>`. It must exit 0.

If the book uses the mdbook-runbooks theme and was set up before this skill
existed, its old `runbook.css` set the layout itself. Updating `runbook.css`
to the current version removes that, so set this skill up in the same change.

## Change the layout

The layout is set by three CSS properties in `layout.css`:

| Property | Default | Sets |
| --- | --- | --- |
| `--content-max-width` | `115rem` | The widest the text column gets. |
| `--sidebar-target-width` | `500px` | The sidebar's width. |
| `--page-padding` | `3rem`, or `1.6rem` on a screen narrower than 60rem | The space around the content. |

To change them for one book, override them in the book's own stylesheet rather
than editing `layout.css`, so a later update of the skill's files does not
lose the change.

## Update a book

`layout.css` in a book is a copy. When this skill's version changes, copy it
over again and rebuild. Never edit the copy in a book.
