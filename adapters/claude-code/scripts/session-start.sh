#!/bin/sh
# SessionStart: put the bundled CLI on the Bash tool's PATH, and install the bundled checks
# (what install.sh does for other agents) so `[auto]` items can call ~/.surmatch/checks/*.py.
root=$(cd "$(dirname "$0")/.." && pwd)
[ -n "${CLAUDE_ENV_FILE:-}" ] && echo "export PATH=\"$root/scripts:\$PATH\"" >> "$CLAUDE_ENV_FILE"
if [ -d "$root/checks" ]; then
  dest="${SURMATCH_HOME:-$HOME/.surmatch}/checks"
  mkdir -p "$dest" && cp "$root"/checks/check_*.py "$dest/" 2>/dev/null
fi
# Starter templates: never overwrite one the user already has.
for t in "$root"/templates/*/; do
  [ -d "$t" ] || continue
  d="${SURMATCH_HOME:-$HOME/.surmatch}/templates/$(basename "$t")"
  [ -e "$d" ] || { mkdir -p "$d" && cp -R "$t". "$d/"; }
done
exit 0
