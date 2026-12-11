# Local book package format

The importer writes a package with this layout:

```text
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
```

## Page record

Each page has:
- a stable page ID;
- source ID and source PDF page number;
- original printed page label, when known;
- section ID for direct navigation;
- a high-resolution page image;
- the extracted text as-is;
- normalized search text.

The page image is the faithful reading surface. The text layer powers search and navigation; it is not used to reconstruct or reflow the printed page.

## Navigation

Sections store their starting PDF page. The app resolves a section tap to the corresponding page record. Search hits also return the source ID and page number, so a result opens the exact original page.

## Figures

Figure captions detected as standalone PDF text blocks are stored with the source page. The full figure remains in the original page image, avoiding lossy image cropping or caption separation.

## Incremental chapter workflow

Add a new source entry to the local JSON config for each uploaded chapter, then rerun the importer. Existing page images are reused unless `--force` is supplied. The manifest and search index are regenerated from all configured sources.

## Whole-book catalogue

The manifest can also carry the book's complete contents-page catalogue, even when only some chapters have been imported. Each catalogue chapter stores its part, title, printed starting page, and section titles/page numbers. The UI can show the full table of contents while distinguishing imported chapters from chapters still awaiting their PDF.
