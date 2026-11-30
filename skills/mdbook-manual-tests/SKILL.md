---
name: mdbook-manual-tests
description: Set up, write and edit a Manual Testing section in an mdBook — src/manual-testing/ with a summary README.md, one directory per feature with its own summary README.md and any sub-directories grouping its tests, and one page per test with Purpose, Platforms, Prerequisites, Setup, Procedure, Cleanup and Next, every page ordered as the tester works and ending in a Next step to the page after it, each test written once, with every command in an OS shell block: shell-all when it is the same on Linux, macOS and Windows, one block per OS otherwise. Use when writing manual test procedures for a project, adding or changing a feature's tests, or editing any page under a book's src/manual-testing/ directory.
hooks:
  Stop:
    - hooks:
        - type: command
          command: '"$CLAUDE_PROJECT_DIR"/.claude/skills/mdbook-manual-tests/bin/manual-tests stop-hook'
          timeout: 30
---

# mdBook manual testing

This skill writes manual test procedures into a Manual Testing section of an
mdBook. Claude writes the procedures, from the project's code and what the user
says about it; the user runs them by hand and compares what they see against
the expected results.

Files in this skill, relative to this `SKILL.md`:

- `reference/conventions.md` holds the layout, page structure and writing
  rules. **Read it before writing or editing any page in the section.**
- `bin/manual-tests` (`bin/manual-tests.exe` on Windows) is the Stop hook that
  asks for a review of changed pages. `install.sh` and `install.ps1` put it
  there.

The pages are reviewed by the `mdbook-manual-tests-checker` agent, installed in
`.claude/agents/`. The Stop hook asks for that review whenever a turn ends with
pages in a book's `src/manual-testing/` directory changed since it last asked.

## What it builds on

The book itself comes from the mdbook-base skill, which creates it or brings
an existing one up to the base settings. They include keeping page headings,
such as every test's Setup and numbered steps, out of the sidebar, folding
the nested feature sections, and publishing each `README.md` so that the
pages' links to the summaries work in the built book.

A test page uses blocks from four other skills. Set up each one in the book
that does not have it yet, following its own `SKILL.md`:

| Skill | Used for |
| --- | --- |
| mdbook-steps | The numbered steps of each test's Setup, Procedure and Cleanup, drawn as the same cards. |
| mdbook-os-shells | Every command: one `shell-all` block when it is the same on Linux, macOS and Windows, one block per OS otherwise. |
| mdbook-expected | The expected result of each step. |
| mdbook-source | Files and configuration the tester writes by hand. |

A book that uses the mdbook-runbooks theme also follows that skill's
`reference/authoring.md`, and its `runbook check` covers the test pages too.
`reference/conventions.md` says which rule wins where the two differ.

## Never run the tests

Never run a test page, its Setup or its Cleanup. Those commands change the
machine's state: services, keys, files in the user's home directory, settings.
The user runs them. Expected results Claude writes are reconstructed from the
code, and are marked as such, as `reference/conventions.md` describes.

## Set up the section

Confirm with the user which book to use before changing anything. If the
repository has no mdBook, propose where to create one and create it only once
the user agrees.

1. Create the book, or set up an existing one, with the mdbook-base skill,
   following its `SKILL.md`. For an existing book, it shows the user which
   base settings are missing before adding them; add none they decline. If
   the user declines `use-default-preprocessors = false`, tell them that every
   link to a summary page will be broken in the built book.
2. Set up mdbook-steps, mdbook-os-shells, mdbook-expected and mdbook-source in
   the book, skipping any it already has.
3. Agree with the user on the platforms the project is tested on: Linux, macOS,
   Windows, or some of them.
4. Read the project's code and documentation, and propose the features and the
   tests in each, in test order: one behaviour per test. Write nothing until the
   user agrees to the list.
5. Create `src/manual-testing/README.md`, each feature's directory and
   `README.md`, each group's directory and `README.md`, and each test page, following `reference/conventions.md`.
6. Add the section to `src/SUMMARY.md`.
7. Run `mdbook build <book>`. It must exit 0. In a runbook book, also run
   `runbook check`, following the mdbook-runbooks `SKILL.md`.

## Add or change tests

1. Read `reference/conventions.md`, every time.
2. Read the code behind the behaviour under test. Every command, path, option
   and output on the page must come from the code, the project's
   documentation or the user, never from a guess. When the code does not make
   a result clear, ask the user.
3. Keep the summaries in step with the tests: a new, renamed, reordered or
   removed test or group changes the `README.md` of its directory, and a new,
   renamed, reordered or removed feature changes the section `README.md`. Both
   change `src/SUMMARY.md` and the Next steps of the pages before and after
   the change, so that following Next from the section `README.md` still
   visits every page in `SUMMARY.md` order.
4. When rewriting or reorganising pages that already exist, follow "Bringing
   existing pages up to these conventions" in `reference/conventions.md`:
   keep everything the tester uses, and before finishing, diff each page
   against its old version and account for every line it lost.
5. Run `mdbook build <book>`. It must exit 0. In a runbook book, also run
   `.claude/skills/mdbook-runbooks/bin/runbook check --book <book>`, which must
   exit 0 too.

When the user reports what a step actually printed, and the step did what it
should, replace the reconstructed expected result with it and remove the
`__reconstructed__` class from its block, in the same edit. When the output
shows the step failed, do not capture it: tell the user, and leave the block
as it is.

Testers may also capture output by editing pages themselves, as
`reference/conventions.md` describes. When the user says they did, or a page
changed in a way you did not make, ask which blocks they captured, and pass
those to the checker as captured output. Never put the class back on a block
the user captured.

## Review

Every review is recorded in a review history, kept in the repository's git
directory and never committed. The checker reads it first, so it does not
raise a problem again once it was dismissed, or re-review text an earlier
review passed. The mdbook-manual-tests-clear-history skill deletes it.

When the turn ends, the Stop hook blocks it if pages under `src/manual-testing/`
have changed since their last review, and names them. Then:

1. Run the `mdbook-manual-tests-checker` agent, passing it the book, the
   changed files the hook named, and every fact on those pages that came from
   the user rather than the code, such as a path they gave or output they
   captured, whether they reported it or edited it into a page themselves.
   The checker cannot see this conversation, and would otherwise list those
   facts as untraced.
2. Weigh each problem it reports against `reference/conventions.md` and the
   code. A checker can be wrong: fix the real problems, and do not act on any
   that are not. Minutiae are not real problems, even when the checker
   reports one: wording, formatting or anything else that changes nothing the
   tester does or sees. When a fix needs a decision only the user can make,
   such as a behaviour the code does not settle, do not guess: tell the user
   what the checker found and ask. Put its "Needs confirmation" items to the
   user too; do not change a page over one unless the user says it is wrong.
3. Record the review in the history, from the root of the repository, so later
   reviews do not raise the same problems again:

   ```bash
   .claude/skills/mdbook-manual-tests/bin/manual-tests history add <<'EOF'
   Files reviewed: <each file the checker reviewed>
   Fixed:
   - <path>:<line>: <problem>
   Dismissed:
   - <path>:<line>: <problem> — <why>
   Waiting on the user:
   - <path>:<line>: <problem or question>
   EOF
   ```

   Leave out a list that is empty. When the checker found nothing, record the
   files and `No problems.`
4. Finish the turn. The hook asks for another review only if the pages changed
   again.

Report the checker's findings to the user: what you fixed, and every problem
you dismissed or left unfixed, with why. Never dismiss one silently.

When the turn stops to ask the user something the pages depend on, do not
review half-written pages: tell the user the review waits for their answer,
and run it once the pages are finished.

The hook does not run in every setup: not before this skill is first used in a
session, not without git, not in a fresh worktree or clone where the install
has not been run (its binary is never committed), not in a book inside a git
submodule, and not on Windows without Git Bash. You cannot see when it fails.
So whenever you have changed pages in the section and no hook block asked for a
review since, run the checker yourself before reporting the change as done.

## Update

Rerun `install.sh` or `install.ps1` to update the skill, the checker agent and
the hook binary. Pages in a book are not copies of anything, so they need no
update; if `reference/conventions.md` changes, the checker reports pages that
no longer follow it the next time they change. If the mdbook-base settings
change, set the book up again with that skill.
