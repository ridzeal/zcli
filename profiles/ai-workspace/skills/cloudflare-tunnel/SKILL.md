---
name: cloudflare-tunnel
description: This skill should be used when managing Cloudflare Tunnel (cloudflared) configuration, DNS routing, and service publishing. Handles exposing local services, adding/removing tunnel routes, configuring ingress rules, and troubleshooting tunnel connectivity.
version: 1.0.0
---

# Cloudflare Tunnel Management

Manage the local `cloudflared` tunnel setup to expose services to the internet via Cloudflare's network.

## What This Skill Does

Handles the full lifecycle of publishing local services through the existing Cloudflare Tunnel (`zeal-pc`): adding routes, updating ingress config, managing DNS records, and restarting the tunnel service.

## When to Use

- "Publish this service to [domain]"
- "Add a route for [hostname] to [port]"
- "Remove [domain] from the tunnel"
- "Show tunnel config" / "List tunnel routes"
- "Tunnel is down" / "Tunnel not working"
- "Expose [service] to the internet"

## Environment

| Item | Value |
|------|-------|
| Tunnel name | `zeal-pc` |
| Tunnel ID | `fa499c16-92dd-4346-a7b3-f0ffeac2aa71` |
| System config | `/etc/cloudflared/config.yml` |
| User config | `~/.cloudflared/config.yml` |
| Credentials | `~/.cloudflared/fa499c16-92dd-4346-a7b3-f0ffeac2aa71.json` |
| Base domain | `zealhaven.net` |
| Service manager | systemd (`cloudflared.service`, runs as root) |

## Workflow

### Adding a New Route

1. **Verify the local service is running** on the target port
2. **Update the system config** `/etc/cloudflared/config.yml` — add a new ingress rule BEFORE the catch-all:

   ```yaml
   ingress:
     - hostname: <subdomain>.zealhaven.net
       service: http://localhost:<port>
     - hostname: local.zealhaven.net
       service: http://localhost:7777
     - service: http_status:404
   ```

   Rules are matched top-to-bottom. The catch-all `http_status:404` MUST be last.
3. **Create DNS route**: `cloudflared tunnel route dns zeal-pc <subdomain>.zealhaven.net`
4. **Restart the tunnel**: `sudo systemctl restart cloudflared`
5. **Verify**: `curl -s -o /dev/null -w "%{http_code}" https://<subdomain>.zealhaven.net`

### Removing a Route

1. Remove the ingress entry from `/etc/cloudflared/config.yml`
2. Delete DNS record via Cloudflare dashboard (CLI can't delete)
3. Restart: `sudo systemctl restart cloudflared`

### Listing Current Routes

```bash
cat /etc/cloudflared/config.yml
cloudflared tunnel info zeal-pc
```

## Common Operations

### Check Tunnel Status

```bash
cloudflared tunnel list                          # Show tunnels and connection count
systemctl status cloudflared                     # Service status
sudo journalctl -u cloudflared -n 50 --no-pager  # Recent logs
```

### Validate Config Before Restarting

```bash
cloudflared tunnel ingress validate              # Validate user config
# For system config, copy to temp location and validate:
cloudflared tunnel ingress validate --config /tmp/test-config.yml
```

## Troubleshooting

### Tunnel won't start after config change

- **YAML indentation is critical** — use spaces (2), not tabs
- Each ingress entry must have `hostname:` and `service:` on separate lines
- The catch-all rule (`- service: http_status:404`) must exist and be last
- Validate with `cloudflared tunnel ingress validate`
- Check logs: `sudo journalctl -u cloudflared -n 50 --no-pager`

### DNS resolves but returns 502

- The local service isn't running or not listening on the configured port
- Check service is bound to `localhost` or `0.0.0.0` (not a specific interface)
- Verify: `curl -s http://localhost:<port>/ | head -3`

### DNS record not resolving

- Route may not have been created: `cloudflared tunnel route dns zeal-pc <hostname>`
- Propagation takes a few seconds
- Check: `dig <hostname> +short`

### Config file mismatch

The tunnel runs as a **system service** reading from `/etc/cloudflared/config.yml`. The user config at `~/.cloudflared/config.yml` is NOT used by the running service. Always edit the system config with sudo.

## Important Notes

- Always edit `/etc/cloudflared/config.yml` (requires sudo), NOT `~/.cloudflared/config.yml`
- The catch-all rule (`- service: http_status:404`) must always be the LAST ingress entry
- `cloudflared tunnel route dns` only creates records — to delete, use the Cloudflare dashboard
- All services are automatically HTTPS via Cloudflare (no cert setup needed)
- The tunnel runs as root via systemd, so config changes require `sudo`
