#!/usr/bin/env bash
# Build a source package without duplicate licence files from python/.
# Usage: build_sdist.sh <output folder>
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 <output folder>" >&2; exit 2; }
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=$(mkdir -p "$1" && cd "$1" && pwd)
cd "$repo"
files=(LICENSE-MIT LICENSE-APACHE NOTICE)
moved=()
restore() {
  local status=$?
  trap - EXIT
  local file
  for file in "${moved[@]}"; do
    mv "$repo/$file" "$repo/python/$file" || status=1
  done
  exit "$status"
}
trap restore EXIT
for file in "${files[@]}"; do
  if [ -f "python/$file" ]; then
    mv "python/$file" "$file"
    moved+=("$file")
  fi
done
cd python
"${MATURIN:-maturin}" sdist --out "$out"
