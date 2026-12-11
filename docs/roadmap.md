# Roadmap

## Phase 0 — Foundation
- [x] Create Rust + Slint project scaffold.
- [x] Define a minimal reader interface.
- [x] Document MVP scope and architecture.

## Phase 1 — Inspect and import the book
- [ ] Inspect the supplied textbook PDF and its text layer.
- [ ] Detect chapters, headings, printed page numbers, tables, and figures.
- [ ] Build a local import pipeline without uploading the book to GitHub.
- [ ] Preserve original-page viewing for complex layouts.

## Phase 2 — Core reader
- [ ] Chapter and section catalogue.
- [ ] Reader with page/section navigation.
- [ ] Save and restore last reading position.
- [ ] Bookmarks.

## Phase 3 — Search and Android
- [ ] SQLite FTS5 full-text index.
- [ ] Search results with chapter and page references.
- [ ] Android build and install testing on a real device.
- [ ] Verify offline behaviour.

## Explicitly out of scope
AI tutor, flashcards, quizzes, social features, accounts, cloud sync, ads, and analytics.
