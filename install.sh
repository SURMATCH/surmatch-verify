#!/bin/sh
# Install the surmatch CLI (needs Rust: https://rustup.rs) and optionally wire this repo's git pre-commit gate.
set -eu
cd "$(dirname "$0")"
cargo install --path cli --locked
echo "installed: $(command -v surmatch)"
# Prebuilt Python checks that [auto] DoD items can call.
mkdir -p "${SURMATCH_HOME:-$HOME/.surmatch}/checks"
cp checks/check_*.py "${SURMATCH_HOME:-$HOME/.surmatch}/checks/"
echo "checks: ${SURMATCH_HOME:-$HOME/.surmatch}/checks"
echo "agent setup: see docs/adapters.md"
