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
    - [Start At Login](manual-testing/background-service/start-at-login.md)
    - [Set The Service Startup Type](manual-testing/background-service/service-startup-type.md)
```

- Every page in `manual-testing/` is listed, and every listed page exists.
- Features are listed in the order the section `README.md` says to test them,
  and the tests and groups in a directory in the order its `README.md` says to
  run them.
- The link text of an entry is the page's `#` title.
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
  or a source block, is introduced by a short line naming its platform, such as
  "On Windows:". OS shell blocks name their platform in their header and need
  no such line.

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

## Features

| Feature | What its tests cover | Platforms |
| --- | --- | --- |
| [Config File](config-file/README.md) | Creating the default configuration file, and keeping one that already exists. | All |
| [Background Service](background-service/README.md) | Starting the service when the user logs in. | All; Start At Login is Linux and macOS only, Set The Service Startup Type is Windows only |

## Order

### 1. Config File

Why it comes first: the other features' tests need a config file to exist.

### 2. Background Service

Why it comes here.

## Before You Start

What every test needs: machines or virtual machines, accounts, privileges, how
to install the build under test, and the warning that the tests change the
machine's state.
````

- The Platforms section names the platforms, and nothing else.
- The Features table lists every feature directory, in test order.
- The Order section is numbered steps, `### 1.` and on, one per feature in
  test order, following the mdbook-steps `SKILL.md`. Each step names the
  feature, links to its `README.md`, and says why it comes there: which
  features' tests depend on it.
- Its Platforms column says `All` when every test in the feature applies to
  every platform. Otherwise it names the platforms the feature's tests cover
  between them, followed by each test that applies to fewer, as in the example:
  `All; <test> is <platforms> only`, or `Linux and macOS; <test> is Linux only`.
- Leave out `## Before You Start` only when there truly is nothing shared.

## A feature or group README.md

`<feature>/README.md` summarises the testing of one feature, not what the
feature is or how it works. The `README.md` of a group summarises the testing
of that group in the same way. Both have these sections, in this order:

````markdown
# Background Service

## Purpose

What this feature's tests check, as behaviours a user would recognise.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [Start At Login](start-at-login.md) | The service is running after the user logs in. | Linux and macOS only: Windows starts the service through its startup type, which Set The Service Startup Type covers. |
| [Set The Service Startup Type](service-startup-type.md) | The service's startup type is Automatic after installing. | Windows only: only Windows services have a startup type. |

## Order

### 1. Set The Service Startup Type

Why it comes first.

### 2. Start At Login

Why it comes here, and any test before it that it depends on.

## Shared Prerequisites

What every test in this feature needs, beyond the section's Before You Start
and the Shared Prerequisites of each directory above it.
````

- The Tests table lists every test page and every group directly in the
  directory, in run order. A group's row links to its `README.md`.
- The Order section is numbered steps, `### 1.` and on, one per test or group
  in run order, following the mdbook-steps `SKILL.md`. Each step names the
  test or group, links to it, and says why it comes there and which test or
  group before it it depends on.
- Its Platforms column says `All`, or names the platforms the test applies to
  and, in a few words, why.
- Leave out `## Shared Prerequisites` when there are none.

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
````

### Purpose

States the one behaviour under test, as the user would see it, and what a pass
means. If it needs "and" to name two behaviours, it is two tests. Every
condition the pass depends on has an expected result in the Procedure.

### Platforms

Either `All.` or the platforms the test applies to, then `only.`, then the
reason:

```markdown
## Platforms

Windows only. Only Windows services have a startup type. Linux and macOS start
the service at login instead, which [Start At Login](start-at-login.md) covers.
```

The reason explains why the behaviour exists on only those platforms, and
points to the test that covers the equivalent behaviour elsewhere when there is
one. "Not supported" without a why is not a reason. The platforms named are
always among those in the section `README.md`.

### Prerequisites

A list of everything the tester needs before Setup: the build under test, the
tests that must have passed first (as links), accounts, network access, and the
privileges the test needs. Always say whether elevated rights (administrator,
root, sudo) are needed, and if they are, which steps need them.

Point to the section's Before You Start and the Shared Prerequisites of each
directory above the page rather than repeating them.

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
[Platforms](#platforms), an expected result for what it shows, and its
`[!IMPORTANT]` or `[!CAUTION]` callout above its command.

- Setup never overwrites anything it cannot restore. When it moves a file
  aside, it stops with a message if a backup from an earlier run is already
  there, rather than replacing it.
- When the test changes nothing, Setup is one sentence saying so and why, such
  as "This test only reads state, so there is nothing to record." It then has
  no steps, and is never empty.

### Procedure

The test itself, as `### N.` steps under `## Procedure`, following the
mdbook-steps `SKILL.md`.

- Each step does one action and shows what to look for.
- Every step whose action produces something the tester can observe has an
  expected result directly below the command or action it belongs to, using
  the mdbook-expected blocks: an `expected-result` code block for literal
  output, and an `[!EXPECTED]` callout for a result described in prose.
- Commands, expected results and files follow the rules in
  [Platforms](#platforms). A step that leaves out one of the test's platforms
  says why, such as "On Windows there is nothing to do here, because…".
- No step uses an OS block for a platform outside the test's Platforms.
- Files and configuration the tester writes by hand use mdbook-source blocks.
- A step that needs elevated rights says so in a `[!IMPORTANT]` callout above
  its command, not after it.
- A step that is destructive or hard to undo opens with a `[!CAUTION]` callout
  above its command, saying what it changes and that Cleanup restores it.

### Cleanup

Cleanup restores everything Setup recorded, in the reverse order it was
changed, and ends with a way for the tester to confirm the machine is back as
it was, such as comparing against what Setup recorded. When Setup recorded
nothing, Cleanup is one sentence saying there is nothing to restore, with no
steps.

Cleanup is numbered steps, `### C1.`, `### C2.` and so on, following the
mdbook-steps `SKILL.md`, which draws them as the same cards as Setup and
Procedure steps. Each Cleanup step follows the same rules as a Setup step.

Cleanup can be run after a failed or abandoned test, not only after a pass,
and never destroys anything it cannot prove the test created. For example, it
deletes a file the test wrote only when Setup's backup of the original is there
to put back, or when Setup recorded that there was no original.

## Expected results

Claude writes test pages from the project's code and documentation and never
runs them, so expected output it writes is reconstructed rather than captured.

- Every reconstructed `expected-result` block is followed by the sentence
  "This output is reconstructed from the source, not captured from a run."
- When the tester reports what a run actually printed, the block is replaced
  with that output and the sentence is removed.
- A value that varies between runs or machines, such as a fingerprint, home
  directory, timestamp or process ID, is described in a sentence below the
  block rather than replaced with placeholder syntax.
- An expected result is never vague. "It works" or "No errors" is not an
  expected result; name the output, file, permission or state to look for.

## Running tests

Claude never runs a test page, nor its Setup or Cleanup commands. Those
commands change the machine's state, and the tester runs them by hand.

## Writing style

- Write to the tester in the second person, in plain words.
- Name exact commands, paths, settings and output. Never "check the config";
  say which file and which line.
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
  Setup or Cleanup with nothing to do says why.
- Commands are mdbook-os-shells blocks, including `shell-all`, never
  `runbook-command` blocks. They carry no execution context: their OS header
  already says where they run, which is the tester's own machine.
- A test page does not end with a `Continue` step. Tests are not chained
  chapters; the `README.md` of their directory gives their order.
- Commands are kept as simple as the check needs, because the expected result
  below each one is the pass condition. The `PASS:` and `FAIL:` result lines of
  `authoring.md` are not required, but a command that wraps several steps in a
  script follows its rules on failing loudly.

Everything else in `authoring.md` applies as written, and `runbook check` must
pass.
