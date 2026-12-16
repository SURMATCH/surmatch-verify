#!/bin/sh
# Install the surmatch CLI: the prebuilt binary for this platform when present, otherwise build it (needs Rust: https://rustup.rs).
set -eu
cd "$(dirname "$0")"
os=$(uname -s | tr '[:upper:]' '[:lower:]'); arch=$(uname -m)
case "$arch" in x86_64|amd64) arch=x64 ;; arm64|aarch64) arch=arm64 ;; esac
prebuilt="adapters/claude-code/dist/surmatch-$os-$arch"
if [ -f "$prebuilt" ]; then
  dest="${SURMATCH_BIN:-$HOME/.local/bin}"
  mkdir -p "$dest" && cp "$prebuilt" "$dest/surmatch" && chmod +x "$dest/surmatch"
  echo "installed: $dest/surmatch"
  case ":$PATH:" in *":$dest:"*) ;; *) echo "add $dest to your PATH" ;; esac
else
  cargo install --path cli --locked
  echo "installed: $(command -v surmatch)"
fi
# Prebuilt Python checks that [auto] DoD items can call.
mkdir -p "${SURMATCH_HOME:-$HOME/.surmatch}/checks"
cp checks/check_*.py "${SURMATCH_HOME:-$HOME/.surmatch}/checks/"
echo "checks: ${SURMATCH_HOME:-$HOME/.surmatch}/checks"
echo "agent setup: see docs/adapters.md"
