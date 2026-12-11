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
- [x] Deepen Chapter 1 into a 13,448-word reference while preserving the supplied chapter's 1.1–1.4 structure; add 12 worked applications, 25 MCQs and current genomic references.
- [x] Add an expanded, research-checked Chapter 5 study text with worked problems, comparison tables, glossary and MCQ self-test.
- [x] Integrate Chapter 5 into the offline chapter library and search index.
- [x] Add Chapter 5 to the optional private-PDF import configuration.
- [x] Add an original, independently authored Chapter 4 — Single-Gene Inheritance (7,400+ words, worked problems, pedigree logic, glossary and 20 MCQs).
- [x] Integrate Chapter 4 into the offline chapter library, search index and chapter-order tests.
- [x] Define a 36-module master curriculum spanning foundations, molecular genetics, population genetics, clinical genetics, laboratory methods, bioinformatics, research and ethics.
- [x] Establish a consistent scientific content-authoring and review standard.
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
- [ ] Deepen Chapters 2–3 to match the mechanistic and applied depth of Chapters 1, 4 and 5.
- [ ] Add Chapter 6 — Chromosome Genetics and Cytogenomics.
- [ ] Add Modules 7–11 covering DNA replication/repair, gene expression, regulation, epigenetics and variant consequences.
- [ ] Add structured glossary, cross-chapter references, section-aware search and topic tags.
- [ ] Add spaced repetition, flashcards, case-based quizzes and progress tracking.
- [ ] Continue through the 36-module master curriculum in reviewed releases.

## Product boundaries
- Keep the app offline-first and text-first.
- Preserve original page images only in the user's private local package.
- Do not add accounts, cloud sync, ads, analytics or an AI tutor unless explicitly requested.
