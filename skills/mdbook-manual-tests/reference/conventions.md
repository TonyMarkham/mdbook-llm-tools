# Manual testing conventions

These conventions apply to every page under `src/manual-testing/` in a book.
The mdbook-manual-tests skill writes pages that follow them, and the
mdbook-manual-tests-checker agent reviews pages against them. Both read this
file, so a rule lives here and nowhere else.

The examples below follow one made-up project throughout: a command-line tool
that writes a configuration file and runs a background service.

## What a manual test is

A manual test is a procedure a person runs by hand, comparing what they see
against an expected result. It exists because the behaviour cannot easily be
tested automatically, usually because testing it changes the machine: a
service is started or stopped, a file in the user's home directory is written,
a setting is changed.

Each test checks one behaviour. A test passes when every expected result in it
matches what the tester sees.

## The order the tester works in

A tester works through the section from its first page to its last, and
through each page from top to bottom. Everything in the section is written in
that order, and every rule below that orders things follows from it:

- The pages are read in `SUMMARY.md` order. Every page ends with a Next step
  linking to the page after it, as [Next](#next) describes, so the tester can
  always get from one page to the next.
- On every page, what the tester must read or do first comes before anything
  that sends them on. Prerequisites come before the tables and steps that link
  to the tests, Setup comes before the Procedure, and Cleanup comes before
  Next.
- Within a step, what changes whether the tester runs a command goes above
  it, and what they should see goes below it.
- Any prose that qualifies a command or a result goes before its block, in an
  admonition, never after it. The tester reads past a block only once they
  have run or compared it.

## Layout

The manual testing section is one directory, `src/manual-testing/`, holding a
directory per feature, and a page per test in each feature directory. A
feature can group its tests in sub-directories:

```text
src/
  SUMMARY.md
  manual-testing/
    README.md                 the summary of all the manual testing
    <feature>/
      README.md               the summary of this feature's tests
      <test>.md               one page per test
      <group>/                a group of related tests
        README.md             the summary of this group's tests
        <test>.md
```

- Every feature has its own directory, even if it has only one test.
- A feature can have as many sub-directories as make sense, at any depth, each
  grouping related tests. A group directory follows the same rules as a
  feature directory, and has its own `README.md`.
- There are no test pages directly in `manual-testing/`.
- Directory and file names are lowercase words joined by hyphens, such as
  `config-file/create-default-config.md`.
- A feature is a unit of behaviour as the project's users see it, not a module
  in the code.

## SUMMARY.md

The section is listed in `src/SUMMARY.md` exactly as the directories are laid
out, with each feature nested under the section, and each group and test
under the directory holding it:

```markdown
- [Manual Testing](manual-testing/README.md)
  - [Config File](manual-testing/config-file/README.md)
    - [Create The Default Config](manual-testing/config-file/create-default-config.md)
    - [Keep An Existing Config](manual-testing/config-file/keep-existing-config.md)
  - [Background Service](manual-testing/background-service/README.md)
    - [Set The Service Startup Type](manual-testing/background-service/service-startup-type.md)
    - [Start At Login](manual-testing/background-service/start-at-login.md)
```

- Every page in `manual-testing/` is listed, and every listed page exists.
- Features are listed in the order the section `README.md` says to test them,
  and the tests and groups in a directory in the order its `README.md` says to
  run them.
- This order, read from top to bottom, is the order the tester works through
  the pages in, and the order the Next steps follow.
- The link text of an entry is the page's `#` title.
- `SUMMARY.md` lists each summary page by its file, `README.md`, as the pages
  themselves link to it; see [Links](#links).
- The section may sit at the top level of `SUMMARY.md` or nested under another
  entry, but its feature, group and test entries are always nested beneath it
  as above.

## Platforms

The section `README.md` names the platforms the project is tested on. They are
operating systems, written as Linux, macOS and Windows, and may be just one of
them.

A test is written once. Platforms are never handled by repeating a page, a
section or a whole procedure once per platform, and only what really differs
between platforms is written per platform.

Every command is an mdbook-os-shells block, following that skill's
`SKILL.md`, so the tester always sees which platforms a command is for:

- A command that is exactly the same on Linux, macOS and Windows, such as the
  project's own command-line tool with the same arguments, is one `shell-all`
  block. Use it only when the test applies to all three platforms. Never
  repeat such a command in three OS blocks.
- Every other command gets one block per platform the test applies to,
  `shell-linux`, `shell-macos` and `shell-windows`, in the order Linux, macOS,
  Windows. That includes a command that is the same on two platforms and
  different on the third, such as Linux and macOS sharing one and Windows
  needing another: the shared command is repeated in an OS block for each
  platform that shares it. That is correct, not duplication: a block carries
  only one OS class, and `shell-all` would claim Windows too.
- A test that applies to only one or two platforms never uses `shell-all`,
  even when its commands are the same on those platforms.
- A `shell-all` command must behave the same, and print the same, in the
  default shell of every platform: bash on Linux, zsh on macOS, PowerShell on
  Windows. If it does not, for example because of a glob that zsh rejects when
  nothing matches, or a `$variable` PowerShell reads differently, it is not the
  same command: give it one block per platform, or rewrite it so it is.
- Expected results and files follow the same rule: one block when they are the
  same on every platform, one per platform only when they differ. A
  per-platform block that is not an OS shell block, such as an expected result
  or a source block, is introduced by a short line directly above it naming its
  platform, such as "On Windows:". OS shell blocks name their platform in their
  header and need no such line.

A test that applies to fewer than all of the section's platforms says which it
applies to and why, both on its own page and in the `README.md` of the
directory holding it.

## The section README.md

`manual-testing/README.md` summarises the testing, not the project or its
features. It has these sections, in this order:

````markdown
# Manual Testing

## Purpose

What this manual testing covers, and why it is done by hand rather than
automatically.

## Platforms

Linux, macOS and Windows.

## Before You Start

What every test needs: machines or virtual machines, accounts, privileges, how
to install the build under test, the warning that the tests change the
machine's state, and what to do with an expected result whose border marches.

## Features

| Feature | What its tests cover | Platforms |
| --- | --- | --- |
| [Config File](config-file/README.md) | Creating the default configuration file, and keeping one that already exists. | All |
| [Background Service](background-service/README.md) | Starting the service when the user logs in. | All; Set The Service Startup Type is Windows only, Start At Login is Linux and macOS only |

## Order

### 1. Config File

[Config File](config-file/README.md) comes first: the other features' tests need a
config file to exist.

### 2. Background Service

[Background Service](background-service/README.md) comes here because ...

## Next

### N1. Go on to Config File

Start with [Config File](config-file/README.md), the first feature.
````

- The Platforms section names the platforms, and nothing else.
- Before You Start is never left out: every test needs at least the build
  under test installed, and the warning that the tests change the machine. It
  comes before Features and Order, because the tester does it before any test.
  It follows the rules in [Prerequisites sections](#prerequisites-sections).
- Before You Start tells the tester what an expected result with a red
  marching border means and what to do with it, as
  [Expected results](#expected-results) says: when the step did what it
  should, replace the output with exactly what the run printed and remove
  `__reconstructed__` from the block's fence in the same edit, or report the
  output to Claude; when the step failed, report the failure and leave the
  block as it is.
- The Features table lists every feature directory, in test order, each
  linking to its `README.md`.
- Its Platforms column says `All` when every test in the feature applies to
  every platform. Otherwise it names the platforms the feature's tests cover
  between them, followed by each test that applies to fewer, as in the example:
  `All; <test> is <platforms> only`, or `Linux and macOS; <test> is Linux only`.
- The Order section is numbered steps, `### 1.` and on, one per feature in
  test order, following the mdbook-steps `SKILL.md`. Each step names the
  feature, links to its `README.md`, and says why it comes there: which
  features' tests depend on it.
- Next follows [Next](#next).

## A feature or group README.md

`<feature>/README.md` summarises the testing of one feature, not what the
feature is or how it works. The `README.md` of a group summarises the testing
of that group in the same way. Both have these sections, in this order:

````markdown
# Background Service

## Purpose

What this feature's tests check, as behaviours a user would recognise.

## Shared Prerequisites

What every test in this feature needs, beyond the section's Before You Start
and the Shared Prerequisites of each directory above it.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [Set The Service Startup Type](service-startup-type.md) | The service's startup type is Automatic after installing. | Windows only: only Windows services have a startup type. |
| [Start At Login](start-at-login.md) | The service is running after the user logs in. | Linux and macOS only: Windows starts the service through its startup type, which Set The Service Startup Type covers. |

## Order

### 1. Set The Service Startup Type

[Set The Service Startup Type](service-startup-type.md) comes first because ...

### 2. Start At Login

[Start At Login](start-at-login.md) comes here because ..., and any test before
it that it depends on.

## Next

### N1. Go on to Set The Service Startup Type

[Set The Service Startup Type](service-startup-type.md) is the first test in
this feature.
````

- Shared Prerequisites comes before Tests and Order, because the tester meets
  it before any test. Leave it out when there are none. It follows the rules in
  [Prerequisites sections](#prerequisites-sections).
- The Tests table lists every test page and every group directly in the
  directory, in run order. A group's row links to its `README.md`.
- Its Platforms column says `All`, or names the platforms the test applies to
  and, in a few words, why.
- The Order section is numbered steps, `### 1.` and on, one per test or group
  in run order, following the mdbook-steps `SKILL.md`. Each step names the
  test or group, links to it, and says why it comes there and which test or
  group before it it depends on.
- Next follows [Next](#next).

## Prerequisites sections

The section's Before You Start, a directory's Shared Prerequisites and a test
page's Prerequisites each say what the tester needs before going on.

- Each opens with a list of what is needed.
- Anything in it the tester has to run, such as installing the build under
  test or checking its version, is a numbered step after the list, `### P1.`,
  `### P2.` and on, following the mdbook-steps `SKILL.md`, so it is drawn as
  the same card as every other step. Each `P` step follows the same rules as a
  Setup step.
- Point to the section's Before You Start and to the Shared Prerequisites of
  each directory above the page that has them, rather than repeating them.

## A test page

Every test page has these sections, in this order. None is ever left out.

````markdown
# Keep An Existing Config

## Purpose

The one behaviour this test checks, and what a pass means.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [Create The Default Config](create-default-config.md) has passed.
- An ordinary user account. No elevated rights are needed.

## Setup

### S1. Record the current config file

One line saying what this step records.

(The command, and what its output should show.)

### S2. ...

## Procedure

### 1. Run the installer over the existing config

One line saying what this step does.

(One command block, or one block per platform where the command differs.)

(The expected result, directly below the command it belongs to.)

### 2. Check the config file is unchanged

...

## Cleanup

### C1. Put back the original config file

One line saying what this step restores.

### C2. ...

## Next

### N1. Go on to Background Service

[Background Service](../background-service/README.md) is the next feature.
````

### Purpose

States the one behaviour under test, as the user would see it, and what a pass
means. If it needs "and" to name two behaviours, it is two tests. Every
condition the pass depends on has an expected result in the Procedure.

### Platforms

Either `All.` or the platforms the test applies to, then `only.`, then the
reason, then a line sending testers on the other platforms on to Next:

```markdown
## Platforms

Windows only. Only Windows services have a startup type. Linux and macOS start
the service at login instead, which [Start At Login](start-at-login.md) covers.

On Linux and macOS, skip this test and go straight to [Next](#next).
```

The reason explains why the behaviour exists on only those platforms, and
points to the test that covers the equivalent behaviour elsewhere when there is
one. "Not supported" without a why is not a reason. The platforms named are
always among those in the section `README.md`.

### Prerequisites

A list of everything the tester needs before Setup: the build under test, the
tests that must have passed first (as links), accounts, network access, and the
privileges the test needs. Always say whether elevated rights (administrator,
root, sudo) are needed, and if they are, which steps need them. It follows the
rules in [Prerequisites sections](#prerequisites-sections).

### Setup

Setup records the state the test changes, so Cleanup can put it back, then
brings the machine to the state the test starts from. Record state before
changing anything, with commands whose output the tester keeps: for example
whether a service is running and how it starts, whether a file or directory
exists and its permissions, a copy of a file, or the value of a setting.

Setup is numbered steps, `### S1.`, `### S2.` and so on, following the
mdbook-steps `SKILL.md`, which draws them as the same cards as Procedure
steps. The `S` keeps them apart from Procedure and Cleanup steps, so "S2",
"step 2" and "C2" are never confused. Each Setup step follows the same rules
as a Procedure step below: one action, its commands and results following
[Platforms](#platforms) and [Expected results](#expected-results), an expected
result for what it shows, and its `[!CAUTION]` callout above its command.

- Setup never overwrites anything it cannot restore. When it moves a file
  aside, it stops with a message if a backup from an earlier run is already
  there, rather than replacing it.
- When the test changes nothing, Setup still has one step, so it is drawn and
  read like every other: `### S1. Nothing to record`, saying so and why, such
  as "This test only reads state, so there is nothing to record." It has no
  command.

### Procedure

The test itself, as `### N.` steps under `## Procedure`, following the
mdbook-steps `SKILL.md`.

- Each step does one action and shows what to look for.
- Every step whose action produces something the tester can observe has an
  expected result below the command or action it belongs to, with nothing
  between them but the admonitions qualifying the result and the line
  introducing it, using the
  mdbook-expected blocks: an `expected-result` code block for literal output,
  and an `[!EXPECTED]` callout for a result described in prose.
- Commands, expected results and files follow the rules in
  [Platforms](#platforms). A step that leaves out one of the test's platforms
  says why, where that platform's block would be, such as "On Windows there is
  nothing to do here, because…".
- No step uses an OS block for a platform outside the test's Platforms.
- Files and configuration the tester writes by hand use mdbook-source blocks.
- A step that needs elevated rights says so in a `[!CAUTION]` callout above
  its command, not after it.
- Any other prose that qualifies a command goes in an admonition above it:
  `[!WARNING]` for what to do when it fails, and `[!NOTE]` for anything else
  to know before running it.
- A step that is destructive or hard to undo opens with a `[!CAUTION]` callout
  above its command, saying what it changes and that Cleanup restores it.

### Cleanup

Cleanup restores everything Setup recorded, in the reverse order it was
changed, and ends with a way for the tester to confirm the machine is back as
it was, such as comparing against what Setup recorded.

Cleanup is numbered steps, `### C1.`, `### C2.` and so on, following the
mdbook-steps `SKILL.md`, which draws them as the same cards as Setup and
Procedure steps. Each Cleanup step follows the same rules as a Setup step.

- When Setup recorded nothing, Cleanup still has one step, so it is drawn and
  read like every other: `### C1. Nothing to restore`, saying that the test
  changed nothing. It has no command.
- Cleanup can be run after a failed or abandoned test, not only after a pass,
  and never destroys anything it cannot prove the test created. For example,
  it deletes a file the test wrote only when Setup's backup of the original is
  there to put back, or when Setup recorded that there was no original.

## Next

Every page in the section ends with `## Next`: the section `README.md`, each
feature and group `README.md`, and each test page, where it comes after
Cleanup, so the tester goes on only once the machine is restored. It is how
the tester gets from one page to the next, and it is never left out.

- It holds one step, `### N1. Go on to <title>`, following the mdbook-steps
  `SKILL.md`, where `<title>` is the `#` title of the next page. Below the
  heading, one line links to that page, with its title as the link text, and
  says what it is: the first feature, the first test in this feature, the next
  test, the next feature.
- The next page is the page after this one in `SUMMARY.md`: from the section
  `README.md`, the first feature's `README.md`; from a feature or group
  `README.md`, its first test or group; from a test, the next test or group in
  its directory, or, after the last one, the page after its directory.
- The last page in that order has `### N1. Finish` instead, saying that it is
  the last test and linking back to the section `README.md`.
- A test that applies to fewer of the section's platforms has its Next like
  every other, and its Platforms section sends testers on the other platforms
  straight to it.
- Whenever a page is added, removed, renamed or moved in `SUMMARY.md`, the
  Next of the page before it changes too, and so does the moved page's own, so
  that following Next from the section `README.md` still visits every page
  once, in `SUMMARY.md` order.

## Expected results

Claude writes test pages from the project's code and documentation and never
runs them, so expected output it writes is reconstructed rather than captured.

Each sentence about an expected result has a fixed place, so that the tester
always knows which block it is about, and a rewrite cannot move it onto
another block:

- A line saying which block comes next goes directly above that block, with
  nothing between them. That is the line naming a block's platform, such as
  "On Windows:", and the line naming which of several results a block is,
  such as "If S1 printed `backed-up`:".
- Any other prose about a block goes in an admonition above that line, never
  after the block: `[!NOTE]` for a value that varies or for illustrative
  output, and `[!WARNING]` for what to do when the result differs or the step
  fails. The tester reads past a block only once they have compared it.

Whether a block is reconstructed is marked on the block itself, so it cannot
end up on another block.

The rules for each:

- Every reconstructed `expected-result` block carries the `__reconstructed__`
  class after `expected-result`, as in
  ```` ```text expected-result __reconstructed__ ````. The mdbook-expected skill
  draws it with a red dashed border that marches around it and a header
  saying it is reconstructed from the source, not captured from a run, so no
  prose says so.
- Capturing the real output is part of testing. When a tester runs a step
  whose expected result has the marching border, and the step did what it
  should, they replace the block's contents with exactly what the run printed
  and remove the class, in the same edit. They may make the edit themselves
  or report the output to Claude, who makes it.
- The class is never removed alone: that leaves reconstructed output looking
  captured.
- Output from a run where the step failed is never captured. The tester
  reports the failure instead, and the block keeps its class.
- Captured output is never replaced with reconstructed output, nor given the
  class again.
- A block on an existing page that is followed by the sentence "This output is
  reconstructed from the source, not captured from a run." is given the
  `__reconstructed__` class, and the sentence is removed.
- A value that varies between runs or machines, such as a fingerprint, home
  directory, timestamp or process ID, is described in a `[!NOTE]` above the
  block rather than replaced with placeholder syntax.
- When a step can show one of several results depending on the machine, not
  on whether the test passes, each result has its own block, introduced by a
  line above it naming what the tester can see that tells them which applies:
  what an earlier step printed, or a state they can check. Every alternative
  has its own line above it; a line is never only below its block, nor shared
  by two blocks. Where the results also differ by platform, the line names
  both, such as "On Windows, if S1 printed `backed-up`:".
- An expected result is never vague. "It works" or "No errors" is not an
  expected result; name the output, file, permission or state to look for.

## Links

The tester reads the built book, not the Markdown, so every link must work
there. The mdbook-base settings publish each `README.md` as `README.html`, and
publish a link to a `README.md` as a link to that page. So:

- A link to a summary page names its `README.md`, everywhere it appears: in
  page text, a table, an Order step or a Next step. For example
  `config-file/README.md`, `../README.md` or
  `../../background-service/README.md`. An anchor follows the file name:
  `../README.md#before-you-start`.
- A link to a test page names its file, such as `start-at-login.md`.
- A link never names a directory alone, such as `config-file/` or `../`. The
  built book has no page there.
- An `#anchor` is the id mdBook gives the heading: lowercase, with spaces as
  hyphens and other punctuation dropped, such as `#before-you-start` or
  `#s1-record-the-current-config-file`.

These links work only with the mdbook-base settings
`use-default-preprocessors = false` and `[preprocessor.links]`. Without them,
mdBook publishes each `README.md` as `index.html` but still links to
`README.html`, and every link to a summary page is broken. A book without
them is set up with the mdbook-base skill first, which asks the user before
adding them; the links are not changed to work around it.

## Bringing existing pages up to these conventions

When existing pages are rewritten to follow these conventions, or reorganised,
the rewrite moves and reshapes what is there. It never loses what the tester
needs.

- Keep everything the tester uses unless a rule here says to remove it: every
  step, command, expected result, callout, file, link and Next step, every
  reason, such as why a step leaves out a platform, and every note that a
  result is unverified. If a rule here seems to require removing something the
  tester uses, ask the user rather than removing it.
- Something these conventions have no place for goes where the tester needs
  it, in the order they work in. When unsure where, ask the user.
- Move each sentence with the block or step it belongs to, in the place
  [Expected results](#expected-results) gives it. A sentence that qualifies a
  block from below it moves into an admonition above it.
  When blocks are reordered or rewritten, check each line above a block still
  names that block.
- Keep output the tester captured exactly as they reported it.
- Before reporting the rewrite done, compare each page with its version before
  the change, such as with `git diff`, and account for every line removed:
  each was either removed by a rule here, moved to where it now is, or removed
  with the user's agreement.

## Running tests

Claude never runs a test page, nor its Setup or Cleanup commands. Those
commands change the machine's state, and the tester runs them by hand.

## Writing style

- Write to the tester in the second person, in plain words.
- Name exact commands, paths, settings and output. Never "check the config";
  say which file and which line.
- In prose, every command, option, path, key and piece of output is in inline
  code. Outside code, the book's smart punctuation turns `--` into a dash and
  straight quotes into curly ones, so the tester would read, and copy,
  something different.
- Do not explain how the project implements a behaviour. A test page says what
  to do and what to see.
- Every command, option, path and output comes from the project's code or
  documentation, from the user, or is a standard operating-system command.
- Do not invent behaviour. If the code does not make a result clear, ask the
  user rather than guessing, and say in the page that a result is unverified
  until they answer.

## In a book that uses the mdbook-runbooks theme

A runbook book's pages also follow the mdbook-runbooks
`reference/authoring.md`. Where the two differ, these conventions decide for
pages under `src/manual-testing/`:

- Every test page has all of its sections, even though `authoring.md` says not
  to add sections to fill a template. They are never empty filler here: a
  Setup or Cleanup with nothing to do says why in its one step.
- Commands are mdbook-os-shells blocks, including `shell-all`, never
  `runbook-command` blocks. They carry no execution context: their OS header
  already says where they run, which is the tester's own machine.
- Every page ends with the `## Next` section described in [Next](#next), in
  place of the `Continue` step of `authoring.md`. Do not add a `Continue` step
  as well.
- Commands are kept as simple as the check needs, because the expected result
  below each one is the pass condition. The `PASS:` and `FAIL:` result lines of
  `authoring.md` are not required, but a command that wraps several steps in a
  script follows its rules on failing loudly.

Everything else in `authoring.md` applies as written, and `runbook check` must
pass.
