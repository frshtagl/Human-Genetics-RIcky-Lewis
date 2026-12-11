# Architecture

## Principles

1. Offline-first: textbook content and reader state stay on the device.
2. Preserve the source: retain figures, tables, equations, and printed page references.
3. Keep the interface quiet: catalogue, search, reader, and bookmarks only.
4. Keep the import pipeline separate from the reader UI.

## Planned components

- **UI (Slint):** catalogue, search results, reader, bookmark list.
- **Core (Rust):** navigation, search queries, progress and bookmark operations.
- **Storage (SQLite):** imported book metadata, chapter/section structure, FTS5 index, bookmarks, and last position.
- **Book package:** locally imported content plus original page/figure assets.

## Import decision

Inspect the actual textbook PDF before choosing the canonical reading representation. A reflowable text extraction alone can damage scientific notation, multi-column layouts, tables, and figure placement. The import pipeline should preserve page-level fallback access even if searchable text is extracted.

## Privacy

Do not place the copyrighted source textbook in this public GitHub repository. Import it locally into the app's private storage.
