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

The app builds a local SQLite FTS5 index from the page records. A search result retains its source ID and page ID so it can open the exact original page. The built-in study companion has its own FTS5 index and does not depend on the page package. Each supplied chapter is maintained as an original text file under content/ and compiled into the application; Chapter 4 is pending its source.

## Figures

Figure captions detected as standalone PDF text blocks are stored with the source page. The complete figure remains in the original page image. Figure extraction is best-effort because some PDF captions are split across text blocks or embedded as images.

## Incremental chapter workflow

Add each supplied PDF to the local JSON config and rerun the importer. Existing page images are reused unless the force option is supplied. The manifest and search index are regenerated from all configured sources.

## Text-only mode

Use the text-only option to retain extracted page text, section metadata and search capability without rendering images. The built-in high-yield chapter notes are separate and are always available, even when no local package is installed.
