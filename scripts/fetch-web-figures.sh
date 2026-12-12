#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/assets/web-figures/chapter-09"
mkdir -p "$OUT"

fetch_verified() {
  local url="$1" destination="$2" expected_sha1="$3"
  local temporary="${destination}.download"
  if [[ -s "$destination" ]]; then
    local existing_sha1
    existing_sha1="$(sha1sum "$destination" | awk '{print $1}')"
    if [[ "$existing_sha1" == "$expected_sha1" ]]; then
      echo "Already verified: $(basename "$destination")"
      return
    fi
  fi
  echo "Downloading $(basename "$destination") from Wikimedia Commons..."
  rm -f "$temporary"
  if ! curl -fL --retry 3 --retry-delay 2 --connect-timeout 20 --max-time 180 \
      -A "HumanGeneticsReader/1.0 (offline educational app)" "$url" -o "$temporary"; then
    rm -f "$temporary"
    echo "Download failed: $url" >&2
    return 1
  fi
  local actual_sha1
  actual_sha1="$(sha1sum "$temporary" | awk '{print $1}')"
  if [[ "$actual_sha1" != "$expected_sha1" ]]; then
    rm -f "$temporary"
    echo "Checksum mismatch for $(basename "$destination")." >&2
    echo "Expected: $expected_sha1" >&2
    echo "Actual:   $actual_sha1" >&2
    return 1
  fi
  mv "$temporary" "$destination"
  echo "Verified: $(basename "$destination")"
}

fetch_verified "https://upload.wikimedia.org/wikipedia/commons/0/0b/DNA_double_helix.svg" \
  "$OUT/dna-double-helix.svg" "ab635bb551c5f4fe64702f332f2d199ae2cf3cab"
fetch_verified "https://upload.wikimedia.org/wikipedia/commons/3/33/DNA_replication_split_horizontal.svg" \
  "$OUT/replication-fork.svg" "a41333d83f07a33f8cdf53e200b673e27af69df1"
fetch_verified "https://upload.wikimedia.org/wikipedia/commons/a/ab/Polymerase_chain_reaction-en.svg" \
  "$OUT/pcr-cycle.svg" "03664fa7c3626b56d59cff48ba874f490563a552"

echo "Three checksum-verified web figures are ready for offline bundling."
