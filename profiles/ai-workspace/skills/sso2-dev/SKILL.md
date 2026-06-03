---
name: sso2-dev
description: Start SSO2 stack (Docker Compose), seed data, tail logs, standby for manual UAT feedback. One-command dev workflow for the Go OAuth2 auth server.
version: 1.0.0
---

# SSO2 Dev Workflow

Starts the full SSO2 Docker stack, seeds OAuth clients, tails logs, and stands by for manual browser testing feedback.

## When to Use

- User says "sso2 dev", "start sso2", "test sso2 ui", "/sso2-dev"
- User wants to manually test SSO2 UI flows in browser

## Workflow

### Step 1: Start the Stack

```bash
just sso2-docker-up
just sso2-docker-seed
```

Wait for healthy:

```bash
sleep 3 && curl -s http://localhost:7101/health
# Expected: {"status":"ok","database":"connected"}
```

### Step 2: Report Status

Tell user:

- **SSO2 Server**: <http://localhost:7101>
- **MailHog UI**: <http://localhost:8025>
- **Logs**: `just sso2-docker-logs` (or `docker logs sso2-server --tail 30`)

### Step 3: Standby for Feedback

Wait for user to test in browser and report feedback. Common patterns:

- **"Page not loading / 502"** → `docker restart sso2-nginx` (nginx DNS cache issue), then recheck
- **"Rate limited"** → `DISABLE_RATE_LIMIT=1` is set in docker-compose; if not, restart stack
- **"Change X"** → Edit template/Go code, then `just sso2-docker-restart`
- **"Next iteration"** → User is ready for next feature
- **"Stop"** → `just sso2-docker-down`

### Step 4: Check Logs On Demand

```bash
docker logs sso2-server --tail 30
# or
just sso2-docker-logs
```

### Step 5: Clean Up

When done:

```bash
just sso2-docker-down
```

## Quick Reference

### Restart Stack (after code change)

```bash
just sso2-docker-restart
just sso2-docker-seed
sleep 3 && curl -s http://localhost:7101/health
```

### Rebuild Only (Go code change)

```bash
just sso2-docker-restart
```

### Reset Everything (clear DB)

```bash
just sso2-docker-clean
just sso2-docker-up
just sso2-docker-seed
```

### Run Automated Tests

```bash
just sso2-docker-test      # API flow test
SSO2_URL=http://localhost:7102 npx playwright test tests/e2e/sso2-ui-flow.spec.ts --project=sso2  # UI tests
```

## Project Context

- **Location**: `/home/riadhi/ZealStack/apps/sso2/`
- **Stack**: Go (single binary) + PostgreSQL + Nginx + MailHog
- **Ports**: 7101 (SSO2 via nginx), 7102 (SSO2 direct), 5433 (PostgreSQL), 8025 (MailHog UI), 1025 (MailHog SMTP)
- **Templates**: `apps/sso2/templates/*.html`
- **Go code**: `apps/sso2/cmd/server/main.go`, `apps/sso2/internal/`
- **Nginx config**: `apps/sso2/nginx.conf`
- **Docker compose**: `apps/sso2/docker-compose.yml`

## Key Endpoints

| Method | Path | Purpose |
|--------|------|---------|
| GET | `/login` | Login page |
| POST | `/login` | Authenticate |
| GET | `/register` | Registration page |
| POST | `/register` | Create account |
| GET | `/verify-email?token=X` | Verify email |
| GET | `/forgot-password` | Forgot password page |
| POST | `/forgot-password` | Request reset |
| GET | `/reset-password?token=X` | Reset password page |
| POST | `/reset-password` | Set new password |
| GET | `/authorize?...` | OAuth2 authorize |
| POST | `/authorize/consent` | User consent |
| POST | `/token` | Exchange code for tokens |
| POST | `/logout` | Revoke session |
| POST | `/introspect` | Validate token |
| GET | `/health` | Health check |

## Known Issues

- **Nginx 502 after container restart**: Nginx caches upstream DNS. Fix: `docker restart sso2-nginx`
- **Rate limiting during tests**: `DISABLE_RATE_LIMIT=1` is set in docker-compose for testing
