#!/usr/bin/env bash
# Build a source package without duplicate licence files from python/.
# Usage: build_sdist.sh <output folder>
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 <output folder>" >&2; exit 2; }
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=$(mkdir -p "$1" && cd "$1" && pwd)
park=$(mktemp -d "${TMPDIR:-/tmp}/python-sdist-licences.XXXXXX")
cd "$repo"
moved=()
created_root=()
restore() {
  local status=$?
  trap - EXIT
  local file
  for file in "${created_root[@]}"; do
    mv "$repo/$file" "$repo/python/$file" || status=1
  done
  for file in "${moved[@]}"; do
    local generated=0
    local created
    for created in "${created_root[@]}"; do
      [ "$file" != "$created" ] || generated=1
    done
    if [ "$generated" -eq 0 ]; then
      mv "$park/$file" "$repo/python/$file" || status=1
    fi
  done
  rmdir "$park" || status=1
  exit "$status"
}
trap restore EXIT
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -f "python/$file" ]; then
    mv "python/$file" "$park/$file"
    moved+=("$file")
    if [ ! -f "$file" ]; then
      mv "$park/$file" "$file"
      created_root+=("$file")
    fi
  fi
done
cd python
"${MATURIN:-maturin}" sdist --out "$out"
