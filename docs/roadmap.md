# Roadmap

## Product guardrails

- Keep the app native Rust + Slint, offline-first and text-first.
- Preserve all thirteen existing chapter files, chapter IDs, section anchors, search targets, navigation callbacks and study material.
- Keep the stable Android application ID: com.frst.humangeneticsreader.
- Do not add, upgrade or remove Cargo dependencies without explicit approval.
- Never commit private textbook PDFs, extracted source pages, page images, local book packages or signing secrets.
- Do not add accounts, cloud sync, ads, analytics, telemetry or remote AI services.

## Completed foundation

- [x] Rust + Slint application for Android and desktop.
- [x] SQLite FTS5 search, local bookmarks and reading-state storage.
- [x] Optional private local book-package importer and text-only mode.
- [x] Thirteen built-in study chapters (1–13), including the independently authored Chapter 4.
- [x] Chapter-wise hierarchical contents navigation and direct jumps for all thirteen chapters.
- [x] 780 One-liners: exactly 60 revision statements per chapter.
- [x] Twenty-five PlantUML mindmap sources covering all thirteen chapters.
- [x] Two additional inheritance diagrams and three Chapter 9 educational figures.
- [x] Full-screen mindmap viewer with zoom and scroll-based panning.
- [x] Native comparison-table rendering.
- [x] Light/dark mode and teal, violet and amber accent palettes.
- [x] GitHub Actions for Rust checks, Android ARM64 APK and signed AAB builds.
- [x] Regression validation for mindmap wiring, One-liner coverage, release signing and ARM64 package contents.

## Current milestone — M3: visual quality, study workflow and final verification

### Visual refinement

- [x] Audit the current Slint layout, navigation, typography, map wiring and mobile constraints.
- [x] Make the masthead title flexible and reduce fixed-width controls for narrow phones.
- [x] Raise the smallest interface text sizes for readability.
- [x] Collapse the Visual Learning resources by default; keep every map and figure available on demand.
- [x] Reduce inline map-preview height while retaining the full-screen zoom/pan viewer.
- [ ] Inspect the new layout on a physical Android device at narrow and standard phone widths.
- [ ] Verify light/dark mode and all three accent palettes for contrast and clipping.
- [ ] Verify the six bottom-navigation destinations and system-bar safe areas on the target device.

### Study workflow

- [x] Implement and test a format-aware Rust parser for all 226 MCQs, including structured stems, four options, correct answers and explanations.
- [x] Wire all 202 structured questions into the Quiz UI with chapter filtering, selectable options, per-question feedback, explanations, session scoring and reset.
- [x] Retain the separate short-answer self-tests in Chapters 2 and 3 rather than misclassifying them as MCQs.
- [ ] Complete physical-device QA for the 226-question Quiz screen, chapter filtering, selection, feedback, scoring and reset.
- [ ] Consider a separate randomized/timed exam mode only if it adds value without cluttering the study-practice workflow.
- [x] Preserve the existing 780 One-liners and provide chapter-specific filtering from both the drawer and the filter control.
- [x] Collapse non-selected One-liner groups and inactive Quiz cards so they do not leave blank layout space; retain answer state while navigating questions.
- [ ] Verify all 25 mindmaps open correctly, remain legible at phone scale and pan/zoom without clipping.
- [ ] Review tables, long scientific terms, section navigation and reader font-size controls on-device.

### Scientific and editorial quality

- [ ] Review every chapter against its learning outcomes and cited sources; correct only demonstrable errors.
- [ ] Investigate structural differences in Chapters 2, 3 and 5 (including recall/self-test and reference-section conventions) before changing content.
- [ ] Review the relative depth of Chapters 10–13 without expanding them merely to increase word count.
- [ ] Check all MCQ answers, explanations, references, terminology, calculations and cross-chapter links.
- [ ] Keep citations and uncertainty/caveats attached to claims where needed.

### Branch and release integrity

- [ ] Reconcile the nine main-branch commits with the richer development branch without overwriting either side.
- [ ] Resolve the current main-branch Slint parse failure on the correct integration path; do not copy its malformed UI file into the development branch.
- [ ] Keep PR #1 open until the owner authorizes merge/replacement and conflicts are resolved.
- [ ] Run Rust checks, unit tests, manifest schema validation, study-asset validation and release-contract validation on the final integration commit.
- [ ] Confirm APK/AAB workflows and signing checks on the final release candidate.
- [ ] Complete physical-device installation, navigation, reading, table and visual-resource QA.

## Deferred

- Android in-app import of the user's private original-page package.
- Further standalone study systems, simulations, spaced repetition or AI features.
- Any chapter beyond Chapter 13.

These remain deferred until M3 is stable and the owner approves the next phase.

### MCQ upscaling checkpoint — 15 December 2026

- The interactive Quiz now contains 226 MCQs across all thirteen chapters. Chapters 2 and 3 have dedicated MCQ sections while retaining their original short-answer exercises.
- C2/C3 upgrades are complete for Chapters 1–10 (178 questions); Chapters 11–13 remain in sequence.
- Chapter 10 has 15 questions covering all ten learning outcomes, with plausible mechanism-based distractors and explanations.
- Physical Android interaction QA for chapter selection, answer-state retention, feedback, score/reset and scrolling remains pending.

### Final C2/C3 bank checkpoint — 15 December 2026

- The interactive Quiz now contains 226 MCQs across all thirteen chapters. Chapters 1–10 contain 178; Chapters 11, 12 and 13 contain 15, 17 and 16 respectively.
- All chapters have completed the C2/C3 upgrade. The final three chapters now include clinical, molecular and cytogenetic edge cases, with explanations and complete learning-outcome/cognitive/difficulty mapping.
- Global correct-answer positions: A/B/C/D = 59/58/57/52. CI validates both MCQ maps and the 226-question parser bank.
- Physical Android interaction QA remains pending.
