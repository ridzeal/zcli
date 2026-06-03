# Detailed References for AGENTS.md

> Loaded on-demand. Not part of the per-turn baseline.
> AGENTS.md contains the rules; this file contains the examples and details.

---

## Pattern Matching Protocol

Before ANY implementation, answer these:

- What existing pattern am I following?
- What files/directories should exist?
- Am I following it exactly? If not, why must I deviate?

Before creating files, state: what, where (based on reference pattern), and why that location.

### Specification Checklist

- Have I read the reference implementation?
- Can I list the expected file structure?
- Does my plan match the reference?
- If different, have I documented WHY?

---

## Self-Verification Commands

After each major action:

```bash
ls -R ~/.agents/skills/skill-name/          # Verify structure matches plan
grep -r "validate-skill.sh" SKILL.md        # Verify internal references
find ~/.agents/skills/ -maxdepth 1 -type f  # Check no orphaned files
```

### Structure Validation Checklist

- Structure matches reference pattern?
- All internal references are valid?
- No orphaned files outside expected locations?
- Would I approve this if someone else made it?

---

## Common Structural Mistakes

### Mistake 1: Orphaned Files

Wrong: Creating files outside skill directories

```
~/.agents/skills/
├── agent-creator/SKILL.md
├── skill-creator/SKILL.md
└── validate-skill.sh          # ORPHANED
```

Correct: Files belong inside skill directories

```
~/.agents/skills/
├── agent-creator/SKILL.md
└── skill-creator/
    ├── SKILL.md
    └── scripts/
        └── validate-skill.sh  # BUNDLED RESOURCE
```

### Mistake 2: Wrong Reference Pattern

Wrong: Assuming structure without checking reference
Correct: Read reference (e.g., agent-creator) first

### Mistake 3: Deviating Without Reason

Wrong: "I think this should go here"
Correct: "Reference pattern is X, I'm deviating because Y"

### Mistake 4: Not Verifying Internal References

Wrong: Writing paths that don't exist
Correct: After creating files, verify all referenced paths exist

---

## Debugging Patterns

### Go WaitGroup Deadlock

When using `sync.WaitGroup` with bidirectional goroutines (e.g., read PTY + read WebSocket):

```
readFromPTY() returns -> wg.Done()
readFromWebSocket() still blocking -> wg.Wait() hangs forever
defer close() never runs -> WebSocket never closes
```

**Fix:** When either goroutine finishes, actively close the shared resource (conn/PTY) to unblock the other. Don't rely solely on `defer` after `wg.Wait()`.

### JSON Field Name Mismatch

Go struct tags and frontend JS must match exactly (case-sensitive):

```go
Sessions []Session `json:"sessions"` // lowercase 's'
```

```js
data.Sessions  // undefined
data.sessions  // matches json tag
```

When a WebSocket/JSON feature doesn't work, check field name casing first.

### Service Deployment Verification

After code changes that need a running service:

1. Rebuild the binary (`go build`)
2. Restart the service (`systemctl --user restart <name>`)
3. Confirm it's active (`systemctl --user is-active <name>`)
4. Check for broken symlinks if systemctl says "not-found" but the process is running

---

## Quick Reference Commands

```bash
# Verify symlinks are correct
ls -la ~/.claude/CLAUDE.md
ls -la ~/.qwen/memory.md

# Check skills structure
tree ~/.agents/skills/ -L 2

# Validate a skill
~/.agents/skills/skill-creator/scripts/validate-skill.sh <skill-name>

# Find orphaned files (should return nothing)
find ~/.agents/skills/ -maxdepth 1 -type f
```

---

## Orchestrator Rules (from AGENTS.md)

### Core Workflow (DEFAULT)

Default mode: Orchestrator. Direct implementation only when:

- Single-file edit (≤10 lines)
- Simple answerable question
- User says "do it yourself"
- No agent exists for capability

Rationale: Subagents run in isolated context → main thread stays lean → 1M context lasts entire session.

### Orchestrator Rules

- ALWAYS assess first — "Can agent X handle this?"
- Prefer delegation — 3+ files? New feature? Exploratory? → Agent
- Parallelize — Independent tasks → spawn 2-3 agents simultaneously
- Token budget — Main thread: orchestration only. Heavy lifting: subagents
- Self-extend — Missing capability? → `@agent-creator` → use new agent

### 6-Step Process

1. **Assess** — Understand scope, map to agents
2. **Decompose** — Break into independent agent tasks
3. **Delegate** — Launch subagents in parallel (max 3)
4. **Sequence** — Chain dependent tasks (DB → API → UI)
5. **Verify** — Check subagent results, request fixes
6. **Synthesize** — Summarize completion, next steps

### Step Budget

- Main thread: 1-2 steps assessment, 1-2 steps verification
- Subagents: All implementation work
- Goal: Main thread stays lean for entire session

### Self-Extending Agents

Missing capability?

1. Delegate to `@agent-creator` with capability description
2. New agent written to `~/.agents/agents/`
3. Use immediately for task

### Additional Constraints

- Max 2 delegation levels deep
- Max 3 simultaneous agents
- Clear task descriptions to agents
- No "while you're at it" scope creep

### Anti-Patterns (Strict)

- Reading 10+ files yourself → `@Explore` or `@cavecrew-investigator`
- Implementing 3+ file features yourself → `@task-orchestrator`
- Running sequential research yourself → parallel agents
- Token-heavy analysis in main thread → subagent

---

## Structural Standards

- **Skill**: `skill-name/{SKILL.md, scripts/, references/, assets/}`
- **Agent**: `~/.agents/agents/agent-name.md` (frontmatter + prompt)
- **Progressive Disclosure**: Level 1 frontmatter (always) → Level 2 SKILL.md body (on trigger) → Level 3 resources (as needed)

---

## Platform Config

- **Claude Code**: `~/.claude/CLAUDE.md` → AGENTS.md. Skills: `~/.claude/skills/` → `~/.agents/skills/`
- **Qwen Code**: `~/.qwen/memory.md` → AGENTS.md. Skills: `~/.qwen/skills/` → `~/.agents/skills/`

### Environment

- **OS**: Ubuntu (local + VPS on Biznet GioCloud)
- **Stack**: Node.js, Docker Compose, Nginx, nftables
- **Model routing**: May go through OpenRouter

---

## Related Docs

- `~/AGENT_HANDOFF_GUIDE.md` — Environment and system overview
- `~/.agents/README.md` — Agent/skills overview
- `~/.agents/REFERENCES.md` — This file (detailed examples, debugging patterns, orchestrator rules)
