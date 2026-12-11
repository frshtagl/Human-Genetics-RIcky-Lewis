# Human Genetics Reader

A small, offline-first Android reader for a personal human-genetics textbook.

The goal is a calm reading experience, not a feature-heavy study platform.

## MVP

- Browse the textbook by chapter and section.
- Search the full text and jump to the matching location.
- Read comfortably on a phone.
- Bookmark pages or sections.
- Resume from the last reading position.
- Work fully offline after the book is imported.

No accounts, cloud sync, AI tutor, quizzes, flashcards, analytics, or ads.

## Technology

- **Rust** for application logic.
- **Slint** for the user interface and Android frontend.
- **SQLite FTS5** planned for offline full-text search and local reading metadata.
- The textbook's import/rendering format will be selected after inspecting the source PDF, so diagrams, tables, equations, and page references are preserved.

## Current status

This repository contains the initial application scaffold. The textbook import pipeline, database, reader, and search implementation are not connected yet.

## Run the desktop preview

Install Rust, then:

```sh
cargo run
```

## Build for Android

The Slint Android backend requires Android SDK/NDK tooling and supports Android API 26 or newer.

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk2
cargo apk2 build --target aarch64-linux-android --lib --release
```

Set `ANDROID_HOME` and `ANDROID_NDK_ROOT` to your local Android SDK and NDK locations before building. See the [Slint Android guide](https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/android/) for setup details.

## Project structure

```text
.
├── docs/
│   ├── architecture.md
│   └── roadmap.md
├── src/
│   ├── lib.rs
│   └── main.rs
├── ui/
│   └── app-window.slint
├── build.rs
└── Cargo.toml
```

## Textbook content

Do not commit a copyrighted textbook PDF to this public repository. The book should be imported locally into the app during development or copied into the app's private on-device storage.
