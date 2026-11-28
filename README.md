# mdbook-llm-tools

Claude Code tooling for bringing good mdBook practices to other repositories.

## Install

From the root of the repository you want to install into:

```bash
curl -fsSL https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.sh | sh
```

This downloads the `runbook` binary for your platform from this repository's
`dist/` directory and installs it at:

```text
.claude/skills/mdbook-runbooks/bin/runbook
```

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
