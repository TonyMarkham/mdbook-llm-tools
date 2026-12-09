# The mdbook-steps Skill

## Purpose

`mdbook-steps` is a Claude Code skill for step-by-step procedures in mdBook.
Each numbered `### 1.` step, in any section of a page, renders as its own
card, with rounded corners, a wide coloured left edge and a 1px outline in the
same colour, the step heading in a title bar of that colour, and a body in a
pale tint of it. A chevron at
the left of the title bar collapses and expands the card. A step may have a
letter before its number, such as `### S1.` or `### C1.`, to keep two numbered
sequences on one page apart. Every step gets the same card. A `### 1.1.`
sub-step is a smaller card of the same kind inside its step's card. Each step
and sub-step sits between `<!-- BEGIN:<id> -->` and `<!-- END:<id> -->`
markers, which say exactly where its card starts and ends.

`[!PURPOSE]`, `[!SETUP]`, `[!TEARDOWN]` and `[!NEXT]` callouts render as cards
of the same kind, each in its own colour. A link in a Setup or Teardown card
opens its page in a dialog over the current one, so the reader never leaves
the page.

The procedure below sets the skill up in a book by hand, and is itself drawn
with step cards. To have Claude Code do it instead, ask in plain words, for
example "add step cards to `docs/mdbook`".

## Procedure

> [!NOTE]
>
> These commands run from the root of the repository the skills were installed
> into, and assume the book is in `docs/mdbook`. If yours is elsewhere, change
> `book=` in each block before running it.

<!-- BEGIN:copy-the-files -->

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

<!-- END:copy-the-files -->

<!-- BEGIN:add-them-to-book-toml -->

### 2. Add Them To book.toml

Add the two files to `[output.html]` in the book's `book.toml`. Keep every
entry already in those lists; the order among them does not matter.

```toml source
[output.html]
additional-css = ["assets/steps.css"]
additional-js = ["assets/steps.js"]
```

<!-- END:add-them-to-book-toml -->

<!-- BEGIN:build-the-book -->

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

<!-- END:build-the-book -->

<!-- BEGIN:check-the-cards -->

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

> [!EXPECTED]
>
> On every page with a `## Procedure` section, each numbered step is its own
> card, like the steps on this page, and nothing after the procedure sits
> inside the last card.

<!-- END:check-the-cards -->

## Writing Steps

````markdown source
## Procedure

<!-- BEGIN:create-the-bucket -->

### 1. Create the bucket

What this step does, and why it happens here.

<!-- END:create-the-bucket -->

<!-- BEGIN:continue -->

### 2. Continue

[Next page](next-page.md)

<!-- END:continue -->
````

- Steps can sit in any section of a page.
- Each step is a `###` heading whose text starts with a number and a full stop,
  optionally after one capital letter, such as `### S1.` or `### C1.`. A `###`
  heading without one is not a step, and stays inside the card it sits in.
- Each step sits between a `BEGIN` and an `END` marker with the same id, and
  its heading is the first thing after `BEGIN`. The card holds everything
  between the two markers.
- The id is the step's title as a slug, such as `create-the-bucket`, without
  its number, so renumbering steps changes only their headings.
- Each marker is on a line of its own, with a blank line before and after it,
  and never inside a list or a blockquote.
- Anything outside the markers, like the note at the top of the procedure
  above, stays outside the cards.
- `####` and smaller headings stay inside the card they sit in.

## Writing Sub-Steps

````markdown source
<!-- BEGIN:configure-the-service -->

### 1. Configure the service

What the step does as a whole, and why.

<!-- BEGIN:write-the-config-file -->

### 1.1. Write the config file

What this sub-step does.

<!-- END:write-the-config-file -->

<!-- BEGIN:reload-the-service -->

### 1.2. Reload the service

What this sub-step does.

<!-- END:reload-the-service -->

What to check once both sub-steps are done.

<!-- END:configure-the-service -->
````

- A sub-step is a `###` heading, like its step, numbered with its step's
  number, a full stop and its own number: `### 1.1.`, or `### S1.1.` under
  `### S1.`.
- Its markers sit inside its step's markers.
- Anything after a sub-step's `END` marker is back in the step's own card.
- Sub-steps go one level deep.

## Pages Without Markers

Pages written before markers existed still render: each step card holds its
heading and everything after it, up to the next step, the next `#` or `##`
heading, or a Purpose, Setup, Teardown or Next card. Such a page has no
sub-steps. A page with any marker uses markers for all its steps, so add them
to every step of a page when you edit it.

A marker that is unmatched, unclosed, used twice or not followed by a step
heading is reported in the browser's console, as a line starting
`Step cards:`.

## Purpose, Setup, Teardown And Next Cards

````markdown source
> [!PURPOSE]
>
> `example disable` stops the service from starting at boot, but leaves it running.

> [!SETUP]
>
> [Service](../common/setup/service.md)

<!-- BEGIN:disable-the-service -->

### 1. Disable the service

...

<!-- END:disable-the-service -->

> [!TEARDOWN]
>
> [Service](../common/teardown/service.md)

> [!NEXT]
>
> [Enable The Service](enable-the-service.md)
````

| Callout | Title | Colour |
| --- | --- | --- |
| `[!PURPOSE]` | Purpose | Olive |
| `[!SETUP]` | Setup | Teal |
| `[!TEARDOWN]` | Teardown | Magenta |
| `[!NEXT]` | Next | Indigo |

- Only a callout at the top level of a page becomes a card.
- A step card ends at a Purpose, Setup, Teardown or Next card, so a card after
  the last step is never drawn inside it.
- A link in a Setup or Teardown card opens its page in a dialog, without
  mdBook's sidebar and menu bar. The dialog closes with its ✕ button, Escape
  or a click outside it. A link in a Next card navigates as usual.
- The dialog needs the book served over HTTP, such as with `mdbook serve` or on
  a web server. Opened straight from disk, the link navigates as usual.
- The pages the cards link to are ordinary pages of the book, so they are also
  in the sidebar and mdBook's previous and next navigation.

## Changing The Look

The cards are set by CSS properties in `steps.css`. To change them for one
book, override them in the book's own stylesheet rather than editing
`steps.css`.

| Property | Default | Sets |
| --- | --- | --- |
| `--step-card-accent` | `#5a6b82` | A step card's title bar, left edge and outline. |
| `--step-card-purpose-accent` | `#5f6f1a` | The same, for a Purpose card. |
| `--step-card-setup-accent` | `#0f8b8d` | The same, for a Setup card. |
| `--step-card-teardown-accent` | `#b0287a` | The same, for a Teardown card. |
| `--step-card-next-accent` | `#3f51b5` | The same, for a Next card. |
| `--step-card-title-text` | `#ffffff` | The title bar's text and chevron. |
| `--step-card-background` | mdBook's `--bg` | The page background each card body's tint is mixed into. |
| `--step-card-tint` | `12%` | How much of the card's colour is mixed into its body. |
| `--step-card-edge` | `10px` | The width of the left edge. |
| `--step-card-radius` | `1.2rem` | The corner radius of the cards and the dialog. |
| `--step-card-margin` | `3.2rem` | The space above and below each card. |
| `--step-card-padding` | `2.4rem` | The space inside each card. |
| `--step-card-title-padding` | `1.2rem` | The space above and below the title. |
| `--step-card-sub-margin` | `2.4rem` | The space above and below each sub-step card. |
| `--step-card-sub-padding` | `1.6rem` | The space inside each sub-step card. |
| `--step-card-sub-title-size` | `1em` | The size of a sub-step's title. |

Each card's body is a pale tint of its title bar's colour, mixed into mdBook's
`--bg`, so it stays readable in every mdBook theme, light or dark.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `assets/steps.css` | The card and dialog styles. |
| `assets/steps.js` | Wraps each step and sub-step in a card, builds the Purpose, Setup, Teardown and Next cards, the chevrons and the dialog. |

The copies in a book are not edited. When the skill's files change, copy them
over again.
