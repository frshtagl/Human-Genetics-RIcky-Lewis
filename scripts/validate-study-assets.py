#!/usr/bin/env python3
"""Validate offline study chapters, mindmaps, one-liners and explained MCQs."""
from collections import Counter
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
ONE_LINERS = ROOT / "content" / "one-liners.txt"
MINDMAP_SOURCE = ROOT / "assets" / "mindmaps" / "src"
MINDMAP_RENDERED = ROOT / "assets" / "mindmaps" / "rendered"
UI_FILE = ROOT / "ui" / "app-window.slint"
MCQS = ROOT / "content" / "mcqs.txt"

counts = Counter()
seen_topics = set()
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
    counts[number] += 1

missing = [chapter for chapter in range(1, 14) if counts[chapter] < 40]
if missing:
    raise SystemExit("Every chapter must have at least 40 one-liners; deficient chapters: " +
                     ", ".join(f"{chapter} ({counts[chapter]})" for chapter in missing))

sources = sorted(MINDMAP_SOURCE.glob("chapter-*.puml"))
if len(sources) < 28:
    raise SystemExit(f"Expected at least 28 PlantUML mindmaps; found {len(sources)}")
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


mcq_counts = Counter()
seen_questions = set()
for line_number, raw in enumerate(MCQS.read_text(encoding="utf-8").splitlines(), 1):
    line = raw.strip()
    if not line or line.startswith("#"):
        continue
    if line.count("|") != 10:
        raise SystemExit(f"{MCQS}:{line_number}: expected eleven pipe-delimited fields")
    chapter, title, topic_group, topic, question, option_a, option_b, option_c, option_d, correct, explanation = line.split("|", 10)
    try:
        number = int(chapter)
        answer_index = int(correct)
    except ValueError as error:
        raise SystemExit(f"{MCQS}:{line_number}: invalid chapter number or answer index") from error
    fields = [title, topic_group, topic, question, option_a, option_b, option_c, option_d, explanation]
    if number not in range(9, 14) or any(not field.strip() for field in fields):
        raise SystemExit(f"{MCQS}:{line_number}: empty field or unsupported chapter")
    if answer_index not in range(4):
        raise SystemExit(f"{MCQS}:{line_number}: correct option index must be 0–3")
    key = (number, question.casefold())
    if key in seen_questions:
        raise SystemExit(f"{MCQS}:{line_number}: duplicate question in chapter {number}")
    seen_questions.add(key)
    mcq_counts[number] += 1

missing_mcqs = [chapter for chapter in range(9, 14) if mcq_counts[chapter] != 10]
if missing_mcqs:
    raise SystemExit("Chapters 9–13 must each have ten MCQs: " +
                     ", ".join(f"{chapter} ({mcq_counts[chapter]})" for chapter in missing_mcqs))

for chapter in range(10, 14):
    chapter_file = ROOT / "content" / f"chapter-{chapter:02}.txt"
    body = chapter_file.read_text(encoding="utf-8")
    if "SOURCE ALIGNMENT" not in body or "ACTIVE RECALL" not in body:
        raise SystemExit(f"{chapter_file}: missing source-alignment note or active-recall section")

print(f"Validated {sum(counts.values())} one-liners (minimum 40 in every chapter).")
print(f"Validated {len(sources)} rendered mindmaps covering all thirteen chapters.")
print(f"Validated {sum(mcq_counts.values())} explained MCQs (ten per chapter, Chapters 9–13).")
