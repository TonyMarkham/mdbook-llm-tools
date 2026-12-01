# AGENTS.md

Guidance for AI coding agents working in this repository.

## Purpose

This repository exists to bring good mdBook practices to other repositories. It does that through tooling for Claude Code:

- **MCP servers**: Model Context Protocol servers that give Claude Code new tools and resources.
- **Skills**: packaged instructions and scripts that Claude Code loads for specific tasks.
- **Agents**: subagent definitions that Claude Code can hand work to.

## Installation

The repository will provide two install scripts, `install.sh` and `install.ps1`. They install the tooling above into a git repository for use with Claude Code.

The scripts fetch the tooling directly from this repository's files on GitHub, not from GitHub releases.

## Memory

NEVER use Claude Code's memory system. Don't read it, write to it or rely on it.

If something is worth remembering, document it in this AGENTS.md file instead.

## Collaboration

This is a collaborative workflow. Don't go off and do whatever you want.

- Get the user's buy-in before acting on anything beyond exactly what they asked for.
- When you add or change a rule, fixing everything in the repository that breaks it is part of the same request. Do it without asking.
- Hide NOTHING. Be open about what you're doing, what you found, what you changed and what went wrong.

## Quality Over Speed

Quality matters infinitely more than speed.

- Don't claim something is done just to look fast.
- Check every result for quality before presenting it. Ask whether it would pass a rigorous review by another Opus instance, and if it wouldn't, it isn't done.
- Never state a guess as fact. Check it first, and if you can't, say it's unverified.
- When a request could mean two things, ask which one rather than picking.

## Replies

The user does not read walls of text.

- Keep replies short.
- NEVER pad replies. Answer only what was asked: no explanations, justifications, history, excuses or offers the user didn't ask for.
- Put anything that needs the user's decision or action first, not buried in a report.

## Asking Questions

NEVER use Claude Code's question interface (multiple-choice prompts or answer buttons). When you need input, ask in plain chat and have a real conversation.

NEVER end a reply with a question on its own last line. The Claude desktop app turns that into answer buttons. Put the question first, with other text after it.

## Answering Questions

When the user asks a question, answer it. A question is NEVER a request for edits or any other action. Don't change anything until the user explicitly asks for a change.
