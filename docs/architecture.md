# Architecture

## Product direction

The reader has five connected, offline-capable content layers:

- **Built-in study companion:** original, expanded notes for Chapters 1–13 are compiled into the Rust application. Chapters 10–13 are source-aligned syntheses of the supplied textbook chapters; Chapter 4 remains independently authored single-gene inheritance material.
- **Chapter-wise One-liners:** 526 original, high-yield revision statements cover all thirteen chapters, with at least 40 per chapter.
- **MCQ practice:** 50 original, explained questions cover Chapters 9–13. Learners can filter by chapter, select an answer, reveal the correct option and explanation, and reset a question.
- **Visual learning:** 29 PlantUML mindmaps cover all thirteen chapters. Each opens in the existing image-style viewer with zoom and pan; rendered SVGs are generated locally or in CI for offline use.
- **Optional original-page package:** the user's own PDFs are processed locally into page images, extracted text and navigation metadata. This package is not stored in the public repository.

This separation keeps the public project lightweight, preserves the text-first reader and avoids uploading copyrighted source material.

## Components

- **UI (Slint):** Android-first navy/teal interface with persistent touch navigation, chapter library, chapter-filtered One-liners tab, interactive MCQ practice, typography-led study view, search, bookmarks, palette selection and optional original-page reader. See docs/ui-design.md for the visual system and layout rules.
- **Branding:** one teal-and-gold DNA-helix icon is shared by the masthead, desktop window, README and Android launcher.
- **Core (Rust):** embedded study content, manifest loading, chapter/page navigation and callback wiring.
- **Search (SQLite FTS5):** separate full-text indexes for study notes and imported page text.
- **Local state (SQLite):** bookmarks and last reading position.
- **Local book package:** optional page images, extracted page text, sections, figures and source metadata.
- **Importer (Python):** PyMuPDF extracts page text and optionally renders WebP page images. It is a developer-side preparation tool; the Android application remains Rust.

## Search flow

Search queries are normalized into FTS5 prefix terms. Study-note hits and imported-page hits are combined in the results list. Each result retains its target type:

- a study-note hit opens its chapter;
- a page hit opens the corresponding original source page.

The built-in study chapters (1–13) are indexed on app startup, with chapter-wise One-liners and relevant MCQ prompts, options, answers and explanations appended to the corresponding search documents. The master curriculum and content-authoring standard define the planned expansion across 36 genetics modules. If a local manifest exists, its page text is indexed as well.

## Page rendering

When an imported page has an image path and the image exists, Slint displays the original page image. If the package is text-only, or a page image is absent, the extracted page text remains available. This makes image rendering optional rather than a dependency of the app.

## Android storage

The Android build uses Slint's Android activity backend. Built-in study notes are compiled into the application. An optional local page package is searched for in the application's private data directory at book-package/. The current UI does not yet include a document-picker import flow.

## AI-agent operating contract

The repository-root `EMPIRE_MANIFEST.json` records the approved project direction, active development branch, current milestone, architecture boundaries, and handoff rules. Validate it against `EMPIRE_MANIFEST.schema.json` before relying on it.

The manifest records intent and verified checkpoints; GitHub remains authoritative for live branch heads, pull-request state, commits, workflow runs, artifacts, and repository settings. If those sources disagree, verify the live state and reconcile the manifest rather than following stale instructions.

The active development branch is `genetics-depth-foundation`; PR #1 targets `main`. Do not use the older `agent/android-apk-builder` branch unless the user explicitly changes direction. The Rust checks workflow validates the manifest schema. Project policy prohibits direct commits to `main`, but repository branch-protection enforcement has not been fully verified through the current integration.

## Android build pipeline

The Android build is reproducible through \`.github/workflows/android-apk.yml\` and the local \`scripts/run-android-build.sh\` helper.

- **Target:** \`aarch64-linux-android\` / \`arm64-v8a\`, Android API 26 minimum and API 35 target.
- **Toolchain:** Java 17, Rust stable, Android platform 35, build tools 35.0.0, NDK 30.0.16248370 and cargo-apk2 1.5.0.
- **Build checks:** \`cargo check --all-targets\`, \`cargo test\`, Python importer syntax and example book-config validation.
- **Packaging:** \`cargo apk2 build --target aarch64-linux-android --lib --release\`. Android package metadata in Cargo.toml declares the app ID, activity, target, and shared C++ runtime packaging required by the Slint Android renderer.
- **Verification:** the workflow checks for the ARM64 native library and verifies the APK signature with Android build-tools \`apksigner\`.
- **Artifact:** \`human-genetics-reader-arm64.apk\` is uploaded as \`Human-Genetics-Reader-Android-APK\` and retained for 30 days.

The workflow supports manual \`workflow_dispatch\` builds. It also runs on pushes to main, the Android-builder branches and the active \`genetics-depth-foundation\` development branch, plus pull requests targeting main. The local script can build directly to \`dist/\`, or push the current branch, wait for Actions and download the artifact when requested.

By default, the workflow generates an ephemeral development keystore. If both `ANDROID_RELEASE_KEYSTORE_BASE64` and `ANDROID_RELEASE_KEYSTORE_PASSWORD` are configured as GitHub Actions repository secrets, it validates and reuses that development keystore; if neither is configured, it falls back to an ephemeral key, and if only one is configured, the build fails. Never commit the keystore or password. This is not a Play Store release-signing setup. Source PDFs, extracted textbook text and page images remain outside the APK build pipeline and are not uploaded as workflow artifacts.

## Privacy and copyright

The public repository must not contain source textbook PDFs, extracted textbook page text or page images. Those files remain in the ignored local .local-book/ directory or another private location selected through HGR_BOOK_DIR.
