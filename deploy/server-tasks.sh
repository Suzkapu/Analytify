#!/usr/bin/env bash
# The only thing the "Server tasks" workflow can run on the server. The server has a copy, owned
# by root, at /usr/local/sbin/analytify-tasks. The workflow's SSH key is tied to that copy in
# ~/.ssh/authorized_keys:
#   restrict,command="/usr/local/sbin/analytify-tasks" ssh-ed25519 ... analytify-server-tasks
# A change in the repository does nothing until someone with server access installs it again.
#
# The workflow's logs are public. Print no addresses, paths, user names or raw log lines.
set -euo pipefail
export PATH=/usr/sbin:/usr/bin:/sbin:/bin LC_ALL=C

host=analytify.dynv6.net
link=/home/ubuntu/analytify

check_site() {
  local code
  # The server can't reach its own public address, so ask nginx directly.
  code=$(curl -sS -o /dev/null -w '%{http_code}' --max-time 10 --resolve "$host:443:127.0.0.1" \
    "https://$host/" 2>/dev/null) || code="no answer"
  echo "Website: $code"
  [[ "$code" == 200 ]]
}

status() {
  local ok=0
  check_site || ok=1
  echo "nginx: $(systemctl is-active nginx || true)"
  echo "Version: $(basename "$(readlink -f "$link")" | grep -oE '^web-[0-9a-f]{40}' || echo unknown)"
  echo "Old sync service: $(systemctl is-active analytify-sync || true), $(systemctl is-enabled analytify-sync 2>/dev/null || true)"
  echo "Server $(uptime -p)"
  echo "Disk used: $(df --output=pcent / | tail -n 1 | tr -d ' ')"
  echo "Memory available: $(free -m | awk '/^Mem:/ {print $7 " of " $2 " MB"}')"
  return "$ok"
}

# Counts only: the raw lines hold visitors' addresses and what they opened.
logs() {
  echo "nginx starts, stops and reloads:"
  sudo -n journalctl -u nginx -t systemd -n 10 --no-hostname -o short-iso --no-pager
  echo
  echo "nginx errors since the last daily rotation, by level:"
  sudo -n cat /var/log/nginx/error.log |
    awk 'match($0, /\[(debug|info|notice|warn|error|crit|alert|emerg)\]/) {n[substr($0, RSTART, RLENGTH)]++}
         END {for (l in n) print n[l], l}' | sort -rn
  echo
  echo "Answers since the last daily rotation, by status code, all sites on this server:"
  sudo -n cat /var/log/nginx/access.log |
    awk -F'"' '{split($3, f, " "); if (f[1] ~ /^[1-5][0-9][0-9]$/) n[f[1]]++}
               END {for (c in n) print n[c], c}' | sort -rn
}

# nginx serves the website, so this is what a restart means here. Its other sites pause briefly too.
restart_website() {
  if ! sudo -n nginx -t >/dev/null 2>&1; then
    echo "The nginx configuration has an error. Nothing was restarted."
    return 1
  fi
  sudo -n systemctl restart nginx
  sleep 2
  echo "nginx: $(systemctl is-active nginx || true)"
  check_site
}

case "${SSH_ORIGINAL_COMMAND:-}" in
  status) status ;;
  logs) logs ;;
  restart-website) restart_website ;;
  *) echo "Unknown task. Allowed: status, logs, restart-website" >&2; exit 2 ;;
esac
