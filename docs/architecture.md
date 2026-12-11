# Architecture

## Product direction

The reader has two separate content layers:

- **Built-in study companion:** original, concise and expanded high-yield notes for supplied Chapters 1–3 and 5 are compiled into the Rust application. Chapter 4 remains pending its source PDF. It is searchable and works offline without the source book files.
- **Optional original-page package:** the user's own PDFs are processed locally into page images, extracted text and navigation metadata. This package is not stored in the public repository.

This separation keeps the public project lightweight and avoids uploading copyrighted source material.

## Components

- **UI (Slint):** overview, chapter study view, search, bookmarks and optional original-page reader.
- **Core (Rust):** embedded study content, manifest loading, chapter/page navigation and callback wiring.
- **Search (SQLite FTS5):** separate full-text indexes for study notes and imported page text.
- **Local state (SQLite):** bookmarks and last reading position.
- **Local book package:** optional page images, extracted page text, sections, figures and source metadata.
- **Importer (Python):** PyMuPDF extracts page text and optionally renders WebP page images. It is a developer-side preparation tool; the Android application remains Rust.

## Search flow

Search queries are normalized into FTS5 prefix terms. Study-note hits and imported-page hits are combined in the results list. Each result retains its target type:

- a study-note hit opens its chapter;
- a page hit opens the corresponding original source page.

The supplied study chapters (1–3 and 5) are indexed on app startup. If a local manifest exists, its page text is indexed as well.

## Page rendering

When an imported page has an image path and the image exists, Slint displays the original page image. If the package is text-only, or a page image is absent, the extracted page text remains available. This makes image rendering optional rather than a dependency of the app.

## Android storage

The Android build uses Slint's Android activity backend. Built-in study notes are compiled into the application. An optional local page package is searched for in the application's private data directory at book-package/. The current UI does not yet include a document-picker import flow.

## Android build pipeline

`.github/workflows/android-apk.yml` builds the APK on an Ubuntu runner with Java 17, Rust stable, Android platform 35, build tools 35.0.0, and NDK 30.0.16248370.

1. The workflow runs `cargo check --all-targets` and `cargo test` before cross-compiling.
2. `cargo apk2 build --target aarch64-linux-android --lib --release` produces the arm64 NativeActivity package in `target/release/apk/`.
3. The build bundles `libc++_shared.so` from the NDK, as required by Slint's Skia renderer on Android.
4. A temporary development keystore is generated during the run for release signing; it is never committed.
5. The workflow verifies the APK with `apksigner`, confirms the `arm64-v8a` native library is present, and uploads `human-genetics-reader-arm64.apk` as the **Human-Genetics-Reader-Android-APK** artifact.

The existing `rust-checks.yml` workflow remains separate and unchanged in purpose: it validates the host build and tests on every push and pull request.

## Privacy and copyright

The public repository must not contain source textbook PDFs, extracted textbook page text or page images. Those files remain in the ignored local .local-book/ directory or another private location selected through HGR_BOOK_DIR.
