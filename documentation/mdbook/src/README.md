# mdbook-llm-tools

## Purpose

This repository exists to bring good mdBook practices to other repositories. It
does that through tooling for Claude Code: MCP servers, skills and agents.

## What Is Here Today

| Tool | Type | What it does |
| --- | --- | --- |
| [mdbook-base](mdbook-base/README.md) | Skill | Creates a book, or brings one up to the base settings and a wide layout. |
| [mdbook-runbooks](mdbook-runbooks/README.md) | Skill | Sets up a runbook theme in an mdBook, and writes, edits and checks pages that follow its conventions. |
| [mdbook-os-shells](mdbook-os-shells/README.md) | Skill | Adds Linux, macOS and Windows shell code blocks, and an all-platforms block, each with its OS icons and colours. |
| [mdbook-steps](mdbook-steps/README.md) | Skill | Draws each numbered step of a procedure as its own card, with sub-steps as cards inside it, and Purpose, Setup, Teardown and Next cards. |
| [mdbook-expected](mdbook-expected/README.md) | Skill | Draws expected output and expected results as yellow boxes. |
| [mdbook-source](mdbook-source/README.md) | Skill | Draws files, lines to append and snippets with their path in a header. |
| [mdbook-callouts](mdbook-callouts/README.md) | Skill | Draws admonitions, why a step is done, and elevated commands as boxes with a coloured header. |
| [mdbook-manual-tests](mdbook-manual-tests/README.md) | Skill | Writes a Manual Testing section: a directory per feature, a page per test. |

There are no MCP servers yet.

## Where To Start

- [Repository Layout](repository-layout.md) explains where everything lives.
- [The mdbook-base Skill](mdbook-base/README.md) explains the settings and
  layout every book starts with.
- [The mdbook-runbooks Skill](mdbook-runbooks/README.md) explains what the
  skill gives a book and how to use it.
- [The mdbook-os-shells Skill](mdbook-os-shells/README.md) explains the
  cross-platform shell blocks.
- [The mdbook-steps Skill](mdbook-steps/README.md) explains the step cards.
- [The mdbook-expected Skill](mdbook-expected/README.md) explains the
  expected-result boxes.
- [The mdbook-source Skill](mdbook-source/README.md) explains the source
  blocks.
- [The mdbook-callouts Skill](mdbook-callouts/README.md) explains the callout
  boxes.
- [The mdbook-manual-tests Skill](mdbook-manual-tests/README.md) explains the
  Manual Testing section.
