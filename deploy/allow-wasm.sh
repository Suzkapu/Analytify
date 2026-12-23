#!/usr/bin/env bash
# Runs on the server. Lets the website start WebAssembly, which Rust compiles to. Everything else
# in the security policy stays as it is. Does nothing if that is already allowed.
set -euo pipefail

policy=/etc/nginx/snippets/analytify-security.conf
if sudo -n grep -Fq "'wasm-unsafe-eval'" "$policy"; then
  echo "WebAssembly is already allowed."
  exit 0
fi
if [ "$(sudo -n grep -c "script-src 'self';" "$policy")" != 1 ]; then
  echo "The security policy looks different than expected. Nothing was changed." >&2
  exit 1
fi

backup=$(mktemp)
sudo -n cat "$policy" > "$backup"
put_back() {
  sudo -n install -o root -g root -m 0644 "$backup" "$policy"
  echo "The previous security policy is back." >&2
}
trap 'put_back' ERR
sed "s/script-src 'self';/script-src 'self' 'wasm-unsafe-eval';/" "$backup" |
  sudo -n install -o root -g root -m 0644 /dev/stdin "$policy"
sudo -n nginx -t
sudo -n systemctl reload nginx
trap - ERR
rm -f "$backup"
echo "WebAssembly is allowed now."
