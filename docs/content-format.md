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

The app builds a local SQLite FTS5 index from the page records. A search result retains its source ID and page ID so it can open the exact original page. The built-in study companion has its own FTS5 index and does not depend on the page package. All nine built-in chapters are maintained as original text files under content/ and compiled into the application. Chapter 4 is independently authored single-gene inheritance material.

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
- Include all nine chapter numbers and use the exact chapter title from `src/content.rs`.
- Keep one fact per record; use the topic field as a short retrieval cue.
- State the mechanism, inheritance rule, quantitative relationship or limitation precisely.
- Preserve important caveats; do not turn probabilities or associations into certainties.
- Do not include a literal pipe in a field.
- One-liners are compiled into the app, included in the built-in search documents and displayed in a chapter-filtered tab.
