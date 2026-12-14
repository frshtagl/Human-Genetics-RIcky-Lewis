# Local book package format

The optional package is generated on the user's device by tools/import_pdf.py. It is not committed to the public repository.

## Package layout

Image mode:

~~~~text
.local-book/
├── manifest.json
├── search-index.json
├── import-report.json
└── pages/
    ├── front-matter/
    │   ├── page-0001.webp
    │   └── ...
    └── chapter-01/
        ├── page-0001.webp
        └── ...
~~~~

Text-only mode writes the same metadata files but does not create or reference page images.

## Page record

Each page stores:
- a stable page ID;
- source ID and source PDF page number;
- original printed page label, when known;
- section ID for direct navigation;
- optional image path and dimensions;
- extracted page text;
- normalized search text.

The image path and dimensions are optional. The original page image is used when present; otherwise the app can display extracted text.

## Search and navigation

The app builds a local SQLite FTS5 index from the page records. A search result retains its source ID and page ID so it can open the exact original page. The built-in study companion has its own FTS5 index and does not depend on the page package. All thirteen built-in chapters are maintained as original text files under content/ and compiled into the application. Chapter 4 is independently authored single-gene inheritance material.

## Figures

Figure captions detected as standalone PDF text blocks are stored with the source page. The complete figure remains in the original page image. Figure extraction is best-effort because some PDF captions are split across text blocks or embedded as images.

## Incremental chapter workflow

Add each supplied PDF to the local JSON config and rerun the importer. Existing page images are reused unless the force option is supplied. The manifest and search index are regenerated from all configured sources.

## Text-only mode

Use the text-only option to retain extracted page text, section metadata and search capability without rendering images. The built-in high-yield chapter notes are separate and are always available, even when no local package is installed.


## Built-in study-note tables

Built-in chapters under \`content/\` may include simple two-column tables. They are plain UTF-8 text and are parsed by the Rust content formatter; no Markdown or web runtime is required.

Use this structure:

\`\`\`text
TABLE — EXAMPLE COMPARISON
| Feature | Explanation and significance |
| --- | --- |
| First item | A concise explanation that may wrap across several lines in the mobile reader. |
| Second item | Another explanation. |
\`\`\`

Rules:
- Keep tables to two columns so they remain readable on narrow Android screens.
- Use the first column for a short term, category, stage or test name.
- Use the second column for the definition, mechanism, example or limitation.
- Do not put a literal vertical bar inside a cell.
- Use a separator row after the header.
- Add a blank line after the final table row.
- Tables are rendered as native, stacked two-column rows; they are not inserted as screenshots.
- The full original plain text, including table content, remains searchable.


## Chapter-wise one-liners

The built-in quick-revision layer is maintained in `content/one-liners.txt`. Each non-comment line uses four pipe-separated fields:

```text
chapter_number|chapter_title|topic|one-sentence high-yield statement
```

Rules:
- Include all thirteen chapter numbers and use the exact chapter title from `src/content.rs`.
- Maintain exactly 60 unique one-liners per chapter (780 total). The CI validator checks the exact count and rejects duplicate topic labels and duplicate statements within a chapter.
- Keep one fact per record; use the topic field as a short retrieval cue.
- State the mechanism, inheritance rule, quantitative relationship or limitation precisely.
- Preserve important caveats; do not turn probabilities or associations into certainties.
- Do not include a literal pipe in a field.
- One-liners are compiled into the app, included in the built-in search documents and displayed in a chapter-filtered tab.


## Offline PlantUML chapter mindmaps

Chapter mindmap sources live in `assets/mindmaps/src/` and use PlantUML's `@startmindmap` syntax with `*` hierarchy nodes. The matching SVGs live in `assets/mindmaps/rendered/` and are embedded by Slint at compile time, so diagrams remain available offline.

Authoring rules:
- Keep one overview mindmap per chapter; add a second only when a genuinely dense subtopic needs its own map.
- Use approximately 4–5 first-level branches and no more than 3 node levels.
- Keep labels short: mechanisms, classifications, contrasts, diagnostic cues and exam-critical facts.
- Do not put paragraphs, citations or decorative labels inside a mindmap.
- Preserve caveats and directionality (for example, DNA synthesis is always 5′→3′).
- Regenerate SVGs with `bash scripts/render-mindmaps.sh`. The script verifies the pinned PlantUML release before rendering.
- GitHub Actions renders the source files before Rust, APK and AAB builds. The app uses the bundled SVGs and makes no runtime network request.

The committed SVG is a build-safe preview; CI replaces it with the rendered PlantUML output before compiling the application.


## Pedigree and Punnett-square diagrams

Original, chapter-specific SVG diagrams are stored under `assets/diagrams/pedigrees/` and `assets/diagrams/punnett/`. Keep each diagram self-contained, legible at phone width, and accompanied by a concise caption that states the inheritance model and assumptions.

For pedigree diagrams:
- Include a legend for affected, unaffected and carrier symbols.
- Use square/circle conventions consistently and label generations.
- Show only the relationships needed to teach the pattern.
- Treat vertical or horizontal clustering as suggestive, not diagnostic; penetrance, age, de novo variants, mosaicism and incomplete family information can mislead.

For Punnett squares:
- Label each parent's gametes and every offspring genotype.
- State the genotype and phenotype assumptions explicitly.
- Keep genotype ratios separate from phenotype ratios.
- Add conditional-risk notes only where they teach a common exam distinction (for example, the 2/3 carrier probability for an unaffected sibling in a standard autosomal-recessive family).

External textbook or web figures should be used only when they add information that an original diagram cannot provide. Record source, attribution and reuse terms alongside each external asset.


## Open-licensed web figures

Chapter 9's selected figures are stored in `assets/web-figures/chapter-09/`. Their creator, source page, license and published checksum are recorded in `assets/web-figures/ATTRIBUTION.md`.

- Fetch with `bash scripts/fetch-web-figures.sh`; the script verifies each original file against the SHA-1 value published by Wikimedia Commons before replacing the committed preview asset.
- CI runs the downloader before compiling APK, AAB and Rust targets. The resulting SVGs are packaged locally; no runtime network request is made.
- Keep figure cards concise and swipeable. Each figure needs a high-yield caption and visible creator/license attribution.
- Prefer public-domain or clearly licensed open educational resources. Do not include images with unclear ownership, unclear license terms or poor educational value.
