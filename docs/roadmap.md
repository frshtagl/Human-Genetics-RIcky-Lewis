# Roadmap

## Phase 0 — Foundation
- [x] Create the Rust + Slint application scaffold.
- [x] Define the offline-first architecture and public-repository privacy boundary.
- [x] Add Android backend configuration and CI checks.
- [x] Add the canonical AI-agent project manifest and separate Draft 2020-12 schema; validate the manifest in GitHub Actions.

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

## Current milestone — M3: complete the nine-chapter Human Genetics study library

- [x] Expand original, offline-first study notes across all nine built-in chapters.
- [x] Add chapter-wise PlantUML coverage and focused maps for dense mechanisms (21 maps total).
- [x] Add a dedicated full-screen image viewer with zoom and scroll/swipe/drag panning.
- [x] Expand the One-liners bank to 363 distinct revision statements (at least 40 per chapter).
- [x] Expand Chapter 3 with meiotic segregation errors, mosaicism, cfDNA screening, diagnostic testing and age-related oocyte aneuploidy.
- [x] Add DNA damage and repair pathways, clinical examples and pathway-selection practice to Chapter 9.
- [x] Correct cross-chapter references, source status, guideline scope, section numbering and escaped-newline formatting found during editorial review.
- [ ] Complete the scientific/editorial audit of all nine chapters, including worked calculations, MCQ explanations and reference quality.
- [ ] Install the current APK on a physical Android device and inspect navigation, dark mode, font sizes, tables, mindmap touch-pan and zoom.
- [ ] Run final Rust checks, tests, manifest validation, PlantUML rendering and signed APK/AAB builds after the editorial pass.

## Deferred until M3 is complete

- [ ] Add a safe in-app import flow for the user's private page package on Android.
- [ ] Test the reader with the private source package and review page numbering, headings, tables and figure references.
- [ ] Consider further study systems or standalone apps only after the current reader and content library are stable and the user approves the next phase.

## Product boundaries
- Keep the app offline-first and text-first.
- Preserve original page images only in the user's private local package.
- Do not add accounts, cloud sync, ads, analytics or an AI tutor unless explicitly requested.


## M3 visual study expansion and release hardening

- [x] Add a PlantUML mindmap for every built-in chapter, plus focused maps for stem-cell potency, pedigree risk, DNA repair and sequencing (21 maps total).
- [x] Add chapter-wise one-liners with at least 30 distinct revision points per chapter (363 total).
- [x] Add CI validation for one-liner coverage, mindmap source/rendered assets and UI wiring.
- [x] Preserve the signed AAB workflow and add a regression guard for its build, signing, ARM64 contents and artifact-upload requirements.
- [ ] Verify the expanded mindmap viewer's pan and zoom behaviour on a physical Android device.
- [x] Confirm the signed AAB artifact and verify that its signer-certificate SHA-256 matches the persistent upload keystore.
