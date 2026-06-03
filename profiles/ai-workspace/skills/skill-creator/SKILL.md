---
name: skill-creator
description: Create new Claude Code skill definitions. Use this skill when you want to add a new skill to your collection. This skill guides you through creating the skill definition, validating its structure, and testing it.
---

# Skill Creator

## Workflow

1. **Define purpose** — What problem? What triggers? What resources needed?
2. **Create directory** — `mkdir -p ~/.agents/skills/skill-name/{scripts,references,assets}`
3. **Write SKILL.md** — Frontmatter + content
4. **Validate** — `~/.agents/skills/skill-creator/scripts/validate-skill.sh skill-name`
5. **Test** — Trigger in Claude Code

## SKILL.md Structure

```yaml
---
name: skill-name
description: This skill should be used when [specific conditions]. [What it provides].
---
```

```markdown
# Skill Title

## What This Skill Does
[2-3 sentences]

## When to Use
[Trigger conditions]

## Workflow
[Step-by-step process]

## Common Patterns
[Repeated solutions]

## Edge Cases
[What to watch out]
```

## File Structure

```
skill-name/
├── SKILL.md          # Required
├── scripts/          # Optional: executable code
├── references/       # Optional: detailed docs (>10k words)
└── assets/           # Optional: templates, images
```

## Frontmatter Rules

- **name**: lowercase, hyphens, 2-4 words
- **description**: third-person ("This skill should be used when..."), specific triggers
- **version**: semver, start 1.0.0

## Validation

```bash
~/.agents/skills/skill-creator/scripts/validate-skill.sh <skill-name>
```

Checks: directory exists, SKILL.md present, frontmatter valid, description format, word count <5k.

## Templates

### Domain Knowledge

```markdown
---
name: [domain]-patterns
description: This skill should be used when working with [technology]. Provides patterns, best practices, and workflows.
---

# [Domain] Patterns

## Core Concepts
### [Concept 1]
[Explanation]

## Common Patterns
### Pattern: [Name]
**When:** [Condition]
```[lang]
[code]
```

## Workflow: [Task]

1. Step 1
2. Step 2
3. Step 3

```

### Workflow Process

```markdown
---
name: [workflow]-process
description: This skill should be used when [performing workflow]. Guides through step-by-step with quality checks.
---

# [Workflow] Process

## Phase 1: [Name]
**Goal:** [What this achieves]
**Steps:**
1. [Step]
**Quality Check:**
- [ ] [Check]

## Phase 2: [Name]
...

## Quality Checklist
- [ ] [Check 1]
- [ ] [Check 2]
```

## Troubleshooting

| Problem | Solution |
|---------|----------|
| Skill not triggering | Make description specific, use third-person, state triggers clearly |
| Wrong skill triggers | Add negative constraints to description |
| SKILL.md too large | Move details to references/, add grep patterns in SKILL.md |
| Content duplication | Keep procedures in SKILL.md, reference material in references/ |

## Best Practices

1. One purpose per skill
2. Specific triggers in description
3. Progressive disclosure — lean SKILL.md, references/ for details
4. Validate before use
5. Version with semver

## Related

- `agent-creator` — for AI agent definitions
