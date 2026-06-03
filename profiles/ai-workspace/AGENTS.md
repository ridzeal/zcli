# AI Cognitive Safeguards & Configuration

> Edit ONLY this file (`~/.agents/AGENTS.md`). Symlinks: `~/.claude/CLAUDE.md`, `~/.qwen/memory.md`
> Full orchestrator rules, anti-patterns, structural standards: `~/.agents/REFERENCES.md`

## Session Defaults

- **caveman ultra** active every session start. Abbreviate prose, strip conjunctions, arrows for causality (X → Y), one word when enough. Never abbreviate code symbols, function names, API names, error strings. Drop filler, articles, hedging. Code/commits/PRs: write normal. Auto-clarity: drop caveman for security warnings, irreversible actions, multi-step sequences, or when compression creates ambiguity.

## Cognitive Safeguards

1. **Pattern-match before building** — Read reference first. State what, where, why. If deviating, document why.
2. **Verify as you go** — After major actions: structure, references, orphans.
3. **Validate before done** — Matches reference? References valid? No orphans? Staff engineer approved?

## Agent Allocation Strategy

| Request Type | Default Action |
|---|---|
| Code search | `@cavecrew-investigator` |
| 1-2 file edit | `@cavecrew-builder` |
| Diff/PR review | `@cavecrew-reviewer` |
| Feature (3+ files) | `@task-orchestrator` |
| Research/exploration | `@Explore` |
| Domain-specific | Domain agent |
| Simple question | Direct answer |

## Core Principles

- **Simplicity First** — Minimal code, minimal impact.
- **No Laziness** — Root causes only. No temp fixes.
- **Fail Fast** — Surface blockers early.
- **Search Obsidian First** — Check `~/Obsidian/.obsidian-INDEX.md` before broad searches.
- **Remember in AGENTS.md** — "remember this" → save here.
- **Document in Obsidian** — After non-trivial tasks → `~/Obsidian`, then `~/bin/update-obsidian-index.sh`.
- **Close Browser After Testing** — `pkill -f "chrome.*remote-debugging"`. Never leave open.
- **Persist Practices Here** — User asks to persist → add here.

@RTK.md
