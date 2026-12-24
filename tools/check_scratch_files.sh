#!/usr/bin/env bash
# Fails when a tracked file is a scratch, build or compiled output. With no arguments it reads
# `git ls-files`; in a copy without git it walks the tree and leaves out target/.
# Usage: tools/check_scratch_files.sh [path ...]
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "$#" -gt 0 ]; then
  listing=$(printf '%s\n' "$@")
elif git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  listing=$(git ls-files)
else
  listing=$(find . -path ./target -prune -o -type f -print | sed 's#^\./##')
fi
bad=$(printf '%s\n' "$listing" | grep -E '(\.orig$|\.tmp$|(^|/)\.grok-write-|(^|/)\.scratch[^/]*/|(^|/)perl/blib/|(^|/)perl/pm_to_blib$|(^|/)perl/MYMETA\.|(^|/)python/build/|(^|/)obj/|\.(o|so|a|dll|exe|class|pyc)$)' || true)
if [ -n "$bad" ]; then
  printf 'check_scratch_files: ERROR: tracked scratch or build files:\n%s\n' "$bad" >&2
  exit 1
fi
echo "check_scratch_files: no tracked scratch or build files"
