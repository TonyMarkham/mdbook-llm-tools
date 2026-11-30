# mdbook-llm-tools

Claude Code tooling for bringing good mdBook practices to other repositories.

## Skills

| Skill | What it gives a book |
| --- | --- |
| `mdbook-base` | A new book, or an existing one brought up to the base settings: a missing page fails the build, links to a `README.md` work in the built book, page headings stay out of the sidebar, sidebar sections fold, and a wide layout. |
| `mdbook-runbooks` | A runbook theme: command blocks with a coloured header naming where each command runs, authoring conventions for operational pages, and `runbook check`, which enforces them. |
| `mdbook-os-shells` | Linux, macOS and Windows shell blocks, and an all-platforms block for a command that is the same on all three, each with its OS icons, colours and a copy button. |
| `mdbook-steps` | Each numbered step, in any section, drawn as its own card. |
| `mdbook-expected` | Expected output, and `[!EXPECTED]` callouts, drawn as yellow boxes with no copy button. |
| `mdbook-source` | Files, lines to append to a file, and snippets, each with its path in the header and a copy button. |
| `mdbook-manual-tests` | A Manual Testing section: a directory per feature, a page per test, each written once with every command in an OS shell block, and reviewed by the `mdbook-manual-tests-checker` agent through a Stop hook. |
| `mdbook-manual-tests-clear-history` | Deletes the manual test review history, so the checker's next review starts fresh. Run it as `/mdbook-manual-tests-clear-history`. |

The block skills (`mdbook-os-shells`, `mdbook-steps`, `mdbook-expected` and
`mdbook-source`) each work on their own, in any mdBook. `mdbook-runbooks` and
`mdbook-manual-tests` set their book up with `mdbook-base` first. A runbook book
uses `mdbook-runbooks` together with `mdbook-steps`, `mdbook-expected` and
`mdbook-source`, which draw its steps, results and files. `mdbook-manual-tests`
uses `mdbook-steps`, `mdbook-os-shells`, `mdbook-expected` and `mdbook-source`
in the same way.

Claude Code loads a skill when a request matches it, so ask in plain words, for
example "add step cards to `docs/mdbook`" or "show this config file with its
path". You can also invoke one directly, for example `/mdbook-source`.

Each skill is described in more detail in this repository's own book, in
[`documentation/mdbook`](documentation/mdbook/src/README.md).

## Requirements

### For the install scripts

- `git`
- On Linux or macOS: `curl` or `wget`, on x86_64 or arm64
- On Windows: Windows PowerShell 5.1 or PowerShell 7, on x86_64

The `runbook` and `manual-tests` binaries are downloaded by the install
scripts, so they need no Rust toolchain.

### For the skills

The skills are loaded by Claude Code. The mdbook-manual-tests Stop hook also
needs `git` on `PATH`, and on Windows, Git Bash, which Claude Code uses to run
hook commands.

The books the skills build need:

| Tool | Needed for | Version |
| --- | --- | --- |
| [mdBook](https://github.com/rust-lang/mdBook) | Every skill: building and serving the book | 0.5.x |
| [mdbook-mermaid](https://github.com/badboy/mdbook-mermaid) | Only Mermaid diagrams in a runbook book | A release built for mdBook 0.5, such as 0.17.1 |

The skills are written for and tested with mdBook 0.5; 0.4 is not supported.
For example, the PowerShell highlighting in mdbook-os-shells replaces mdBook
0.5's own highlighter, and the runbook theme styles mdBook 0.5's page layout.

#### Installing mdBook

On macOS, with [Homebrew](https://brew.sh):

```bash
brew install mdbook
```

On Windows, with winget:

```powershell
winget install -e --id Rustlang.mdBook
```

Or with [Scoop](https://scoop.sh):

```powershell
scoop install mdbook
```

On Linux, or anywhere with a [Rust toolchain](https://rustup.rs):

```bash
cargo install mdbook --locked
```

Prebuilt binaries for Linux, macOS and Windows are also on the
[mdBook releases page](https://github.com/rust-lang/mdBook/releases).

Check the version afterwards:

```bash
mdbook --version
```

It must print `mdbook v0.5.` followed by a patch number.

#### Installing mdbook-mermaid

Only needed for Mermaid diagrams. It is not in Homebrew, winget or Scoop, so
install it with a [Rust toolchain](https://rustup.rs):

```bash
cargo install mdbook-mermaid --locked
```

Or download a prebuilt binary from the
[mdbook-mermaid releases page](https://github.com/badboy/mdbook-mermaid/releases)
and put it on your `PATH`.

#### Viewing a book

Build a book with `mdbook build <book>`, or serve it with
`mdbook serve <book> --open`. Serve it, or host it on any web server, to see
the OS icons in mdbook-os-shells blocks: the icons are fetched over HTTP, so a
book opened straight from disk shows those blocks without them.

## Install

Run the install from the root of the repository you want to install into.
Install the [requirements](#requirements) first.

On Linux or macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.sh | sh
```

On Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.ps1 | iex
```

This installs all eight skills, and one agent, into your repository:

```text
.claude/skills/mdbook-base/            the skill
.claude/skills/mdbook-runbooks/        the skill, plus bin/runbook (bin/runbook.exe on Windows)
.claude/skills/mdbook-os-shells/       the skill
.claude/skills/mdbook-steps/           the skill
.claude/skills/mdbook-expected/        the skill
.claude/skills/mdbook-source/          the skill
.claude/skills/mdbook-manual-tests/    the skill, plus bin/manual-tests (bin/manual-tests.exe on Windows)
.claude/skills/mdbook-manual-tests-clear-history/   the skill
.claude/agents/mdbook-manual-tests-checker.md
```

The skill files come from this repository's `skills/` directory, the agent from
its `agents/` directory, and the binaries from its `dist/` directory. Rerunning
the install replaces them all with the latest versions.

Nothing is installed outside your repository, and nothing is added to your
`.claude/settings.json`: the mdbook-manual-tests Stop hook is declared in the
skill itself. Each `bin/` directory gets its own `.gitignore`, so the binaries
are never committed.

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
