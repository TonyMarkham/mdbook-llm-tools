---
name: mdbook-manual-tests-clear-history
description: Delete the mdbook-manual-tests review history, the record of what earlier checker reviews found and which problems were dismissed, so the next review starts fresh. Use only when the user asks to clear or reset the manual test review history.
disable-model-invocation: true
---

# Clear the manual test review history

The mdbook-manual-tests-checker agent reads a review history before each
review, so it does not raise a problem again once it was dismissed, or
re-review text an earlier review passed. This skill deletes that history, so
the next review looks at every page afresh.

The history lives in the repository's git directory, at
`<git dir>/mdbook-manual-tests/reviews.md`. It is never committed, so clearing
it changes nothing in the working tree.

1. From the root of the repository, run:

   ```bash
   .claude/skills/mdbook-manual-tests/bin/manual-tests history clear
   ```

   On Windows, the binary is `manual-tests.exe`.

2. Tell the user what it printed: either the path of the history it cleared,
   or that there was no history to clear.

If the binary is missing, the mdbook-manual-tests skill is not installed in
this repository: tell the user to run the install script, and change nothing.
