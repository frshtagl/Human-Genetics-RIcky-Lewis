# Human Genetics Reader

A small, offline-first Android textbook reader built with Rust and Slint.

The goal is a calm reading experience: chapter catalogue, full-text search, faithful page reading, bookmarks, and reading-position memory.

## MVP

- Browse front matter, chapters, and sections.
- Search the extracted text across the whole book and jump to the original page.
- Read original page images, preserving diagrams, tables, equations, and layout.
- Bookmark pages.
- Resume from the last page read.
- Work offline.

No accounts, cloud sync, AI tutor, quizzes, flashcards, analytics, or ads.

## Stack

- Rust + Slint for the app and Android UI.
- SQLite FTS5 for offline full-text search and local reading state.
- PyMuPDF + Pillow for the offline PDF-to-page-package import step. This is a developer-side preparation tool; the Android app itself is Rust.

## Book import

The importer creates a local package containing:
- one high-resolution WebP image per original PDF page;
- the original extracted text for each page;
- a normalized search field for fast indexing;
- section-to-page mappings and detected figure captions.

Install the import dependencies:

```sh
python -m pip install pymupdf pillow
```

Copy the example config to a local file, set each PDF path, then run:

```sh
python tools/import_pdf.py --config book-config.local.json --output .local-book
```

The generated `.local-book/` directory is intentionally ignored by Git. Do not commit copyrighted textbook PDFs, extracted book text, or page images to this public repository.

## Desktop preview

```sh
cargo run
```

## Android build

Slint's Android backend requires Android SDK/NDK tooling and Android API 26 or newer.

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk2
cargo apk2 build --target aarch64-linux-android --lib --release
```

Set `ANDROID_HOME`, `ANDROID_NDK_ROOT`, and (if needed) `JAVA_HOME`. See the [official Slint Android guide](https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/android/).

## Repository layout

```text
.
├── docs/
│   ├── architecture.md
│   └── content-format.md
├── src/
│   ├── book.rs
│   ├── lib.rs
│   ├── main.rs
│   └── storage.rs
├── tools/
│   └── import_pdf.py
├── ui/
│   └── app-window.slint
└── Cargo.toml
```

## Privacy and copyright

This repository is public. Keep the textbook source PDFs and generated page/text package on your own machine unless the repository is made private and you explicitly choose to store those files there.
