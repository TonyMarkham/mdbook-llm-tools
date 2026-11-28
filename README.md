# mdbook-llm-tools

Claude Code tooling for bringing good mdBook practices to other repositories.

## Install

From the root of the repository you want to install into.

On Linux or macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.sh | sh
```

On Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.ps1 | iex
```

This installs all five skills into your repository:

```text
.claude/skills/mdbook-runbooks/     the skill, plus bin/runbook (bin/runbook.exe on Windows)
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

| `install.sh` | `install.ps1` | Default | Meaning |
| --- | --- | --- | --- |
| `--ref <git ref>` | `-Ref <git ref>` | `main` | The branch, tag or commit of this repository to install from. |
| `--repo <path>` | `-Repo <path>` | The current repository | The git repository to install into. |

With `install.sh`, pass options after `sh -s --`:

```bash
curl -fsSL https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.sh | sh -s -- --ref <git ref>
```

With `install.ps1`, `irm | iex` cannot pass options, so set the environment
variable instead, or run a downloaded copy of the script:

```powershell
$env:MDBOOK_LLM_TOOLS_REF = "<git ref>"
irm https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.ps1 | iex
```

```powershell
powershell -ExecutionPolicy Bypass -File install.ps1 -Ref <git ref>
```

Both scripts also read `MDBOOK_LLM_TOOLS_REF` and `MDBOOK_LLM_TOOLS_REPO`.

## Requirements

- `git`
- On Linux or macOS: `curl` or `wget`, on x86_64 or arm64
- On Windows: Windows PowerShell 5.1 or PowerShell 7, on x86_64
