# Architecture

## Principles

1. Offline-first: the textbook and reader state stay on the device.
2. Preserve the printed source: keep every page, illustration, table, caption, equation, and printed page number.
3. Keep the interface quiet: contents, search, reader, and bookmarks.
4. Keep source-PDF preparation separate from the Android reader.

## Components

- **UI (Slint):** chapter/section catalogue, search results, page reader, bookmarks.
- **Core (Rust):** manifest loading, page navigation, search, bookmarks, and reading progress.
- **Storage (SQLite FTS5):** page text index, bookmarks, and last reading position.
- **Local book package:** high-resolution page images plus the extracted page text and section/figure metadata.
- **Import tool (Python, developer-side only):** PyMuPDF and Pillow convert each supplied PDF into the local package. The Android application remains Rust.

## Reading and search strategy

The original page image is the canonical reading surface. This avoids losing two-column order, scientific notation, diagrams, tables, captions, and page layout during text reflow.

Each page also stores its extracted text. SQLite FTS5 indexes that text and returns the source ID and page number, so a search result opens the exact original page. Section entries point to their first source page. Figure captions are indexed with their source page; the complete figure remains in the page image.

The importer retains both:
- `text`: extracted page text, without rewriting;
- `search_text`: normalized text used only for search (line-break hyphenation and whitespace are normalized).

## Android

Slint's Android activity backend is used through a Rust `cdylib` and `cargo-apk2`. The minimum supported Android API level is 26.

## Privacy

The GitHub repository is public. Do not commit source textbook PDFs, page images, or extracted book text to it. Generated content is stored in the ignored local `.local-book/` directory. If the user later wants the book package stored in GitHub, the repository must first be made private with their approval.
