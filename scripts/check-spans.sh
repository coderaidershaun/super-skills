#!/usr/bin/env bash
# Fails when a `<x>/<y>.md` span of library/ names no file under library/ and "## Spans kept" of docs/library-map.md omits it.
# Usage: check-spans.sh
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
library="$root/library"
map="$root/docs/library-map.md"

[ -d "$library" ] || { echo "error: $library is not a folder" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT

: > "$work/kept"
if [ -r "$map" ]; then
  awk '
    /^## / { in_table = ($0 == "## Spans kept"); next }
    in_table && /^\|/ {
      split($0, cell, "|")
      span = cell[2]
      gsub(/[` \t]/, "", span)
      print span
    }
  ' "$map" > "$work/kept"
fi

# grep exits 1 when nothing matches and 2 when it cannot read a file; only 2 is an error.
grep_status=0
grep -roHE '`[a-z0-9][a-z0-9-]*/[^` ]+\.md`' -- "$library" > "$work/hits" || grep_status=$?
[ "$grep_status" -le 1 ] || { echo "error: cannot read every file of $library" >&2; exit 2; }
sort -u "$work/hits" > "$work/hits.sorted"

status=0
while IFS= read -r hit; do
  file="${hit%%:*}"
  span="${hit#*:}"
  span="${span//\`/}"
  [ -e "$library/$span" ] && continue
  grep -qxF -- "$span" "$work/kept" && continue
  echo "dead span: $span in ${file#"$root"/}"
  status=1
done < "$work/hits.sorted"

[ "$status" -eq 0 ] && echo "ok: every span names a file or is kept in the map"
exit "$status"
