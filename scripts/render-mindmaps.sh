#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="1.2026.10"
EXPECTED_SHA256="e9bc9e6b2eb715e8c0c929f3dcb5fc1923be13f37599b09c293c66d354e88686"
JAR="${PLANTUML_JAR:-${TMPDIR:-/tmp}/plantuml-${VERSION}.jar}"
SOURCE_DIR="$ROOT/assets/mindmaps/src"
OUTPUT_DIR="$ROOT/assets/mindmaps/rendered"

command -v java >/dev/null 2>&1 || { echo "Java 17+ is required to render PlantUML mindmaps." >&2; exit 1; }
command -v curl >/dev/null 2>&1 || { echo "curl is required to download PlantUML." >&2; exit 1; }
command -v sha256sum >/dev/null 2>&1 || { echo "sha256sum is required to verify PlantUML." >&2; exit 1; }

mkdir -p "$OUTPUT_DIR"
shopt -s nullglob
sources=("$SOURCE_DIR"/*.puml)
if (("${#sources[@]}" == 0)); then
  echo "No PlantUML mindmap sources found; keeping committed SVG assets."
  exit 0
fi

if [[ ! -s "$JAR" ]]; then
  echo "Downloading PlantUML $VERSION..."
  curl -fsSL --retry 3 --retry-delay 2 \
    "https://github.com/plantuml/plantuml/releases/download/v${VERSION}/plantuml-${VERSION}.jar" \
    -o "$JAR"
fi

actual_sha256="$(sha256sum "$JAR" | awk '{print $1}')"
if [[ "$actual_sha256" != "$EXPECTED_SHA256" ]]; then
  echo "PlantUML checksum mismatch; refusing to use the downloaded renderer." >&2
  exit 1
fi

for source in "${sources[@]}"; do
  echo "Rendering $(basename "$source")"
  java -Djava.awt.headless=true -jar "$JAR" -tsvg -charset UTF-8 -o "$OUTPUT_DIR" "$source"
  output="$OUTPUT_DIR/$(basename "${source%.puml}").svg"
  [[ -s "$output" ]] || { echo "PlantUML did not create $output" >&2; exit 1; }
  if grep -qi "Syntax Error" "$output"; then
    echo "PlantUML reported a syntax error in $source" >&2
    exit 1
  fi
done

echo "PlantUML SVG mindmaps are ready in assets/mindmaps/rendered/."
