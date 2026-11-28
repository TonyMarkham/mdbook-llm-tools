# mdbook-llm-tools

Claude Code tooling for bringing good mdBook practices to other repositories.

## Install

From the root of the repository you want to install into:

```bash
curl -fsSL https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.sh | sh
```

This installs all five skills into your repository:

```text
.claude/skills/mdbook-runbooks/     the skill, plus bin/runbook for your platform
.claude/skills/mdbook-os-shells/    the skill
.claude/skills/mdbook-steps/        the skill
.claude/skills/mdbook-expected/     the skill
.claude/skills/mdbook-source/       the skill
```

The skill files come from this repository's `skills/` directory, and the
`runbook` binary from its `dist/` directory. Rerunning the install replaces the
skill files with the latest versions.

Nothing is installed outside your repository. The `bin/` directory gets its own
`.gitignore`, so the binary is never committed.

## Options

Pass options after `sh -s --`:

```bash
curl -fsSL https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.sh | sh -s -- --ref <git ref>
```

| Option | Default | Meaning |
| --- | --- | --- |
| `--ref <git ref>` | `main` | The branch, tag or commit of this repository to install from. |
| `--repo <path>` | The current repository | The git repository to install into. |

## Requirements

- `git`
- `curl` or `wget`
- Linux or macOS, on x86_64 or arm64
