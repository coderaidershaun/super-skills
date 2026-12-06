#!/bin/sh
# Records the answers of rex 0.18.0 over the frozen library: each line of requests.jsonl goes to
# `rex skills serve`, and its answer becomes one line of answers.jsonl, which the differential test reads.

# A request is {id, covers, from, tool, arguments} and may have cursor_from: the id of an earlier
# request, whose first result gives its cursor. An answer line is {id, is_error, answer}, where answer
# is the text of the tool result as rex wrote it, so a second run writes the same bytes.
# Needs rex 0.18.0 and jq 1.7 or later, which keeps large integers such as a limit of 2^64 - 1.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
requests="$here/requests.jsonl"
answers="$here/answers.jsonl"
partial="$answers.partial"

rex_version=$(rex --version)
if [ "$rex_version" != "rex 0.18.0" ]; then
    echo "error: record.sh needs rex 0.18.0 on PATH, found: $rex_version" >&2
    exit 1
fi
if ! command -v jq >/dev/null; then
    echo "error: record.sh needs jq on PATH" >&2
    exit 1
fi

initialize='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"record","version":"1"}}}'
initialized='{"jsonrpc":"2.0","method":"notifications/initialized"}'

: >"$partial"
while IFS= read -r request <&3; do
    id=$(printf '%s\n' "$request" | jq -r '.id')
    tool=$(printf '%s\n' "$request" | jq -r '.tool')
    cursor_from=$(printf '%s\n' "$request" | jq -r '.cursor_from // empty')
    if [ -n "$cursor_from" ]; then
        cursor=$(jq -r --arg id "$cursor_from" 'select(.id == $id) | .answer.results[0].cursor' "$partial")
        arguments=$(printf '%s\n' "$request" | jq -c --arg cursor "$cursor" '.arguments + {cursor: $cursor}')
    else
        arguments=$(printf '%s\n' "$request" | jq -c '.arguments')
    fi
    call=$(printf '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"%s","arguments":%s}}' "$tool" "$arguments")

    reply=$(printf '%s\n%s\n%s\n' "$initialize" "$initialized" "$call" |
        (cd "$here" && rex skills serve --library ./library) |
        jq -c 'select(.id == 2)')
    is_error=$(printf '%s\n' "$reply" | jq -er '.result.isError | select(type == "boolean") | tostring')
    text=$(printf '%s\n' "$reply" | jq -er '.result.content[0].text')

    printf '{"id":"%s","is_error":%s,"answer":%s}\n' "$id" "$is_error" "$text" >>"$partial"
done 3<"$requests"
mv "$partial" "$answers"
