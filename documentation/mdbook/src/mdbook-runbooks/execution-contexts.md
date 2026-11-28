# Execution Contexts

## Purpose

How a book defines where its commands run.

## How They Work

Every command block carries exactly one execution-context class:

````markdown source
```bash runbook-command command-local
printf 'Runs on the local workstation\n'
```
````

The class `command-local` refers to the context with the id `local`. The page
script reads the book's context definitions and gives the block that context's
label and colours.

## Defining Contexts

A book's contexts live in `runbook/runbook-contexts.json`. Each one is:

```json source
{
  "id": "web-deploy",
  "label": "deploy@WEB-01",
  "colors": {
    "background": "#164b2b",
    "header": "#0d351d",
    "border": "#092c18",
    "text": "#e7f4e4",
    "hover": "#28623d"
  }
}
```

| Field | Meaning |
| --- | --- |
| `id` | The class becomes `command-<id>`. Lowercase letters, digits and single hyphens. |
| `label` | The text in the block header. Name the machine and account as the reader knows them. |
| `colors` | All five are required, as hex values. Make each context easy to tell apart from the others. |

The starter file defines two contexts:

| Context | Label |
| --- | --- |
| `local` | Local workstation |
| `agent` | LLM agent — local workstation |

`agent` marks commands an LLM agent runs on the workstation, as opposed to
commands the reader types.

## After Changing Contexts

Regenerate the file the page script loads, then check the book:

```bash runbook-command command-local
.claude/skills/mdbook-runbooks/bin/runbook generate --book <book>
```

```bash runbook-command command-local
.claude/skills/mdbook-runbooks/bin/runbook check --book <book>
```

Renaming or removing a context breaks every block that uses it. The check lists
each one.
