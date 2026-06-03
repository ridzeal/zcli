---
name: orc-dev
description: Start Orc dev server, tail logs, standby for iteration. One-command dev workflow for AI agent orchestration platform.
version: 1.0.0
---

# Orc Dev Workflow

Starts Orc dev server, tails logs, and stands by for user feedback.

## When to Use

- User says "orc dev", "start orc", "run orc", "/orc-dev"
- User wants to test or iterate on Orc

## Workflow

### Step 1: Start the Server

```bash
cd /home/riadhi/Orc
npx tsx src/index.ts > /tmp/orc_dev.log 2>&1 &
echo $! > /tmp/orc_dev_pid.txt
```

Wait for ready:

```bash
sleep 2 && curl -s http://localhost:7201/health
# Expected: {"status":"ok"}
```

### Step 2: Report Status

Tell user:

- **URL**: <http://localhost:7201>
- **Logs**: `tail -50 /tmp/orc_dev.log`

### Step 3: Standby for Feedback

Wait for user to test in browser and report feedback. Common patterns:

- **"Page not loading"** → `curl -s http://localhost:7201/health`, check logs
- **"Change X"** → Fix code, rebuild
- **"Next iteration"** → User is ready for next feature
- **"Stop"** → Clean up

### Step 4: Check Logs On Demand

```bash
tail -50 /tmp/orc_dev.log
```

### Step 5: Clean Up

When done:

```bash
kill $(cat /tmp/orc_dev_pid.txt) 2>/dev/null
rm -f /tmp/orc_dev.log /tmp/orc_dev_pid.txt
```

## Quick Reference

### Restart Server (after code change)

```bash
kill $(cat /tmp/orc_dev_pid.txt) 2>/dev/null
cd /home/riadhi/Orc && npx tsx src/index.ts > /tmp/orc_dev.log 2>&1 &
echo $! > /tmp/orc_dev_pid.txt
sleep 2 && curl -s http://localhost:7201/health
```

### Full Reset

```bash
kill $(cat /tmp/orc_dev_pid.txt) 2>/dev/null
rm -f /tmp/orc_dev.log /tmp/orc_dev_pid.txt
cd /home/riadhi/Orc && npx tsx src/index.ts > /tmp/orc_dev.log 2>&1 &
echo $! > /tmp/orc_dev_pid.txt
```

## Project Context

- **Location**: `/home/riadhi/Orc/`
- **Stack**: Node.js + TypeScript + Express
- **Port**: 7201
- **Entry**: `src/index.ts`
