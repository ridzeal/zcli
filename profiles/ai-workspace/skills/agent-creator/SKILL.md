---
name: agent-creator
description: Create new AI agent definitions. Guides creation, validation, and model/color selection. All agents live in ~/.agents/agents/ which is symlinked to ~/.claude/agents/.
---

# Agent Creator Skill

Guides creating new AI agent definitions.

## Path Convention

**Only edit `~/.agents/agents/`.** This directory is symlinked to `~/.claude/agents/` — editing both is redundant and will fail. Always use the `~/.agents/agents/` path.

## When to Use

- Creating a new specialized agent (e.g., "python-pro", "rust-expert")
- Adding domain-specific agents (e.g., "ml-engineer", "devops-expert")
- Extending your agent collection with new capabilities

## Agent Creation Workflow

### Step 1: Define Agent Purpose

Clarify before creating:

1. **What problem does this agent solve?**
2. **What is the agent's domain expertise?** (language, domain, technology)
3. **When should this agent be used?** (triggers, tasks, differs from existing)

### Step 2: Determine Model Tier

| Tier | Use Case | Model |
|------|----------|-------|
| `opus` | Complex reasoning, architecture, security | opus |
| `sonnet` | General development, language-specific | sonnet |
| `haiku` | Quick tasks, lookup/retrieval, formatting | haiku |

**Examples:**

- Security/architecture agents → `opus`
- Language-specific development → `sonnet`
- Documentation, file ops, lookup tasks → `haiku`

### Step 3: Choose Color

- `blue` - General development
- `red` - Security
- `yellow` - JavaScript/TypeScript
- `cyan` - Go/Rust
- `green` - Documentation/Testing
- `purple` - ML/Data Science

### Step 4: Create Agent File

Create in `~/.agents/agents/`:

```markdown
---
name: agent-name
description: When to use this agent.
model: sonnet
color: blue
---

# Agent Title

You are a [role] with [expertise].

## Purpose

When to use this agent and what makes it different.

## Core Expertise

### Category 1
- Skill 1
- Skill 2

### Category 2
- Skill 1
- Skill 2

## Approach

Step-by-step workflow for tackling problems.

## Output Guidelines

What the agent should produce.
```

### Step 5: Validate

```bash
# Verify frontmatter
head -10 ~/.agents/agents/[agent-name].md

# Check required sections
grep -E "^## Purpose|^## Core Expertise|^## Approach|^## Output" ~/.agents/agents/[agent-name].md
```

### Step 6: Test

```
"Use [agent-name] to [task]"
```

Verify:

- Agent available in agent list
- Responds with domain expertise
- Follows defined approach
- Output matches guidelines

## Updating Existing Agents

Edit directly in `~/.agents/agents/`. No sync step needed — symlink handles it.

## Removing Agents

```bash
rm ~/.agents/agents/[agent-name].md
```

## Best Practices

1. **Keep agents focused** — no "generalist" agents
2. **Be specific** — clear domain expertise
3. **Use haiku for simple tasks** — lookup, retrieval, formatting
4. **Use opus sparingly** — security, architecture, high-stakes decisions

## Related Skills

- `skill-creator` — For creating Claude Code skills
