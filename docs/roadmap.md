# Roadmap

## Phase 0 — Foundation
- [x] Create the Rust + Slint application scaffold.
- [x] Define the offline-first architecture and public-repository privacy boundary.
- [x] Add Android backend configuration and CI checks.

## Phase 1 — First supplied chapters
- [x] Inspect front matter and Chapters 1–3 supplied by the user.
- [x] Confirm the first three chapter PDFs contain 70 chapter pages, plus 24 front-matter pages.
- [x] Inspect the 20-page Chapter 5 PDF; the current supplied source set totals 114 pages including front matter.
- [x] Create original high-yield text notes for Chapters 1–3.
- [x] Add an expanded, research-checked Chapter 5 study text with worked problems, comparison tables, glossary and MCQ self-test.
- [x] Integrate Chapter 5 into the offline chapter library and search index.
- [x] Add Chapter 5 to the optional private-PDF import configuration.
- [ ] Add Chapter 4 (Single-Gene Inheritance) when its source PDF is supplied.
- [x] Add authoritative research references and editorial accuracy rules.
- [x] Add text-only import mode for users who do not want page images.

## Phase 2 — Reader foundations
- [x] Build a native Slint overview and chapter study view.
- [x] Add study-note full-text search.
- [x] Add local bookmarks for study chapters.
- [x] Add optional original-page image/text rendering.
- [x] Add page search and page navigation when a local package is installed.
- [x] Keep original PDFs, extracted textbook text and page images out of the public repository.

## Phase 3 — Validation and expansion
- [ ] Verify Rust compilation and tests in GitHub Actions.
- [ ] Build and install the Android APK on a real device.
- [ ] Add a safe in-app import flow for the private page package on Android.
- [ ] Test the reader with the user's private 114-page package.
- [ ] Review imported page numbering, headings, tables and figure references.
- [ ] Add Chapter 4 when supplied, then continue in source order with the same high-yield format.
- [ ] Expand the study search index with a structured glossary and more practice questions.

## Product boundaries
- Keep the app offline-first and text-first.
- Preserve original page images only in the user's private local package.
- Do not add accounts, cloud sync, ads, analytics or an AI tutor unless explicitly requested.
