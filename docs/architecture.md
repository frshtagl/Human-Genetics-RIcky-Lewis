# Architecture

## Product direction

The reader has two separate content layers:

- **Built-in study companion:** original, expanded high-yield notes for Chapters 1–5 are compiled into the Rust application. Chapter 4 is an original single-gene inheritance module and does not depend on a supplied textbook PDF. It is searchable and works offline without the source book files.
- **Optional original-page package:** the user's own PDFs are processed locally into page images, extracted text and navigation metadata. This package is not stored in the public repository.

This separation keeps the public project lightweight and avoids uploading copyrighted source material.

## Components

- **UI (Slint):** Android-first navy/teal interface with persistent touch navigation, chapter library, typography-led study view, search, bookmarks and optional original-page reader. See docs/ui-design.md for the visual system and layout rules.
- **Core (Rust):** embedded study content, manifest loading, chapter/page navigation and callback wiring.
- **Search (SQLite FTS5):** separate full-text indexes for study notes and imported page text.
- **Local state (SQLite):** bookmarks and last reading position.
- **Local book package:** optional page images, extracted page text, sections, figures and source metadata.
- **Importer (Python):** PyMuPDF extracts page text and optionally renders WebP page images. It is a developer-side preparation tool; the Android application remains Rust.

## Search flow

Search queries are normalized into FTS5 prefix terms. Study-note hits and imported-page hits are combined in the results list. Each result retains its target type:

- a study-note hit opens its chapter;
- a page hit opens the corresponding original source page.

The built-in study chapters (1–5) are indexed on app startup. The master curriculum and content-authoring standard define the planned expansion across 36 genetics modules. If a local manifest exists, its page text is indexed as well.

## Page rendering

When an imported page has an image path and the image exists, Slint displays the original page image. If the package is text-only, or a page image is absent, the extracted page text remains available. This makes image rendering optional rather than a dependency of the app.

## Android storage

The Android build uses Slint's Android activity backend. Built-in study notes are compiled into the application. An optional local page package is searched for in the application's private data directory at book-package/. The current UI does not yet include a document-picker import flow.

## Privacy and copyright

The public repository must not contain source textbook PDFs, extracted textbook page text or page images. Those files remain in the ignored local .local-book/ directory or another private location selected through HGR_BOOK_DIR.
