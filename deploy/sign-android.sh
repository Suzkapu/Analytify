#!/usr/bin/env bash
# Signs the unsigned Android packages in out/ with the key in $KEY: a private key and its
# certificate, both as PEM text. Every release needs the same key, or Android refuses the update.
set -euo pipefail
umask 077
keys=$(mktemp -d)
trap 'rm -rf "$keys"' EXIT
printf '%s\n' "$KEY" | tr -d '\r' > "$keys/key.pem"
openssl pkcs8 -topk8 -nocrypt -outform DER -in "$keys/key.pem" -out "$keys/key.pk8"
openssl x509 -in "$keys/key.pem" -out "$keys/cert.pem"
tools=$(ls -d "$ANDROID_HOME"/build-tools/3* | sort -V | tail -1)
for apk in out/*-unsigned.apk; do
  signed=${apk%-unsigned.apk}.apk
  "$tools/apksigner" sign --v4-signing-enabled false --key "$keys/key.pk8" --cert "$keys/cert.pem" --out "$signed" "$apk"
  "$tools/apksigner" verify --print-certs "$signed"
  chmod 644 "$signed"
  rm "$apk"
done
