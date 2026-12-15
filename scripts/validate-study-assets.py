#!/usr/bin/env python3
"""Validate offline chapter mindmaps and the high-yield one-liner bank."""
from collections import Counter
import csv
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
    statement_key = (number, " ".join(statement.split()).casefold())
    if statement_key in seen_statements:
        raise SystemExit(f"{ONE_LINERS}:{line_number}: duplicate statement in chapter {number}: {statement}")
    seen_statements.add(statement_key)
    counts[number] += 1

invalid_counts = [chapter for chapter in range(1, 14) if counts[chapter] != 60]
if invalid_counts:
    raise SystemExit("Every chapter must have exactly 60 one-liners; invalid counts: " +
                     ", ".join(f"{chapter} ({counts[chapter]})" for chapter in invalid_counts))

# Validate the MCQ-to-learning-outcome map. Chapters 2 and 3 retain their
# short-answer exercises alongside separate MCQ sections.
MCQ_MAP = ROOT / "docs" / "mcq-audit" / "MCQ_LEARNING_OUTCOME_MAP.csv"
EXPECTED_MCQ_COUNTS = {1: 25, 2: 18, 3: 20, 4: 20, 5: 20, 6: 15, 7: 15, 8: 15, 9: 15,
                       10: 15, 11: 15, 12: 17, 13: 16}
# Number of learning outcomes in the corresponding chapter objective block.
LEARNING_OUTCOME_COUNTS = {1: 16, 2: 11, 3: 11, 4: 9, 5: 11, 6: 7, 7: 9, 8: 8, 9: 7,
                           10: 10, 11: 6, 12: 15, 13: 13}
expected_ids = {
    f"C{chapter:02d}-Q{question:02d}"
    for chapter, total in EXPECTED_MCQ_COUNTS.items()
    for question in range(1, total + 1)
}
mapped_ids = set()
difficulty_counts = Counter()
with MCQ_MAP.open(encoding="utf-8", newline="") as handle:
    reader = csv.DictReader(handle)
    required_columns = {"question_id", "chapter_learning_outcome", "difficulty", "assessed_topic"}
    if set(reader.fieldnames or []) != required_columns:
        raise SystemExit(f"{MCQ_MAP}: expected columns {sorted(required_columns)}")
    for line_number, row in enumerate(reader, 2):
        question_id = row["question_id"].strip()
        match = re.fullmatch(r"C(\d{2})-Q(\d{2})", question_id)
        if not match:
            raise SystemExit(f"{MCQ_MAP}:{line_number}: invalid question ID {question_id!r}")
        chapter, question = map(int, match.groups())
        if question_id in mapped_ids:
            raise SystemExit(f"{MCQ_MAP}:{line_number}: duplicate question ID {question_id}")
        if chapter not in EXPECTED_MCQ_COUNTS or question > EXPECTED_MCQ_COUNTS[chapter]:
            raise SystemExit(f"{MCQ_MAP}:{line_number}: unexpected question ID {question_id}")
        outcome = row["chapter_learning_outcome"].strip()
        outcome_match = re.fullmatch(r"LO(\d{2})", outcome)
        if not outcome_match or not 1 <= int(outcome_match.group(1)) <= LEARNING_OUTCOME_COUNTS[chapter]:
            raise SystemExit(f"{MCQ_MAP}:{line_number}: invalid learning outcome {outcome!r} for chapter {chapter}")
        difficulty = row["difficulty"].strip()
        if difficulty not in {"Basic", "Intermediate", "Advanced"}:
            raise SystemExit(f"{MCQ_MAP}:{line_number}: invalid difficulty {difficulty!r}")
        if not row["assessed_topic"].strip():
            raise SystemExit(f"{MCQ_MAP}:{line_number}: assessed topic is empty")
        mapped_ids.add(question_id)
        difficulty_counts[difficulty] += 1

missing_ids = sorted(expected_ids - mapped_ids)
unexpected_ids = sorted(mapped_ids - expected_ids)
if missing_ids or unexpected_ids:
    raise SystemExit(f"{MCQ_MAP}: incomplete MCQ mapping; missing={missing_ids}, unexpected={unexpected_ids}")
print(f"Validated {len(mapped_ids)} MCQ learning-outcome mappings and provisional difficulty labels: " +
      ", ".join(f"{level}={difficulty_counts[level]}" for level in ("Basic", "Intermediate", "Advanced")) + ".")

COGNITIVE_MAP = ROOT / "docs" / "mcq-audit" / "MCQ_COGNITIVE_LEVEL_MAP.csv"
cognitive_ids = set()
cognitive_counts = Counter()
with COGNITIVE_MAP.open(encoding="utf-8", newline="") as handle:
    reader = csv.DictReader(handle)
    required_columns = {"question_id", "cognitive_level", "review_status"}
    if set(reader.fieldnames or []) != required_columns:
        raise SystemExit(f"{COGNITIVE_MAP}: expected columns {sorted(required_columns)}")
    for line_number, row in enumerate(reader, 2):
        question_id = row["question_id"].strip()
        if question_id not in expected_ids:
            raise SystemExit(f"{COGNITIVE_MAP}:{line_number}: unexpected question ID {question_id!r}")
        if question_id in cognitive_ids:
            raise SystemExit(f"{COGNITIVE_MAP}:{line_number}: duplicate question ID {question_id}")
        level = row["cognitive_level"].strip()
        if level not in {"C2", "C3"}:
            raise SystemExit(f"{COGNITIVE_MAP}:{line_number}: expected C2 or C3, got {level!r}")
        if not row["review_status"].strip().startswith("Reviewed "):
            raise SystemExit(f"{COGNITIVE_MAP}:{line_number}: question has not been reviewed")
        cognitive_ids.add(question_id)
        cognitive_counts[level] += 1

missing_cognitive = sorted(expected_ids - cognitive_ids)
unexpected_cognitive = sorted(cognitive_ids - expected_ids)
if missing_cognitive or unexpected_cognitive:
    raise SystemExit(f"{COGNITIVE_MAP}: incomplete cognitive-level map; missing={missing_cognitive}, unexpected={unexpected_cognitive}")
print(f"Validated {len(cognitive_ids)} reviewed cognitive-level mappings: " +
      ", ".join(f"{level}={cognitive_counts[level]}" for level in ("C2", "C3")) + ".")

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