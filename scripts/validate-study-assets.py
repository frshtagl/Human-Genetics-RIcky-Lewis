#!/usr/bin/env python3
"""Validate offline chapter mindmaps and the high-yield one-liner bank."""
from collections import Counter
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
ONE_LINERS = ROOT / "content" / "one-liners.txt"
MINDMAP_SOURCE = ROOT / "assets" / "mindmaps" / "src"
MINDMAP_RENDERED = ROOT / "assets" / "mindmaps" / "rendered"
UI_FILE = ROOT / "ui" / "app-window.slint"

counts = Counter()
seen_topics = set()
seen_statements = set()
for line_number, raw in enumerate(ONE_LINERS.read_text(encoding="utf-8").splitlines(), 1):
    line = raw.strip()
    if not line or line.startswith("#"):
        continue
    if line.count("|") != 3:
        raise SystemExit(f"{ONE_LINERS}:{line_number}: expected exactly four pipe-delimited fields")
    chapter, title, topic, statement = line.split("|", 3)
    try:
        number = int(chapter)
    except ValueError as error:
        raise SystemExit(f"{ONE_LINERS}:{line_number}: invalid chapter number") from error
    if number not in range(1, 14) or not title.strip() or not topic.strip() or not statement.strip():
        raise SystemExit(f"{ONE_LINERS}:{line_number}: empty or out-of-range one-liner field")
    key = (number, topic.casefold())
    if key in seen_topics:
        raise SystemExit(f"{ONE_LINERS}:{line_number}: duplicate topic in chapter {number}: {topic}")
    seen_topics.add(key)
    statement_key = (number, re.sub(r"\\s+", " ", statement.strip()).casefold())
    if statement_key in seen_statements:
        raise SystemExit(f"{ONE_LINERS}:{line_number}: duplicate statement in chapter {number}: {statement}")
    seen_statements.add(statement_key)
    counts[number] += 1

invalid_counts = [chapter for chapter in range(1, 14) if counts[chapter] != 60]
if invalid_counts:
    raise SystemExit("Every chapter must have exactly 60 one-liners; invalid counts: " +
                     ", ".join(f"{chapter} ({counts[chapter]})" for chapter in invalid_counts))

sources = sorted(MINDMAP_SOURCE.glob("chapter-*.puml"))
if len(sources) < 20:
    raise SystemExit(f"Expected at least 20 PlantUML mindmaps; found {len(sources)}")
covered = set()
ui = UI_FILE.read_text(encoding="utf-8")
for source in sources:
    match = re.match(r"chapter-(\d{2})-", source.name)
    if not match:
        raise SystemExit(f"Mindmap filename must begin with chapter-NN: {source.name}")
    chapter = int(match.group(1))
    if chapter not in range(1, 14):
        raise SystemExit(f"Mindmap references an unknown chapter: {source.name}")
    covered.add(chapter)
    text = source.read_text(encoding="utf-8")
    if "@startmindmap" not in text or "@endmindmap" not in text:
        raise SystemExit(f"Mindmap is missing PlantUML boundaries: {source.name}")
    rendered = MINDMAP_RENDERED / f"{source.stem}.svg"
    if not rendered.is_file() or rendered.stat().st_size == 0:
        raise SystemExit(f"Rendered SVG is missing: {rendered.relative_to(ROOT)}")
    ui_path = f"../assets/mindmaps/rendered/{rendered.name}"
    if ui_path not in ui:
        raise SystemExit(f"Mindmap is not wired into the app UI: {ui_path}")

missing_chapters = sorted(set(range(1, 14)) - covered)
if missing_chapters:
    raise SystemExit(f"At least one mindmap is required for every chapter; missing: {missing_chapters}")

print(f"Validated {sum(counts.values())} unique one-liners (exactly 60 per chapter).")
print(f"Validated {len(sources)} rendered mindmaps covering all thirteen chapters.")
