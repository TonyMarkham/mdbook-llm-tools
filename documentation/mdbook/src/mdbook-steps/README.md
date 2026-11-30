# The mdbook-steps Skill

## Purpose

`mdbook-steps` is a Claude Code skill for step-by-step procedures in mdBook.
Each numbered `### 1.` step, in any section of a page, renders as its own
card, with a coloured left edge and the step heading drawn as a title bar. A
step may have a letter before its number, such as `### S1.` or `### C1.`, to
keep two numbered sequences on one page apart. Every step gets the same card.

The procedure below sets the skill up in a book by hand, and is itself drawn
with step cards. To have Claude Code do it instead, ask in plain words, for
example "add step cards to `docs/mdbook`".

## Procedure

> [!NOTE]
>
> These commands run from the root of the repository the skills were installed
> into, and assume the book is in `docs/mdbook`. If yours is elsewhere, change
> `book=` in each block before running it.

### 1. Copy The Files

Put the skill's CSS and JavaScript in the book's `assets/` directory, next to
its `book.toml`.

```bash shell-linux
(
  set -eu

  fail() {
    printf '%sFAIL: copy the step-card files: %s%s\n' \
      "${C_RED:-}" "$1" "${C_RESET:-}" >&2
    exit 1
  }

  book=docs/mdbook
  skill=.claude/skills/mdbook-steps

  test -f "$book/book.toml" ||
    fail "$book/book.toml does not exist; set book= to the directory holding book.toml."
  test -f "$skill/assets/steps.css" && test -f "$skill/assets/steps.js" ||
    fail "$skill/assets/ is missing steps.css or steps.js; rerun install.sh."

  mkdir -p "$book/assets" ||
    fail "could not create $book/assets; check its permissions."
  cp "$skill/assets/steps.css" "$skill/assets/steps.js" "$book/assets/" ||
    fail "could not copy the files into $book/assets; check its permissions."

  printf '%sPASS: copied steps.css and steps.js to %s/assets/.%s\n' \
    "${C_GREEN:-}" "$book" "${C_RESET:-}"
)
```

```zsh shell-macos
(
  set -eu

  fail() {
    printf '%sFAIL: copy the step-card files: %s%s\n' \
      "${C_RED:-}" "$1" "${C_RESET:-}" >&2
    exit 1
  }

  book=docs/mdbook
  skill=.claude/skills/mdbook-steps

  test -f "$book/book.toml" ||
    fail "$book/book.toml does not exist; set book= to the directory holding book.toml."
  test -f "$skill/assets/steps.css" && test -f "$skill/assets/steps.js" ||
    fail "$skill/assets/ is missing steps.css or steps.js; rerun install.sh."

  mkdir -p "$book/assets" ||
    fail "could not create $book/assets; check its permissions."
  cp "$skill/assets/steps.css" "$skill/assets/steps.js" "$book/assets/" ||
    fail "could not copy the files into $book/assets; check its permissions."

  printf '%sPASS: copied steps.css and steps.js to %s/assets/.%s\n' \
    "${C_GREEN:-}" "$book" "${C_RESET:-}"
)
```

```text expected-result
PASS: copied steps.css and steps.js to docs/mdbook/assets/.
```

### 2. Add Them To book.toml

Add the two files to `[output.html]` in the book's `book.toml`. Keep every
entry already in those lists; the order among them does not matter.

```toml source
[output.html]
additional-css = ["assets/steps.css"]
additional-js = ["assets/steps.js"]
```

### 3. Build The Book

Check that `book.toml` lists both files, then build.

```bash shell-linux
(
  set -eu

  fail() {
    printf '%sFAIL: build the book with step cards: %s%s\n' \
      "${C_RED:-}" "$1" "${C_RESET:-}" >&2
    exit 1
  }

  book=docs/mdbook

  grep -q '"assets/steps.css"' "$book/book.toml" ||
    fail "$book/book.toml does not list assets/steps.css in additional-css; see step 2."
  grep -q '"assets/steps.js"' "$book/book.toml" ||
    fail "$book/book.toml does not list assets/steps.js in additional-js; see step 2."

  mdbook build "$book" ||
    fail "mdbook build exited non-zero; read the error printed above."

  printf '%sPASS: built %s with step cards.%s\n' \
    "${C_GREEN:-}" "$book" "${C_RESET:-}"
)
```

```zsh shell-macos
(
  set -eu

  fail() {
    printf '%sFAIL: build the book with step cards: %s%s\n' \
      "${C_RED:-}" "$1" "${C_RESET:-}" >&2
    exit 1
  }

  book=docs/mdbook

  grep -q '"assets/steps.css"' "$book/book.toml" ||
    fail "$book/book.toml does not list assets/steps.css in additional-css; see step 2."
  grep -q '"assets/steps.js"' "$book/book.toml" ||
    fail "$book/book.toml does not list assets/steps.js in additional-js; see step 2."

  mdbook build "$book" ||
    fail "mdbook build exited non-zero; read the error printed above."

  printf '%sPASS: built %s with step cards.%s\n' \
    "${C_GREEN:-}" "$book" "${C_RESET:-}"
)
```

> [!NOTE]
>
> This was captured from mdBook 0.5.4. The path in the last `INFO` line is
> your own.

```text expected-result
 INFO Book building has started
 INFO Running the html backend
 INFO HTML book written to `/home/user/project/docs/mdbook/book`
PASS: built docs/mdbook with step cards.
```

### 4. Check The Cards

Serve the book and open it in your browser.

> [!NOTE]
>
> The server keeps running. Stop it with Ctrl+C when you have finished
> checking the cards.

```bash shell-linux
mdbook serve docs/mdbook --open
```

```zsh shell-macos
mdbook serve docs/mdbook --open
```

> [!NOTE]
>
> If `book.toml` has `[output.html.print] enable = true`, also check the print
> page. Open it with the printer icon in the menu bar, and close the print
> dialog it opens. At every chapter boundary, the next chapter's title must sit
> outside the last card of the chapter before it.

> [!EXPECTED]
>
> On every page with a `## Procedure` section, each numbered step is its own
> card, like the steps on this page, and nothing after the procedure sits
> inside the last card.

## Writing Steps

````markdown source
## Procedure

### 1. Create the bucket

What this step does, and why it happens here.

### 2. Continue

[Next page](next-page.md)
````

- Steps can sit in any section of a page.
- Each step is a `###` heading whose text starts with a number and a full stop,
  optionally after one capital letter, such as `### S1.` or `### C1.`. A `###`
  heading without one stays inside the card of the step before it.
- Anything between a section heading and its first step, like the note at the
  top of the procedure above, stays outside the cards.
- `####` and smaller headings stay inside the step's card.
- A step ends at the next step, at the next `#` or `##` heading, and at the
  page break between chapters on the print page.

## Changing The Look

The cards are set by CSS properties in `steps.css`. To change them for one
book, override them in the book's own stylesheet rather than editing
`steps.css`.

| Property | Default | Sets |
| --- | --- | --- |
| `--step-card-accent` | `#ee0000` | The left edge of each card. |
| `--step-card-background` | mdBook's `--bg` | The card body. |
| `--step-card-border` | mdBook's `--table-border-color` | The card outline and the line under the title. |
| `--step-card-title-background` | mdBook's `--table-header-bg` | The title bar. |
| `--step-card-margin` | `3.2rem` | The space above and below each card. |
| `--step-card-padding` | `2.4rem` | The space inside each card. |
| `--step-card-title-padding` | `1.2rem` | The space above and below the title. |

The three colours that follow mdBook's variables keep the cards readable in
every mdBook theme, light or dark.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `assets/steps.css` | The card styles. |
| `assets/steps.js` | Wraps each step in a card. |

The copies in a book are not edited. When the skill's files change, copy them
over again.
