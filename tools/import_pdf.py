#!/usr/bin/env python3
"""Create a local textbook package for Human Genetics Reader.

Requires: pip install pymupdf
Optional for original page images: pip install pillow

The source PDFs are never copied to the output. By default, pages are rendered
to high-resolution WebP images and their extracted text is retained. Use
--text-only to create a lightweight text package without page-image rendering.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import unicodedata
from datetime import datetime, timezone
from pathlib import Path

import fitz

try:
    from PIL import Image
except ImportError:  # Pillow is optional when --text-only is selected.
    Image = None


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def normalize_search_text(value: str) -> str:
    value = unicodedata.normalize("NFKC", value or "").replace("\u00ad", "")
    value = re.sub(r"(?<=[A-Za-z])-\s*[\r\n]+\s*(?=[A-Za-z])", "", value)
    value = re.sub(r"[\r\n\t]+", " ", value)
    return re.sub(r"\s+", " ", value).strip().casefold()


def detect_figures(page: fitz.Page, source_id: str, source_page: int, printed_page):
    # Captions are not always the first text in a PDF block. Search within each
    # block, then keep the longest candidate for each figure number on a page.
    pattern = re.compile(
        r"\bFigure\s+(\d+(?:\.\d+)?[A-Z]?)\s+(.+?)(?=\bFigure\s+\d|$)",
        re.IGNORECASE,
    )
    candidates = {}
    for block in page.get_text("blocks"):
        block_text = " ".join((block[4] or "").split())
        for match in pattern.finditer(block_text):
            number = match.group(1)
            caption = block_text[match.start():match.end()].strip()
            previous = candidates.get(number)
            if previous is None or len(caption) > len(previous):
                candidates[number] = caption

    return [
        {
            "id": f"{source_id}-fig-{number.lower()}",
            "number": number,
            "caption": caption[:800],
            "source_id": source_id,
            "source_page": source_page,
            "printed_page": printed_page,
        }
        for number, caption in candidates.items()
    ]

def render_page(page: fitz.Page, destination: Path, scale: float, quality: int):
    if Image is None:
        raise RuntimeError(
            "Pillow is required for page images. Install it with "
            "'python -m pip install pillow' or use --text-only."
        )

    destination.parent.mkdir(parents=True, exist_ok=True)
    pixmap = page.get_pixmap(
        matrix=fitz.Matrix(scale, scale),
        colorspace=fitz.csRGB,
        alpha=False,
        annots=True,
    )
    image = Image.frombytes("RGB", (pixmap.width, pixmap.height), pixmap.samples)
    image.save(destination, format="WEBP", quality=quality, method=6)
    return pixmap.width, pixmap.height


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--config", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--scale", type=float, default=4.0)
    parser.add_argument("--quality", type=int, default=90)
    parser.add_argument("--force", action="store_true")
    parser.add_argument(
        "--text-only",
        action="store_true",
        help="Keep extracted page text and search metadata, but do not render images.",
    )
    args = parser.parse_args()

    if not args.text_only and Image is None:
        parser.error("Pillow is required for image mode. Install pillow or pass --text-only.")

    config_path = args.config.resolve()
    config = json.loads(config_path.read_text(encoding="utf-8"))
    output = args.output.resolve()
    all_pages, all_sections, all_figures, source_summaries = [], [], [], []

    for source in config.get("sources", []):
        source_id = source["id"]
        pdf_path = Path(source["pdf"])
        if not pdf_path.is_absolute():
            pdf_path = (config_path.parent / pdf_path).resolve()
        if not pdf_path.exists():
            raise FileNotFoundError(f"Missing PDF for {source_id}: {pdf_path}")

        pdf = fitz.open(pdf_path)
        source_hash = sha256_file(pdf_path)
        sections = sorted(source.get("sections", []), key=lambda item: item["start_page"])
        labels = source.get("printed_page_labels", [])
        source_page_ids = []

        for index, page in enumerate(pdf):
            source_page = index + 1
            if labels:
                printed_page = labels[index] if index < len(labels) else None
            elif source.get("printed_page_start") is not None:
                printed_page = str(int(source["printed_page_start"]) + index)
            else:
                printed_page = None

            current_section = None
            for section in sections:
                if int(section["start_page"]) <= source_page:
                    current_section = section
                else:
                    break

            image_rel = None
            width = None
            height = None
            if not args.text_only:
                image_rel = f"pages/{source_id}/page-{source_page:04d}.webp"
                image_path = output / image_rel
                if image_path.exists() and image_path.stat().st_size > 0 and not args.force:
                    with Image.open(image_path) as cached:
                        width, height = cached.size
                else:
                    width, height = render_page(page, image_path, args.scale, args.quality)

            text = page.get_text("text") or ""
            page_id = f"{source_id}-p{source_page:04d}"
            page_record = {
                "id": page_id,
                "source_id": source_id,
                "source_type": source.get("kind", "document"),
                "source_page": source_page,
                "printed_page": printed_page,
                "section_id": current_section.get("id") if current_section else None,
                "image": image_rel,
                "image_width": width,
                "image_height": height,
                "text": text,
                "search_text": normalize_search_text(text),
            }
            all_pages.append(page_record)
            source_page_ids.append(page_id)
            all_figures.extend(detect_figures(page, source_id, source_page, printed_page))

        source_sections = []
        for section in sections:
            record = {
                **section,
                "source_id": source_id,
                "source_type": source.get("kind", "document"),
            }
            source_sections.append(record)
            all_sections.append(record)

        source_summaries.append({
            "id": source_id,
            "kind": source.get("kind", "document"),
            "title": source.get("title", source_id),
            "chapter_number": source.get("chapter_number"),
            "pdf_filename": pdf_path.name,
            "source_sha256": source_hash,
            "page_count": len(pdf),
            "sections": source_sections,
            "pages": source_page_ids,
        })
        pdf.close()

    manifest = {
        "schema_version": 1,
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "book": config.get("book", {}),
        "catalogue": config.get("catalogue", []),
        "render": {
            "format": "text-only" if args.text_only else "webp",
            "scale": None if args.text_only else args.scale,
            "quality": None if args.text_only else args.quality,
        },
        "sources": source_summaries,
        "sections": all_sections,
        "figures": all_figures,
        "pages": all_pages,
    }
    output.mkdir(parents=True, exist_ok=True)
    (output / "manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf-8"
    )

    search_index = {
        "schema_version": 1,
        "pages": [
            {
                key: page[key]
                for key in ("id", "source_id", "source_page", "printed_page", "section_id", "search_text")
            }
            for page in all_pages
        ],
    }
    (output / "search-index.json").write_text(
        json.dumps(search_index, ensure_ascii=False, indent=2), encoding="utf-8"
    )

    report = {
        "output": str(output),
        "source_count": len(source_summaries),
        "page_count": len(all_pages),
        "section_count": len(all_sections),
        "figure_count": len(all_figures),
        "image_count": sum(page["image"] is not None for page in all_pages),
        "text_only": args.text_only,
        "catalogue_chapter_count": len(config.get("catalogue", [])),
        "catalogue_section_count": sum(len(chapter.get("sections", [])) for chapter in config.get("catalogue", [])),
    }
    (output / "import-report.json").write_text(
        json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8"
    )
    print(json.dumps(report, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
