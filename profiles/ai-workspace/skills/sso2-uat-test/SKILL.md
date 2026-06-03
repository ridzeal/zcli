---
name: sso2-uat-test
description: This skill should be used when running assisted manual UAT testing of the SSO2 Go OAuth2 server. Starts the Docker stack, monitors logs, and iterates based on user feedback during browser testing.
version: 1.0.0
---

# SSO2 Assisted UAT Testing

## What This Skill Does

Starts the SSO2 Docker stack (postgres + sso2 + mailhog + nginx), tails logs for the agent to monitor, and iterates on fixes based on user feedback during manual browser testing.

## When to Use This Skill

- User says "test sso2", "run uat", "assisted test", "manual test sso2"
- User wants to browser-test the SSO2 UI while the agent watches logs
- User reports issues during manual testing that need log investigation

## Workflow

### Step 1: Start the Stack

```bash
cd /home/riadhi/ZealStack/apps/sso2
docker compose down -v 2>/dev/null  # Clean slate
docker compose up -d --build
docker compose --profile seed run --rm seed  # Seed OAuth clients
```

Wait for health check:

```bash
curl -s http://localhost:7101/health | python3 -m json.tool
# Expected: {"status":"ok","database":"connected"}
```

### Step 2: Start Log Monitoring

Run logs in background so the agent can check them on demand:

```bash
docker compose logs -f --tail=0 sso2 > /tmp/sso2_uat.log 2>&1 &
echo $! > /tmp/sso2_uat_pid.txt
```

The agent can check logs at any time:

```bash
tail -50 /tmp/sso2_uat.log
```

### Step 3: Tell User Where to Test

Inform the user of these URLs:

| Service | URL |
|---------|-----|
| SSO2 UI | <http://localhost:7101/login> |
| Register | <http://localhost:7101/register> |
| MailHog | <http://localhost:8025> |

### Step 4: Wait for Feedback

The user will test in their browser and report what they see. Common feedback patterns:

- **"I registered but no email arrived"** → Check MailHog: `curl -s http://localhost:8025/api/v2/messages | python3 -m json.tool`
- **"Login failed"** → Check logs: `tail -50 /tmp/sso2_uat.log`
- **"Page not found"** → Check route registration in `cmd/server/main.go`
- **"Template error"** → Check template syntax in `templates/`
- **"Something looks wrong"** → Check logs + ask for screenshot/details

### Step 5: Iterate

Based on user feedback:

1. Check logs for errors
2. Identify the issue
3. Fix the code
4. Rebuild: `docker compose up -d --build sso2`
5. Tell user to retry

### Step 6: Clean Up

When testing is done:

```bash
kill $(cat /tmp/sso2_uat_pid.txt) 2>/dev/null
rm -f /tmp/sso2_uat.log /tmp/sso2_uat_pid.txt
docker compose down
```

## Quick Reference

### Check SSO2 Logs

```bash
docker compose logs --tail=100 sso2
```

### Check MailHog Messages

```bash
curl -s http://localhost:8025/api/v2/messages | python3 -m json.tool
```

### Rebuild Only SSO2 (fast)

```bash
docker compose up -d --build sso2
```

### Full Reset

```bash
docker compose down -v && docker compose up -d --build && docker compose --profile seed run --rm seed
```

### Verify All Services

```bash
docker compose ps
curl -s http://localhost:7101/health
curl -s http://localhost:8025/api/v2/messages | python3 -c "import sys,json; msgs=json.load(sys.stdin); print(f'{len(msgs)} emails in MailHog')"
```

## Common Issues

| Symptom | Likely Cause | Fix |
|---------|-------------|-----|
| 502 Bad Gateway | SSO2 container crashed | `docker compose logs sso2`, fix crash, rebuild |
| Template not found | `templates/` not copied in Dockerfile | Check Dockerfile has `COPY templates/` |
| No email in MailHog | SMTP connection failed | Check `SMTP_HOST=mailhog` env var |
| "email not verified" on login | Token not created in DB | Check `tokenRepo.CreateEmailVerificationToken` call |
| Consent page blank | Template data mismatch | Check `consent.html` expects same fields as handler sends |

## Project Context

- **Location**: `/home/riadhi/ZealStack/apps/sso2/`
- **Stack**: Go HTTP server, PostgreSQL, MailHog, Nginx
- **Templates**: `templates/*.html` (Go html/template)
- **Handlers**: `internal/handler/*.go`
- **Routes**: `cmd/server/main.go`
- **Config**: `internal/config/config.go`
- **Email**: `internal/email/email.go`
