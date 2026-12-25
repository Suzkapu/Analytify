#!/usr/bin/env bash
# Installs the named check tools on a GitHub runner, for example: install-checks.sh typos lychee
set -euo pipefail
folder=$RUNNER_TEMP/checks
mkdir -p "$folder"
for tool in "$@"; do
  case $tool in
    cargo-deny)
      url=EmbarkStudios/cargo-deny/releases/download/0.22.3/cargo-deny-0.22.3-x86_64-unknown-linux-musl.tar.gz
      sum=f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c ;;
    cargo-mutants)
      url=sourcefrog/cargo-mutants/releases/download/v27.1.0/cargo-mutants-x86_64-unknown-linux-gnu.tar.gz
      sum=dfe6dc37d0342c891d2829b5a695aa57c2d0edecef7e7d0399a30cc6e206411e ;;
    typos)
      url=crate-ci/typos/releases/download/v1.53.0/typos-v1.53.0-x86_64-unknown-linux-musl.tar.gz
      sum=e9f7ad767336661a22b4977e929bdb8fef3d3d1ddb630e0cace651058e762681 ;;
    lychee)
      url=lycheeverse/lychee/releases/download/lychee-v0.24.2/lychee-x86_64-unknown-linux-musl.tar.gz
      sum=73657a111819a30c47c08352896796f23d64e4eb2b3ed39b6d32149241566fc5 ;;
    *) echo "Unknown tool: $tool" >&2; exit 1 ;;
  esac
  archive=$folder/$tool.tar.gz
  curl -fsSL --retry 5 --retry-all-errors "https://github.com/$url" -o "$archive"
  echo "$sum  $archive" | sha256sum --check
  mkdir -p "$folder/$tool"
  tar -xzf "$archive" -C "$folder/$tool"
  program=$(find "$folder/$tool" -name "$tool" -type f)
  chmod +x "$program"
  dirname "$program" >> "$GITHUB_PATH"
done
