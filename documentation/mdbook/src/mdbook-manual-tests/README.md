# The mdbook-manual-tests Skill

## Purpose

`mdbook-manual-tests` is a Claude Code skill for manual test procedures: tests
a person runs by hand because running them changes the machine, such as
starting a service, writing keys into a home directory or changing a setting.
Claude writes the procedures, from the project's code and what you tell it, and
you run them, comparing what you see against the expected results.

It puts the tests in a Manual Testing section of an mdBook, split so that no
page gets long: a directory per feature, sub-directories grouping a feature's
tests where that makes sense, and a page per test. Each test is
written once, rather than once for Linux, once for macOS and once for Windows.
Every command is an OS shell block, so you always see which platforms it is
for: one `shell-all` block when it is the same on all three, and one block per
OS when it is not.

To use it, ask in plain words, for example "write manual tests for the key
generation feature into `docs/mdbook`".

## What It Builds

```text
src/
  SUMMARY.md
  manual-testing/
    README.md                 the testing summary for the whole section
    00-before-you-start/
      README.md               the table of contents of Before You Start
      00-before-you-start.md  what every test needs, and the steps run first
    <nn>-<feature>/
      README.md               the testing summary for this feature
      <nn>-<test>.md          one page per test
      <nn>-<group>/           a group of related tests, at any depth
        README.md             the testing summary for this group
        <nn>-<test>.md
    common/
      README.md               the table of contents of setup/ and teardown/
      setup/README.md         the table of contents of the setup docs
      setup/<theme>.md        a setup doc, linked from any test that needs it
      teardown/README.md      the table of contents of the teardown docs
      teardown/<theme>.md     the teardown doc that undoes it
```

Every test page has the same shape:

| Part | What it holds |
| --- | --- |
| `[!PURPOSE]` | One sentence naming the one behaviour under test. |
| `[!SETUP]` | A link to one setup doc, or a line saying no setup is needed. |
| `### 1.`, `### 2.` … | The test's steps, each opening with a `[!WHY]` saying why it is done, then its commands and expected results. |
| `[!TEARDOWN]` | A link to one teardown doc, or a line saying no teardown is needed. |
| `[!NEXT]` | A link to the page after it. |

- Every feature, group and test is numbered in run order, in its name and its
  title, such as `02-service/01-disable-the-service.md` titled
  `01. Disable The Service`, so you can always see where you are.
- Setup and teardown steps live only in the docs in `common/`, never on a test
  page. A Setup or Teardown link opens its doc in a dialog over the test page,
  when the book is served over HTTP.
- Each test is written once, rather than once per platform. Every command is
  an OS shell block, so you always see which platforms it is for.
- Commands that need administrator rights or `sudo` sit, with their results,
  inside an `[!ELEVATED]` box.
- Every sentence in a callout is its own line, so nothing reads as a wall of
  text.
- Anything that qualifies a command or a result sits in a callout before it.
- The section and feature `README.md` pages summarise the testing in tables,
  and every page but the setup and teardown docs ends with a `[!NEXT]` card,
  so following Next from the section `README.md` takes you through every test
  in order.
- When Claude rewrites or reorganises existing pages, it keeps everything you
  use on them, such as output you captured, and checks its diff for anything
  it lost.

The full rules are in the skill's `reference/conventions.md`.

The book itself comes from the [mdbook-base](../mdbook-base/README.md) skill,
which creates it, or brings an existing one up to its settings, before the
section is added. Among them, page headings such as each test's numbered steps
stay out of the sidebar, the feature sections fold, and links to a `README.md`
work in the built book.

A test page uses blocks from five other skills, which the skill sets up in the
book if it does not have them yet:

| Skill | Used for |
| --- | --- |
| [mdbook-steps](../mdbook-steps/README.md) | The numbered steps, and the Purpose, Setup, Teardown and Next cards. |
| [mdbook-callouts](../mdbook-callouts/README.md) | The `[!WHY]` of every step, `[!ELEVATED]` around elevated commands, and every other callout. |
| [mdbook-os-shells](../mdbook-os-shells/README.md) | Every command: one `shell-all` block when it is the same on Linux, macOS and Windows, one block per OS otherwise. |
| [mdbook-expected](../mdbook-expected/README.md) | The expected result of each step. |
| [mdbook-source](../mdbook-source/README.md) | Files and configuration the tester writes by hand. |

## What Claude Does And Does Not Do

- It reads the project's code and proposes the features and tests, and writes
  nothing until you agree to the list.
- It never runs a test, a setup doc or a teardown doc. Those change the
  machine, so you run them.
- Because it does not run them, the expected output it writes is worked out
  from the code, and each such block is marked unverified, with a red dashed
  border that marches around it and a note in its header.
- Capturing the real output is part of testing. When a step with a marching
  border did what it should, replace the block's contents with exactly what
  the run printed and remove `__unverified__` from its fence, or tell
  Claude the output and it does that. When the step failed, report the
  failure and leave the block alone.
- When the code does not settle what a step should show, it asks you rather
  than guessing.

## Files In The Skill

| Path | Contents |
| --- | --- |
| `SKILL.md` | The instructions Claude Code loads. |
| `reference/conventions.md` | The layout, page structure and writing rules. |
