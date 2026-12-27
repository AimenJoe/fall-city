#!/usr/bin/env bash
set -euo pipefail
base=${1%/}
root=$2
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
# Everything the page loads, so a new file cannot be forgotten here.
for file in $(cd "$root" && ls ./*.js ./*.wasm ./*.webmanifest icons/* | sed 's|^\./||'); do
  for attempt in {1..12}; do
    if curl -fsSL --max-time 30 "$base/$file?rev=${GITHUB_SHA:-local}" -o "$tmp" && cmp -s "$root/$file" "$tmp"; then
      echo "Verified $base/$file"
      break
    fi
    if [[ $attempt == 12 ]]; then echo "::error::$base/$file differs from build"; exit 1; fi
    sleep 5
  done
done
