# ── Shell aliases ─────────────────────────────────────────

# Navigation
alias ..='cd ..'
alias ...='cd ../..'
alias ....='cd ../../..'

# Git
alias gs='git status'
alias gc='git commit'
alias gp='git push'
alias gl='git log --oneline --graph --decorate -20'
alias gd='git diff'
alias gco='git checkout'
alias gb='git branch -vv'

# System
alias la='ls -la --color=auto'
alias ll='ls -l --color=auto'
alias duh='du -sh * | sort -h'

# Dev
alias dc='docker compose'
alias dcl='docker compose logs -f'
alias dcb='docker compose build'
alias dcu='docker compose up -d'
alias dcd='docker compose down'
