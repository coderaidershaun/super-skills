#!/usr/bin/env bash
# Fails when a heading of an original skill file has no row under "## Headings" of docs/library-map.md.
# Usage: check-library-map.sh <super-rex path>
set -euo pipefail

[ "$#" -eq 1 ] || { echo "usage: check-library-map.sh <super-rex path>" >&2; exit 2; }
super_rex="$1"
plugin="$super_rex/plugin"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
map="$root/docs/library-map.md"

[ -d "$plugin/library" ] || { echo "error: $plugin/library is not a folder" >&2; exit 2; }
[ -r "$map" ] || { echo "error: map $map is missing or unreadable" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT

# Rows of the map as "file / heading", with \| turned back into |.
awk '
  /^## / { in_table = ($0 == "## Headings"); next }
  in_table && /^\|/ {
    line = $0
    gsub(/\\\|/, "\001", line)
    n = split(line, cell, "|")
    file = cell[2]; heading = cell[3]
    gsub(/\001/, "|", file); gsub(/\001/, "|", heading)
    gsub(/^[ \t]+|[ \t]+$/, "", file); gsub(/^[ \t]+|[ \t]+$/, "", heading)
    print file " / " heading
  }
' "$map" | sort -u > "$work/mapped"

# Headings of the original files, skipping fenced code blocks.
folders=()
for dir in "$plugin"/library/*/; do
  if [ -d "$dir" ]; then folders+=("${dir%/}"); fi
done
[ "${#folders[@]}" -gt 0 ] || { echo "error: $plugin/library holds no skill folder" >&2; exit 2; }
for name in rex-pr-review rex-simplify rex-grill-me; do
  [ -d "$plugin/skills/$name" ] || { echo "error: $plugin/skills/$name is not a folder" >&2; exit 2; }
  folders+=("$plugin/skills/$name")
done
find "${folders[@]}" -type f -name '*.md' | sort | while IFS= read -r file; do
  rel="${file#"$plugin"/}"
  awk -v rel="$rel" '
    /^[ \t]*(```|~~~)/ { fence = !fence; next }
    !fence && match($0, /^#+ /) && RLENGTH <= 7 {
      heading = substr($0, RLENGTH + 1)
      gsub(/^[ \t]+|[ \t]+$/, "", heading)
      print rel " / " heading
    }
  ' "$file"
done | sort -u > "$work/found"

comm -13 "$work/mapped" "$work/found" > "$work/missing"
if [ -s "$work/missing" ]; then
  sed 's/^/missing from map: /' "$work/missing"
  exit 1
fi
echo "ok: every heading has a row in the map"
