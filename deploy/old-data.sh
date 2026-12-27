#!/usr/bin/env bash
# Reads the database of the previous Analytify, which it can't change, and hands everything over to
# the new server. The workflow "Old data" runs it. Only counts are printed, because the log is
# public.
set -euo pipefail
umask 077

here=$(cd "$(dirname "$0")" && pwd)
project=tmmhylpexbubyznlizfs
file=$(mktemp)
trap 'rm -f "$file"' EXIT
export PGPASSWORD=$DATABASE_PASSWORD PGSSLMODE=require PGCONNECT_TIMEOUT=20
for number in 0 1; do
  database="host=aws-$number-eu-west-1.pooler.supabase.com port=5432 dbname=postgres user=postgres.$project"
  if psql "$database" -qAt -v ON_ERROR_STOP=1 -f "$here/../crates/legacy/export.sql" > "$file" 2>/dev/null; then
    bash "$here/server.sh" --import "$file"
    exit
  fi
done
echo "::error::The old database could not be read. Nothing was imported."
exit 1
