# OpenCode Skills Documentation

## Overview

Skills are markdown files placed in the repository's `skills/` directory that
provide structured knowledge and reference material for the OpenCode agent.
They can be loaded and invoked via the `skill` tool to give the agent access
to domain-specific information, command references, and implementation
details.

## Skill Discovery

OpenCode automatically discovers skills from the following locations:

1. **Repository-level `skills/` directory** – any `.md` file (or subdirectory
   with a `README.md`) under `skills/` is considered a skill.
2. **User-level `~/.config/opencode/skills/`** – skills placed here are also
   available globally.
3. **Explicit skill ID** – a skill can be referenced by its ID (derived from
   the filename or directory name), e.g. `openrouter-quota`.

## How to Use Skills

### Loading a skill

```bash
# From the repo root, load a skill by its ID
skill openrouter-quota
```

This returns the skill's content, which the agent can then reference in its
context.

### Listing available skills

```bash
skill
```

Without an argument, the tool lists all registered skill IDs.

### Using a skill's content

Once loaded, the agent can quote, cite, or act upon the information in the
skill. Skills typically contain:

- Overviews and use cases
- Step-by-step instructions
- Command references
- Output examples
- Related commands or notes

### Example: Checking OpenRouter quota

```bash
skill openrouter-quota
```

Returns the `openrouter-quota` skill documentation (see
`docs/OPENCODE_SKILLS.MD` for the full reference).

## Existing Skills

| Skill ID | Description |
|---|---|
| `openrouter-quota` | Documents how to check the current free request limit for the OpenRouter API (`openrouter.ai`), including remaining free requests, key usage counters, and hypothetical cost estimation. Located at `skills/openrouter-quota/README.md`. |

## Adding a New Skill

1. Create a markdown file under `skills/<name>/README.md` (or `skills/<name>.md`).
2. Follow the convention: the **skill ID** is derived from the directory/file name
   (e.g., `openrouter-quota`).
3. Include the following sections (optional, but recommended):
   - **Overview** – what the skill is about.
   - **How it works** – underlying mechanisms or references.
   - **Steps** – actionable instructions.
   - **Output examples** – expected command outputs.
   - **Related commands** – other commands or skills that complement this one.
   - **Notes** – any caveats or best‑effort disclaimers.
4. Commit the new skill to the repository; OpenCode will automatically pick it
   up on the next session start.

## Invoking Skills from Agent Prompts

When writing prompts or system messages, you can reference a skill by its ID
using the `@skill` syntax or simply by invoking the `skill` tool. For example:

```
The user wants to check the OpenRouter quota. Use the `openrouter-quota`
skill to get the current remaining request count and related notes.
```

The agent will automatically fetch the skill content and incorporate it into
its reasoning.

## Best Practices

- Keep skills focused on a single topic or command.
- Use clear headings and tables for command references.
- Include `TODO` or `NOTE` call‑outs where appropriate.
- Ensure the skill remains up‑to‑date if the underlying command or API changes.
- Prefix skill IDs with a lower‑case, dash‑separated name for consistency.
