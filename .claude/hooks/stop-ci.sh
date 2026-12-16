#!/usr/bin/env bash
# Claude Code Stop hook: block finishing while Rust files are changed and `just ci` fails.
set -uo pipefail

input=$(cat)
# Already continuing because of this hook: do not loop forever.
if echo "$input" | grep -q '"stop_hook_active"[[:space:]]*:[[:space:]]*true'; then
  exit 0
fi

cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0

if [ -z "$(git status --porcelain -- src Cargo.toml Cargo.lock 2>/dev/null)" ]; then
  exit 0
fi

if output=$(just ci 2>&1); then
  exit 0
fi

{
  echo "just ci failed. Fix the problems or report them honestly before finishing."
  echo "$output" | tail -n 40
} >&2
exit 2
