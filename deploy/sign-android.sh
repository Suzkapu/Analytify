#!/usr/bin/env bash
# Signs the unsigned Android packages in out/ with the key in $KEY: a private key and its
# certificate, both as PEM text. Every release needs the same key, or Android refuses the update.
# With --try any key will do, for a test that is never published.
set -euo pipefail
umask 077
keys=$(mktemp -d)
trap 'rm -rf "$keys"' EXIT
printf '%s\n' "$KEY" | tr -d '\r' > "$keys/key.pem"
openssl x509 -in "$keys/key.pem" -out "$keys/cert.pem"
# The certificate of every release so far. It is no secret, each published app contains it.
released=3583a1dc77de3419f3ba5e08317068a1e28c2947b4907306cb6f72a1d9b16a75
given=$(openssl x509 -in "$keys/cert.pem" -outform DER | sha256sum | cut -d ' ' -f 1)
if [ "${1-}" != --try ] && [ "$given" != "$released" ]; then
  echo "::error::ANDROID_SIGNING_KEY is not the key of the earlier releases. No phone could install the update." >&2
  exit 1
fi
openssl pkcs8 -topk8 -nocrypt -outform DER -in "$keys/key.pem" -out "$keys/key.pk8"
tools=$(ls -d "$ANDROID_HOME"/build-tools/3* | sort -V | tail -1)
for apk in out/*-unsigned.apk; do
  signed=${apk%-unsigned.apk}.apk
  "$tools/apksigner" sign --v4-signing-enabled false --key "$keys/key.pk8" --cert "$keys/cert.pem" --out "$signed" "$apk"
  "$tools/apksigner" verify --print-certs "$signed"
  chmod 644 "$signed"
  rm "$apk"
done
