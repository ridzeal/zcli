---
name: plantation-dev
description: Start plantation module dev stack (Docker Compose), monitor logs, stand by for manual UAT feedback. One-command dev workflow for the Dolibarr palm oil plantation module.
version: 1.0.0
---

# Plantation Module Dev/UAT

## What This Skill Does

Starts Dolibarr + MariaDB + Adminer stack, tails logs for monitoring, stands by while user does manual browser testing of the plantation module. Iterates on fixes based on feedback.

## When to Use

- User says "test plantation", "run plantation", "plantation dev", "uat plantation"
- User wants to browser-test the plantation module while agent watches logs
- User reports issues during manual testing

## Workflow

### Step 1: Start the Stack

```bash
cd /home/riadhi/ERP
docker compose up -d
```

Wait for DB healthy:

```bash
docker compose exec mariadb healthcheck.sh --connect --innodb_initialized
```

If already running, restart to pick up module changes:

```bash
docker compose restart dolibarr
```

### Step 2: Start Log Monitoring

```bash
docker compose logs -f --tail=0 dolibarr > /tmp/plantation_dev.log 2>&1 &
echo $! > /tmp/plantation_dev_pid.txt
```

Check logs anytime:

```bash
tail -50 /tmp/plantation_dev.log
```

### Step 3: Tell User Where to Test

| Service | URL |
|---------|-----|
| Dolibarr | <http://localhost:8080> |
| Adminer | <http://localhost:8081> |
| Login | admin / admin123 |

Plantation module should appear in top menu after enabling it at **Home → Setup → Modules/Application**.

### Step 4: Wait for Feedback

Common feedback patterns:

- **"Module not showing in menu"** → Check module descriptor: `plantation/core/modules/modPlantation.class.php`
- **"SQL error on table"** → Check SQL files not loaded: `plantation/sql/llx_plantation_*.sql`
- **"Page blank/500"** → Check PHP errors: `docker compose exec dolibarr tail -50 /var/www/html/documents/dolibarr.log`
- **"Permission denied"** → Check rights defined in module descriptor
- **"Something looks wrong"** → Check logs + ask for screenshot

### Step 5: Iterate

Based on user feedback:

1. Check logs: `tail -50 /tmp/plantation_dev.log`
2. Check Dolibarr log: `docker compose exec dolibarr tail -50 /var/www/html/documents/dolibarr.log`
3. Identify issue
4. Fix code in `./plantation/`
5. Restart: `docker compose restart dolibarr`
6. Tell user to retry

### Step 6: Clean Up

```bash
kill $(cat /tmp/plantation_dev_pid.txt) 2>/dev/null
rm -f /tmp/plantation_dev.log /tmp/plantation_dev_pid.txt
```

Stack stays running (use `just stop` to tear down).

## Quick Reference

### Restart Dolibarr (picks up module changes)

```bash
docker compose restart dolibarr
```

### Check Dolibarr Error Log

```bash
docker compose exec dolibarr tail -100 /var/www/html/documents/dolibarr.log
```

### Check Module Files

```bash
ls -la /home/riadhi/ERP/plantation/
```

### Full Reset (fresh DB)

```bash
docker compose down -v
docker compose up -d
```

### Verify Stack

```bash
docker ps -a --filter "name=dolibarr" --format "table {{.Names}}\t{{.Status}}\t{{.Ports}}"
```

## Common Issues

| Symptom | Likely Cause | Fix |
|---------|-------------|-----|
| Module not in list | Missing modPlantation class | Check `plantation/core/modules/modPlantation.class.php` exists |
| Table not found | SQL not executed | Manually run SQL via Adminer or module activation |
| 500 error | PHP syntax error in module | Check `docker compose exec dolibarr tail -50 /var/www/html/documents/dolibarr.log` |
| Blank page | Fatal PHP error | Enable `display_errors` (already on in compose) + check log |
| Changes not visible | Module cached | Restart container: `docker compose restart dolibarr` |
| Volume stale | Old module files in named volume | `docker compose down -v && docker compose up -d` |

## Project Context

- **Location**: `/home/riadhi/ERP/`
- **Stack**: Dolibarr (PHP ERP), MariaDB 10.11, Adminer
- **Module**: `plantation/` — palm oil plantation management
- **Docker Compose**: `docker-compose.yml` in project root
- **Module mounted at**: `/var/www/html/custom/plantation` (bind mount, edits reflect immediately after restart)
- **SQL tables**: `llx_plantation_estate`, `llx_plantation_division`, `llx_plantation_block`, etc.
