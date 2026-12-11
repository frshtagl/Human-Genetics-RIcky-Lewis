# Human Genetics Reader

An offline-first human genetics study companion and optional original-page reader, built with Rust and Slint for desktop and Android.

The project has two independent content layers:

1. **Built-in high-yield study guide.** Original, expanded explanations for Chapters 1–5 are compiled into the application. Chapter 1 is now a 13,448-word foundation covering DNA chemistry, genome architecture, gene expression, variation, reference genomes, pangenomes, clinical applications, metagenomics and bioethics. Chapter 4 is an independently authored 7,444-word module on single-gene inheritance; it does not reconstruct an unavailable textbook chapter. The library is being expanded into a broader genetics reference across molecular, clinical, population, laboratory and computational genetics. This layer works without images, PDFs, an account or an internet connection.
2. **Optional private textbook package.** Run the local importer on your own PDFs to add the original page images and extracted page text. This package remains on your device and is not committed to this public repository.

## What is included

- Chapter library for Chapters 1–5, including an original Chapter 4 on single-gene inheritance.
- Expanded text-first study notes for Chapters 1–5, available offline.
- Chapter 1 includes 12 worked applications, 25 explained MCQs, a glossary and current references on genome assemblies, pangenomes, sequencing, privacy and microbiome research.
- Chapter 4 includes 10 worked problems, pedigree and recurrence-risk reasoning, molecular disease mechanisms and 20 explained MCQs. Chapter 5 includes deeper gene-interaction, mitochondrial and linkage material, worked problems, comparison tables, a glossary and 20 explained MCQs.
- SQLite FTS5 search across study notes and, when installed, imported textbook pages.
- Search results that open the matching study chapter or original page.
- Local bookmarks for study chapters and original pages.
- Original page reader with previous/next navigation when a local package is present.
- Text-only package generation when you do not want page images.
- Android-first Rust + Slint native UI with a navy/teal scientific reading theme, persistent light/dark mode and reading-size preferences, a contextual back button, touch-sized bottom navigation, a typography-led study reader and restrained chapter/search/bookmark surfaces; no HTML runtime is used by the application.

## Content and copyright

The public repository contains original explanatory study notes, app source code and research references. It does **not** contain the source textbook PDFs, copied textbook chapters, extracted page text or page images. Keep your private .local-book package on your own device.

The built-in notes are a study companion, not a replacement for the original textbook or a clinical reference. Medical decisions should be based on qualified clinical advice.

## Desktop

Install Rust and the system dependencies required by Slint, then run:

~~~~sh
cargo run
~~~~

The app opens in text-first mode if no original-page package is found. By default, it looks for .local-book/ in the current working directory. Set the HGR_BOOK_DIR environment variable to use another package location.

## Import your own textbook pages

Install the importer dependencies:

~~~~sh
python -m pip install pymupdf pillow
~~~~

Copy the front matter and supplied chapter PDFs (Chapters 1–3 and 5; five PDFs total) into incoming/ using the filenames shown in book-config.example.json. Chapter 4's built-in study notes are original material and do not require a source PDF; no original Chapter 4 page package is included. Copy the config to book-config.local.json; edit paths only if your filenames differ. Then run:

~~~~sh
python tools/import_pdf.py --config book-config.local.json --output .local-book
~~~~

This creates high-resolution WebP page images, extracted page text, search metadata and section/figure mappings.

### Text-only import

If you want a smaller package without rendered images:

~~~~sh
python -m pip install pymupdf
python tools/import_pdf.py --config book-config.local.json --output .local-book --text-only
~~~~

The app still searches the extracted page text. The built-in high-yield study guide does not depend on this package at all.

## Android

Slint's Android backend requires Android SDK/NDK tooling and Android API 26 or newer.

~~~~sh
rustup target add aarch64-linux-android
cargo install cargo-apk2
cargo apk2 build --target aarch64-linux-android --lib --release
~~~~

Set ANDROID_HOME, ANDROID_NDK_ROOT and, if needed, JAVA_HOME. See the [official Slint Android guide](https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/android/).

The built-in study guide is included in the app. The current Android build looks for an optional page package in its private data directory under book-package/. It does not yet include an in-app file picker for installing that package; without it, the app remains fully usable in text-first mode.

## Repository layout

~~~~text
.
├── content/
│   ├── chapter-01.txt
│   ├── chapter-02.txt
│   ├── chapter-03.txt
│   ├── chapter-04.txt
│   └── chapter-05.txt
├── docs/
│   ├── architecture.md
│   ├── content-format.md
│   ├── research-sources.md
│   ├── genetics-curriculum.md
│   ├── content-authoring-standard.md
│   └── roadmap.md
├── src/
│   ├── book.rs
│   ├── content.rs
│   ├── lib.rs
│   ├── main.rs
│   └── storage.rs
├── tools/
│   └── import_pdf.py
├── ui/
│   └── app-window.slint
├── build.rs
└── Cargo.toml
~~~~

## Quality checks

~~~~sh
cargo fmt --check
cargo check --all-targets
cargo test
~~~~

GitHub Actions runs the Rust checks on pushes and pull requests.

## Privacy

No account, analytics, advertising or cloud sync is used. Search indexes, bookmarks, reading state and any imported textbook package remain local to the device.
