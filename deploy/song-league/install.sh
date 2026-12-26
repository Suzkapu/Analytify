#!/usr/bin/env bash
# Installs the Song League next to other websites on a server with systemd and nginx, or updates it.
# Run it as root from the unpacked package: ./install.sh league.example
# ROOT is only for tests.
set -euo pipefail

address=${1:-}
if [[ ! "$address" =~ ^[a-z0-9-]+(\.[a-z0-9-]+)+$ ]]; then
  echo "Name the address without https://, for example: ./install.sh league.example" >&2
  exit 2
fi
root=${ROOT:-}
here=$(cd "$(dirname "$0")" && pwd)
home=$root/opt/song-league
if [[ ! -s "$here/server" || ! -s "$here/site/index.html" ]]; then
  echo "This package is incomplete. Build it with deploy/pack-song-league.sh." >&2
  exit 1
fi

id song-league >/dev/null 2>&1 ||
  useradd --system --no-create-home --home-dir /nonexistent --shell /usr/sbin/nologin song-league

settings=$root/etc/song-league.env
if [[ ! -e "$settings" ]]; then
  cat > "$settings" <<END
SONG_LEAGUE_DATA=/var/lib/song-league/data
SONG_LEAGUE_LISTEN=127.0.0.1:8090
SONG_LEAGUE_ADDRESS=https://$address
TZ=Europe/Vienna
END
fi
listen=$(sed -n 's/^SONG_LEAGUE_LISTEN=//p' "$settings" | tail -n 1)
listen=${listen:-127.0.0.1:8090}

# Keeps the version before, in case the new one does not start.
mkdir -p "$home/site"
rm -rf "$home/before"
if [[ -e "$home/server" ]]; then
  mkdir "$home/before"
  cp -p "$home/server" "$home/site/index.html" "$home/before/"
fi

put() {
  install -m 0755 "$1/server" "$home/server.next"
  mv -f "$home/server.next" "$home/server"
  install -m 0644 "$2" "$home/site/index.next"
  mv -f "$home/site/index.next" "$home/site/index.html"
}
# Files of older versions stay, because pages that are still open may ask for them.
cp -R "$here/site/." "$home/site.new"
rm -f "$home/site.new/index.html"
cp -R "$home/site.new/." "$home/site/"
rm -rf "$home/site.new"
chmod -R a+rX "$home/site"
put "$here" "$here/site/index.html"
install -m 0755 "$here/link.sh" "$here/backup.sh" "$home/"

mkdir -p "$root/etc/systemd/system"
install -m 0644 "$here"/song-league*.service "$here"/song-league*.timer "$root/etc/systemd/system/"
systemctl daemon-reload
systemctl enable --quiet song-league.service song-league-backup.timer
systemctl start song-league-backup.timer

answers() {
  systemctl restart song-league.service
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    sleep 1
    # Another program could answer on the same port, so the service has to run as well.
    curl -fsS --max-time 5 -o /dev/null "http://$listen/health" 2>/dev/null &&
      systemctl is-active --quiet song-league.service && return 0
  done
  return 1
}
if ! answers; then
  if [[ -d "$home/before" ]]; then
    put "$home/before" "$home/before/index.html"
    systemctl restart song-league.service
    echo "The new version does not answer. The one before is back." >&2
  else
    # Otherwise systemd would try again every few seconds.
    systemctl disable --quiet --now song-league.service song-league-backup.timer
    # What never worked is no version to go back to.
    rm -f "$home/server"
    echo "The server does not answer and is switched off again. Look at: journalctl -u song-league" >&2
  fi
  exit 1
fi

site=$root/etc/nginx/sites-available/song-league
enabled=$root/etc/nginx/sites-enabled/song-league
if [[ ! -e "$site" ]]; then
  sed "s/ADDRESS/$address/; s/LISTEN/$listen/" "$here/nginx.conf" > "$site"
  ln -sfn ../sites-available/song-league "$enabled"
  if ! nginx -t 2>/dev/null; then
    rm -f "$enabled" "$site"
    echo "nginx does not accept the new address. Its other websites stay as they were." >&2
    exit 1
  fi
  systemctl reload nginx
fi
echo "The Song League runs on this server."
