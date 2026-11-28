---
name: mdbook-steps
description: Add, write and edit step-by-step procedures in an mdBook — numbered "### N." steps under a "## Procedure" heading, each rendered as its own card with the step heading as a title bar. Use when adding step cards to a book, writing or editing a page with a Procedure section, or when a book's numbered steps should render as cards.
---

# mdBook step cards

This skill turns the numbered steps of a procedure into cards. Each
`### N.` step under a `## Procedure` heading renders as a card with a coloured
left edge, its heading drawn as a title bar, and everything up to the next
step inside it.

Files in this skill, relative to this `SKILL.md`:

- `assets/steps.js` — wraps each step in a `<section class="step-card">`.
- `assets/steps.css` — draws the cards.

## Set up a book

Confirm with the user which book to change before changing anything.

1. Copy `assets/steps.css` and `assets/steps.js` into the book's `assets/`
   directory, next to its `book.toml`.
2. Add the CSS and JavaScript to `book.toml`, keeping every entry already there:

   ```toml
   [output.html]
   additional-css = ["assets/steps.css"]
   additional-js = ["assets/steps.js"]
   ```

   The order among other entries does not matter.
3. Run `mdbook build <book>`. It must exit 0.

A book that uses the mdbook-runbooks theme needs this skill for its step cards;
the runbook theme does not draw them itself.

## Write a procedure

````markdown
## Procedure

### 1. Create the bucket

What this step does, and why it happens here.

### 2. Continue

[Next page](next-page.md)
````

- The section heading is exactly `## Procedure`, in any letter case. Steps
  under any other `##` heading are not carded.
- Each step is a `###` heading whose text starts with a number and a full stop:
  `### 1. Title`. A `###` heading without one is not a step; it stays inside
  the card of the step before it.
- Anything between `## Procedure` and its first numbered step stays outside the
  cards. Use it only for a sentence that applies to every step.
- `####` and smaller headings stay inside the step's card.
- The procedure ends at the next `#` or `##` heading.

## Check a page

Open every page you change in the built book, and check that:

- each numbered step is its own card, with its heading as the title bar;
- nothing that belongs to a step sits outside its card; and
- nothing after the procedure, such as a following `##` section, sits inside
  the last card.

If the book has `[output.html.print] enable = true`, also check the chapter
boundaries in `print.html`: the next chapter's title must never sit inside the
last card of the chapter before it.

## Change the look

The cards are set by CSS properties in `steps.css`:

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
every mdBook theme. To change any of them for one book, override the property in
the book's own stylesheet rather than editing `steps.css`, so a later update of
the skill's files does not lose the change.

## Update a book

The CSS and JavaScript in a book are copies. When this skill's versions change,
copy them over again and rebuild. Never edit the copies in a book.
