#!/bin/sh
# Install the surmatch CLI: the prebuilt binary for this platform when present, otherwise build it (needs Rust: https://rustup.rs).
set -eu
cd "$(dirname "$0")"
os=$(uname -s | tr '[:upper:]' '[:lower:]'); arch=$(uname -m)
case "$arch" in x86_64|amd64) arch=x64 ;; arm64|aarch64) arch=arm64 ;; esac
ext=""; case "$os" in mingw*|msys*|cygwin*) os=windows; ext=.exe ;; esac
prebuilt="adapters/claude-code/dist/surmatch-$os-$arch$ext"
if [ -f "$prebuilt" ]; then
  dest="${SURMATCH_BIN:-$HOME/.local/bin}"
  mkdir -p "$dest" && cp "$prebuilt" "$dest/surmatch$ext" && chmod +x "$dest/surmatch$ext"
  echo "installed: $dest/surmatch$ext"
  case ":$PATH:" in *":$dest:"*) ;; *) echo "add $dest to your PATH" ;; esac
else
  cargo install --path cli --locked
  echo "installed: $(command -v surmatch)"
fi
# Prebuilt Python checks that [auto] DoD items can call.
mkdir -p "${SURMATCH_HOME:-$HOME/.surmatch}/checks"
cp checks/check_*.py "${SURMATCH_HOME:-$HOME/.surmatch}/checks/"
echo "checks: ${SURMATCH_HOME:-$HOME/.surmatch}/checks"
# Starter templates: never overwrite one the user already has.
for t in templates/*/; do
  d="${SURMATCH_HOME:-$HOME/.surmatch}/templates/$(basename "$t")"
  [ -e "$d" ] || { mkdir -p "$d" && cp -R "$t". "$d/"; }
done
echo "templates: ${SURMATCH_HOME:-$HOME/.surmatch}/templates"
echo "agent setup: see docs/adapters.md"
