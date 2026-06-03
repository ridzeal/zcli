# zCLI — Developer Setup CLI

> **One tool to go from zero to productive on any machine.**

zCLI is a Rust CLI that automates developer environment setup. Instead of spending hours manually configuring tools, dotfiles, agents, and dev infrastructure on every new machine, zCLI installs everything from proven profiles in one command.

## Vision

Fresh machine → productive developer in minutes, not hours. zCLI grows as a collection of setup modules covering the full developer experience:

- **AI workspaces** — coding agents, skills, directives, cross-platform symlinks
- **Dotfiles** — shell, git, tmux, editor configs
- **Dev infrastructure** — Docker, reverse proxies, tunnels, firewall rules
- **Project scaffolding** — language/framework starters with sane defaults
- **Anything repetitive** — if you set it up more than once, zCLI should automate it

## Initial Module: AI Workspace Setup

The first module replicates a proven AI coding agent workspace on any fresh VPS or local machine. It installs and wires up everything needed for AI-assisted development.

- **Platform-agnostic `.agents` directory** — single source of truth at `~/.agents/`, symlinked to `~/.claude/`, `~/.qwen/`, `~/.pi/`
- **Agent provisioning** — install 16 pre-configured agents with model routing
- **Skills installation** — dev skills, code review, token compression, dev-server lifecycle
- **Cognitive safeguards** — AGENTS.md, orchestrator rules, anti-pattern guardrails
- **Hook & plugin wiring** — session hooks, usage tracking, status line, aliases
- **One-shot VPS playbook** — fresh machine → full AI dev workspace in one command

## What Gets Installed

The `ai-workspace` profile mirrors a battle-tested setup:

### Agents (16 active)

| Agent | Model | Purpose |
|-------|-------|---------|
| `backend-developer` | sonnet | Server APIs, microservices, databases |
| `code-reviewer` | opus | Code quality, security, best practices |
| `database-administrator` | sonnet | DB performance, schema, migrations |
| `dev-runner` | haiku | Docker Compose lifecycle, UAT iteration |
| `fixer` | sonnet | Bug investigation, root cause, minimal fix |
| `frontend` | — | UI/UX, React/Next.js, responsive layouts |
| `golang-pro` | sonnet | Go expertise, concurrency, patterns |
| `infra-ops` | sonnet | Cloudflare tunnels, Nginx, nftables, VPS |
| `obsidian-keeper` | haiku | Obsidian vault lookups, file ops, Git |
| `performance-engineer` | sonnet | Profiling, bottlenecks, optimization |
| `researcher` | sonnet | Deep investigation, cross-referencing |
| `security-auditor` | opus | Vulnerability assessment, compliance |
| `sre` | — | CI/CD, infrastructure-as-code, deployment |
| `system-architect` | opus | Architecture decisions, design patterns |
| `task-orchestrator` | opus | Multi-agent coordination, delegation |
| `test-automator` | sonnet | Test frameworks, implementation |

### Skills

| Skill | Trigger |
|-------|---------|
| `caveman` | Ultra-compressed communication (~75% token savings) |
| `caveman-commit` | Conventional commit message compression |
| `caveman-compress` | Memory file compression |
| `caveman-review` | One-line PR review comments |
| `caveman-stats` | Real token usage display |
| `cavecrew` | Subagent delegation framework |
| `agent-creator` | Create new agent definitions |
| `skill-creator` | Create new skill definitions |
| `cloudflare-tunnel` | Tunnel route & DNS management |
| `orc-dev` | Orc dev server lifecycle |
| `plantation-dev` | Dolibarr plantation module dev stack |
| `sso2-dev` | SSO2 OAuth2 dev server lifecycle |
| `sso2-uat-test` | Assisted UAT testing |

### Platform Integration

```
~/.agents/AGENTS.md        ← single source of truth (edit only this)
~/.claude/CLAUDE.md        → symlink → ~/.agents/AGENTS.md
~/.qwen/memory.md          → symlink → ~/.agents/AGENTS.md
~/.claude/agents/          → symlink → ~/.agents/agents/
~/.claude/skills/          → symlink → ~/.agents/skills/
~/.qwen/agents/            → symlink → ~/.agents/agents/
~/.qwen/skills/            → symlink → ~/.agents/skills/
```

## Quick Start

```bash
# Install a profile
zcli install ai-workspace
zcli install dotfiles

# Preview what would be installed
zcli install ai-workspace --dry-run
zcli install dotfiles --dry-run

# Force overwrite existing files/symlinks
zcli install dotfiles --force
```

## Planned Modules

| Module | Status | Purpose |
|--------|--------|---------|
| `ai-workspace` | In development | AI agents, skills, directives, cross-platform symlinks |
| `dotfiles` | In development | Shell, git, tmux, editor configs — symlink-managed |
| `infra` | Planned | Docker, Nginx, nftables, Cloudflare tunnels |
| `scaffold` | Planned | Project starters for Go, Rust, Next.js |
| `profile` | Planned | Manage, swap, and version setup profiles |

> **Rule of thumb**: if you set something up more than once, it belongs in zCLI.

## Project Structure

```
zcli/
├── src/
│   ├── main.rs              # CLI entry point
│   ├── cli.rs               # Argument parsing (clap)
│   ├── commands/
│   │   ├── mod.rs
│   │   └── install.rs       # Generic profile install orchestration
│   ├── config/
│   │   ├── mod.rs
│   │   └── workspace.rs     # Profile registry, symlink definitions
│   ├── utils/
│   │   ├── mod.rs
│   │   ├── fs.rs            # home_dir(), tree copy, dry-run listing
│   │   └── symlinks.rs      # Symlink creation logic
│   ├── error.rs             # Result type alias
│   └── output.rs            # Terminal output helpers
├── profiles/                 # Embedded profile content (include_dir!)
│   ├── ai-workspace/        # AI agents, skills, directives
│   │   ├── agents/
│   │   ├── skills/
│   │   ├── AGENTS.md
│   │   └── REFERENCES.md
│   └── dotfiles/            # Shell, git, tmux, editor configs
│       ├── editor/
│       ├── git/
│       ├── shell/
│       └── tmux/
├── scripts/                  # Helper scripts
├── plan/                     # Development phase plans
├── justfile                  # Just task runner
├── Cargo.toml
└── README.md
```

## Tech Stack

- **Language**: Rust
- **CLI framework**: `clap`
- **Config**: `serde` + TOML
- **Filesystem**: `fs_extra`, `symlink`
- **Templates**: `include_dir!` macro for embedding profiles

## Design Principles

1. **Idempotent** — running any install command twice produces the same result, no corruption
2. **Non-destructive** — never overwrite user customizations without explicit flag
3. **Dry-run first** — `--dry-run` shows exact plan before any filesystem changes
4. **Modular** — install only what you need, each module is independent
5. **Profile-based** — proven configurations packaged as swappable profiles
6. **Transparent** — all installed files are human-readable, no magic binaries
7. **Extensible** — adding a new module follows the same pattern as existing ones

## License

MIT
