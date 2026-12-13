# Architecture

## Product direction

Human Genetics is a native Rust + Slint, offline-first study reader for Android and desktop. The app is deliberately text-first: core study material, search, bookmarks and visual learning work without an internet connection. The optional original-page package is private and remains on the user's device.

## Content layers

- **Built-in study library:** thirteen embedded chapter files (Chapters 1–13). Chapter 4 is independently authored single-gene inheritance material; it does not reconstruct an unavailable source-textbook chapter.
- **Chapter-wise One-liners:** 780 original, exam-focused revision statements, exactly 60 per chapter. The dedicated tab groups them by chapter and supports a chapter filter.
- **Visual learning:** 25 PlantUML mindmap sources cover all thirteen chapters. The build script renders the SVG assets locally during CI. Two additional inheritance diagrams (Punnett square and pedigree patterns) and three Chapter 9 reference figures are bundled for offline use.
- **MCQ practice:** the chapter files contain 138 distinct MCQs across Chapters 1 and 4–13. The Rust data layer now parses all 138 into structured question stems, four options, correct-option indices and explanations. The current Quiz UI still displays only 32 from Chapters 10–13; wiring the full bank into interactive practice is the next step. Chapters 2 and 3 use separate short-answer self-tests. Source layouts include separate A–D option lines with inline answers (Chapters 1, 4 and 5), separate answer-key sections (Chapters 6–9), and inline A–D choices with inline answers (Chapters 10–13).
- **Optional original-page package:** the user's own PDFs can be processed locally into page images, extracted text and navigation metadata. This package is not stored in the public repository.

This separation keeps the public project lightweight, offline-capable and respectful of source-textbook copyright.

## Components

- **UI (Slint):** Android-first interface with Home, 1-Liners, Quiz, Search, Saved and Reader destinations; chapter navigation; collapsible visual resources; adjustable reading typography; light/dark mode; teal/violet/amber accent palettes; search, bookmarks and optional original-page reading. See docs/ui-design.md.
- **Core (Rust):** embedded chapter metadata and content, text parsing, table parsing, section/subsection navigation, search-document preparation and UI callback orchestration.
- **Search (SQLite FTS5):** full-text indexes for all thirteen built-in study chapters and optional imported page text.
- **Local state (SQLite):** bookmarks, search indexes and last reading position.
- **Visual asset pipeline:** PlantUML source files live in assets/mindmaps/src; scripts/render-mindmaps.sh creates local SVGs for validation and packaging. Do not mistake uncommitted generated SVGs for missing source maps.
- **Local book package:** optional page images, extracted page text, sections, figures and source metadata.
- **Importer (Python):** PyMuPDF extracts page text and optionally renders WebP page images. It is a developer-side preparation tool; the Android application remains Rust.

## Search flow

Search queries are normalized into FTS5 prefix terms. Study-note hits and imported-page hits are combined in the results list. Each result retains its target type:

- a study-note hit opens the matching chapter;
- a page hit opens the corresponding original source page.

All thirteen built-in chapters are indexed on app startup, with chapter-wise One-liners appended to the corresponding search documents. If a private local manifest exists, its page text is indexed as well.

## Chapter navigation and visual learning

The Rust content layer parses numbered headings and subsections into stable block indices. The Slint contents panel uses those indices to jump to the matching reader block; preserve existing chapter IDs, section labels, block-index relationships and callbacks.

Each chapter's visual resources are shown in a collapsible section so the chapter text remains immediately accessible. Opening a mindmap launches the existing full-screen viewer with zoom and scroll-based panning. The visual assets are local; no network request is required at runtime.

## Page rendering and Android storage

When an imported page has an image path and the image exists, Slint displays the original page image. If the package is text-only, or an image is absent, extracted page text remains available. Built-in study notes are compiled into the application. An optional page package is searched for in the app's private data directory at book-package/. The current UI does not yet include a document-picker import flow.

## Android build pipeline

The app ID remains com.frst.humangeneticsreader. The native target is aarch64-linux-android / arm64-v8a, minimum Android API 26 and target API 35. GitHub Actions builds the APK and signed AAB; the AAB workflow verifies the upload-key certificate identity. Do not change the application ID, signing identity, build targets or workflows without an explicit reason and regression checks.

## AI-agent operating contract

Read EMPIRE_MANIFEST.json, EMPIRE_MANIFEST.schema.json, docs/MASTER_PLAN.md and docs/AI_HANDOFF.md before changing the project. The manifest records intent and guardrails; GitHub is authoritative for live branch heads, PR state, commits, workflow runs and artifacts.

The approved active development branch is genetics-depth-foundation. PR #1 targets main and must not be merged, retargeted or replaced without user authorization. At the latest audit, main and the development branch had diverged; reconcile their changes deliberately before attempting integration. Never commit directly to main, force-push or rewrite shared history.

## Privacy and copyright

The public repository must not contain source textbook PDFs, extracted textbook page text, original page images, private local book packages, signing keystores, passwords or tokens. Keep .local-book/ and local import configuration private and untracked. Public content may include original explanatory notes, app source code and bibliographic references.
