---
name: mdbook-steps
description: Add, write and edit numbered steps in an mdBook — "### 1." headings, or "### S1." and "### C1." with a letter prefix, in any section of a page, each rendered as its own card with the step heading as a title bar. Use when adding step cards to a book, writing or editing a page with numbered steps or any ordered sequence, or when a book's numbered steps should render as cards.
---

# mdBook step cards

This skill turns numbered steps into cards. Each `### 1.` step, in any section
of a page, renders as a card with a coloured left edge, its heading drawn as a
title bar, and everything up to the next step inside it. Every step gets the
same card.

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

## Write steps

````markdown
## Procedure

### 1. Create the bucket

What this step does, and why it happens here.

### 2. Continue

[Next page](next-page.md)
````

- Use steps for anything the reader does or reads in order, in whatever
  section it sits: a procedure, a setup, a cleanup, an order to work through.
- Each step is a `###` heading whose text starts with a number and a full
  stop: `### 1. Title`.
- The number may follow one capital letter, such as `### S1.` for setup steps
  and `### C1.` for cleanup steps, to keep two numbered sequences on one page
  apart, in what the reader calls them and in their links.
- A `###` heading that does not start that way is not a step; it stays inside
  the card of the step before it.
- Anything between a section heading and its first step stays outside the
  cards. Use it to give the reader the context they need before the steps:
  what the section does, why, and anything that applies to every step.
- `####` and smaller headings stay inside the step's card.
- A step ends at the next step, or at the next `#` or `##` heading.

A page with several numbered sequences:

````markdown
## Setup

### S1. Record whether the service is running

What this step records, and why.

## Procedure

### 1. Start the service

What this step does.

## Cleanup

### C1. Stop the service if it was stopped before

What this step restores.
````

## Check a page

Open every page you change in the built book, and check that:

- each numbered step, in every section, is its own card, with its
  heading as the title bar;
- nothing that belongs to a step sits outside its card; and
- nothing after a section's last step, such as the following `##` section,
  sits inside its card.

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
