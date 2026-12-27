#!/usr/bin/env bash
# Installs the server for sync and collecting next to the website, or updates it. Run it as root
# from the unpacked package. The service of the previous Analytify is called analytify-sync and is
# not touched. ROOT is only for tests.
set -euo pipefail

root=${ROOT:-}
here=$(cd "$(dirname "$0")" && pwd)
home=$root/opt/analytify-server
nginx=$root/etc/nginx
if [[ ! -s "$here/server" ]]; then
  echo "This package is incomplete." >&2
  exit 1
fi

shopt -s nullglob
websites=()
for site in "$nginx"/sites-enabled/* "$nginx"/conf.d/*.conf; do
  if grep -Eq '^\s*server_name[^;]*\sanalytify\.dynv6\.net[ ;]' "$site"; then
    websites+=("$(readlink -f "$site")")
  fi
done
if (( ${#websites[@]} != 1 )); then
  echo "There has to be one website for Analytify, but there are ${#websites[@]}." >&2
  exit 1
fi
website=${websites[0]}

id analytify-server >/dev/null 2>&1 ||
  useradd --system --no-create-home --home-dir /nonexistent --shell /usr/sbin/nologin analytify-server

settings=$root/etc/analytify-server.env
if [[ ! -e "$settings" ]]; then
  cat > "$settings" <<END
ANALYTIFY_DATA=/var/lib/analytify-server/data
ANALYTIFY_LISTEN=127.0.0.1:8091
TZ=Europe/Vienna
END
fi
listen=$(sed -n 's/^ANALYTIFY_LISTEN=//p' "$settings" | tail -n 1)
listen=${listen:-127.0.0.1:8091}

# Keeps the version before, in case the new one does not start.
mkdir -p "$home"
rm -f "$home/before"
[[ ! -e "$home/server" ]] || cp -p "$home/server" "$home/before"
put() {
  install -m 0755 "$1" "$home/server.next"
  mv -f "$home/server.next" "$home/server"
}
put "$here/server"
install -m 0755 "$here/import.sh" "$here/backup.sh" "$home/"

mkdir -p "$root/etc/systemd/system"
install -m 0644 "$here"/analytify-server*.service "$here"/analytify-server*.timer "$root/etc/systemd/system/"
systemctl daemon-reload
systemctl enable --quiet analytify-server.service analytify-server-backup.timer
systemctl start analytify-server-backup.timer

answers() {
  systemctl restart analytify-server.service
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    sleep 1
    # Another program could answer on the same port, so the service has to run as well.
    curl -fsS --max-time 5 -o /dev/null "http://$listen/health" 2>/dev/null &&
      systemctl is-active --quiet analytify-server.service && return 0
  done
  return 1
}
if ! answers; then
  if [[ -e "$home/before" ]]; then
    put "$home/before"
    systemctl restart analytify-server.service
    echo "The new version does not answer. The one before is back." >&2
  else
    # Otherwise systemd would try again every few seconds.
    rm -f "$home/server"
    echo "The server does not answer and is switched off again. Look at: journalctl -u analytify-server" >&2
    systemctl disable --quiet --now analytify-server.service analytify-server-backup.timer
  fi
  exit 1
fi

# Only now does the website send anyone there.
keep=$(mktemp -d)
trap 'rm -rf "$keep"' EXIT
snippet=$nginx/snippets/analytify-server.conf
limits=$nginx/conf.d/analytify-server.conf
mkdir -p "$nginx/snippets" "$nginx/conf.d"
cp -p "$website" "$keep/website"
[[ ! -e "$snippet" ]] || cp -p "$snippet" "$keep/snippet"
[[ ! -e "$limits" ]] || cp -p "$limits" "$keep/limits"
back() {
  cat "$keep/website" > "$website"
  if [[ -e "$keep/snippet" ]]; then cp -p "$keep/snippet" "$snippet"; else rm -f "$snippet"; fi
  if [[ -e "$keep/limits" ]]; then cp -p "$keep/limits" "$limits"; else rm -f "$limits"; fi
}

sed "s/LISTEN/$listen/" "$here/nginx.conf" > "$snippet"
install -m 0644 "$here/limits.conf" "$limits"
if ! grep -Fq 'snippets/analytify-server.conf;' "$website"; then
  sed -E '/^\s*server_name[^;]*\sanalytify\.dynv6\.net[ ;]/a\    include /etc/nginx/snippets/analytify-server.conf;' \
    "$keep/website" > "$website"
fi
if ! nginx -t 2>/dev/null; then
  back
  echo "nginx does not accept the new settings. The website stays as it was." >&2
  exit 1
fi
systemctl reload nginx
echo "The server for sync and collecting runs."
