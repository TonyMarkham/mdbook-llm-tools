# Repository Layout

## Purpose

Where each part of the repository lives and what it is for.

## Layout

| Path | Contents |
| --- | --- |
| `AGENTS.md` | Guidance for AI coding agents working in this repository. |
| `skills/` | Claude Code skills, one directory per skill. |
| `skills/mdbook-base/` | The [mdbook-base](mdbook-base/README.md) skill. |
| `skills/mdbook-runbooks/` | The [mdbook-runbooks](mdbook-runbooks/README.md) skill. |
| `skills/mdbook-os-shells/` | The [mdbook-os-shells](mdbook-os-shells/README.md) skill. |
| `skills/mdbook-steps/` | The [mdbook-steps](mdbook-steps/README.md) skill. |
| `skills/mdbook-expected/` | The [mdbook-expected](mdbook-expected/README.md) skill. |
| `skills/mdbook-source/` | The [mdbook-source](mdbook-source/README.md) skill. |
| `skills/mdbook-manual-tests/` | The [mdbook-manual-tests](mdbook-manual-tests/README.md) skill. |
| `skills/mdbook-manual-tests-clear-history/` | The skill that [clears the review history](mdbook-manual-tests/README.md#the-review-history). |
| `agents/` | Claude Code agent definitions, one file per agent. |
| `crates/runbook/` | The source of the `runbook` binary used by mdbook-runbooks. |
| `crates/manual-tests/` | The source of the `manual-tests` binary: the Stop hook of mdbook-manual-tests, and its review history. |
| `dist/` | The built binaries, one per platform, which the install scripts download. Rebuilt with `just dist`. |
| `documentation/mdbook/` | This book. |

## This Book

This book uses the mdbook-runbooks theme itself. Build it from the repository
root:

```bash runbook-command command-local
mdbook build documentation/mdbook
```

Then check it:

```bash runbook-command command-local
.claude/skills/mdbook-runbooks/bin/runbook check --book documentation/mdbook
```

The built site is written to `documentation/mdbook/book/`.
