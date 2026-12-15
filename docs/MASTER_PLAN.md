# Human Genetics — Master Upgrade Plan

Status snapshot: 15 December 2026. This document describes the verified development baseline and the next controlled upgrade steps. Always refresh live GitHub state before acting.

## 1. Target product

A polished, high-density, low-bloat Human Genetics reference and exam-revision app built with Rust + Slint. It must run offline, remain fast on Android, preserve the existing study library and make dense scientific material easier to navigate.

The goal is not to decorate every screen. The goal is better hierarchy, legibility, navigation and visual learning with minimal extra runtime cost.

## 2. Verified development baseline

Repository: frshtagl/Human-Genetics-RIcky-Lewis  
Default branch: main  
Approved development branch: genetics-depth-foundation  
Stable Android application ID: com.frst.humangeneticsreader  
Technology: Rust 2024, Slint 1.19, SQLite FTS5, Android ARM64.

Latest Rust-verified development commit: 3b54daf808de3c05bbb09d29f5ed1db2bef53223.

- Thirteen built-in chapter files, Chapters 1–13.
- 780 One-liners, exactly 60 per chapter.
- Twenty-five PlantUML mindmap sources covering all thirteen chapters.
- Two additional inheritance diagrams and three Chapter 9 reference figures.
- Chapter-wise hierarchical contents navigation and direct jumps.
- Native text/table rendering, adjustable reading font size, bookmarks and FTS5 search.
- Light/dark mode and teal, violet and amber accent palettes.
- Full-screen mindmap image viewer with zoom and scroll-based panning.
- Interactive Quiz with 226 MCQs across all thirteen chapters, chapter filtering, selectable options, per-question feedback, explanations, session score and reset. Chapters 2 and 3 retain their short-answer exercises alongside MCQs.
- Default application UI baseline: the newer expandable global study drawer, seven navigation destinations, chapter/section jumps, dark/light mode, teal/violet/amber palettes, and one-question-at-a-time Quiz with chapter filtering and previous/next controls. Do not restore the older navigation layout.
- Android compile/target SDK: API 36 (build-tools 36.0.0).


The original 138-question baseline has a first-pass key review, a primary learning outcome and a provisional difficulty label. Chapters 1 and 2 have now received a second-pass C2/C3 upgrade, including 43 questions with stronger distractors and expanded rationales; the current bank has 156 questions. Chapter 4 Q13 now tests two-generation transmission and age-specific phenotype risk (LO08). The Q05/Q15 overlap has been resolved: Q05 tests why father-to-son X-linked transmission is incompatible, while Q15 tests maternal transmission and carrier-daughter risk. The revised Quiz and map overlay have been rendered at 360 logical pixels. Next verify touch panning, rotation and return navigation on Android.
- Optional private local textbook package; private PDFs and extracted pages remain outside the public repository.

Latest verified checks and Android artifacts (not all from the same commit):

- Rust checks: run 49079405586 — passed on commit 3b54daf808de3c05bbb09d29f5ed1db2bef53223; all 30 tests passed.
- Latest signed Android APK: run 49078413190 — passed on commit 0ce6a611487402b615dfb6b78d70bab8415f7bf2; artifact 16661566546, 12,819,027 bytes.
- Latest signed Android AAB: run 49078413182 — passed on commit 0ce6a611487402b615dfb6b78d70bab8415f7bf2; artifact 16660907415, 21,773,611 bytes. The workflow verified the AAB signature and matched the persistent upload key.
- New APK/AAB runs for the current 3b54 source are in progress; verify them before calling that commit fully release-verified.

The current source baseline has passed Rust checks and tests. The latest signed APK/AAB artifacts are from the prior 0ce6 commit; builds for 3b54 are in progress. Physical-device installation, touch, layout and visual QA remain outstanding.

Integration candidate: `codex/default-ui-course-integration`, based on the newer reader UI and the updated 13-chapter content. The new UI is the default application layout in this candidate; API 36 and signed APK/AAB checks must pass before promotion to the approved development branch.

PR #7 is merged into `genetics-depth-foundation`; the new drawer UI is now the default application interface on the approved development branch. PR #1 remains the promotion route to the repository default branch `main` and must pass all required checks before merge.

## 3. Repository integrity warning

The new UI and updated course are now merged into genetics-depth-foundation through PR #7. Main remains the repository default until PR #1 is merged. Main has nine commits since common ancestor `945dce839e93ca457b5e896bc3c7fb0c4bd66c7c`, changing eight overlapping UI/content files; every main file path is present in the development tree. Reconcile by merging main as a second parent of genetics-depth-foundation while selecting the integrated development tree for the overlapping files, then verify PR #1 and its checks.

Do not merge, reset, force-push, close or retarget PR #1 without owner authorization. Do not copy files between branches merely to clear conflicts. Reconcile the nine main-only commits deliberately after reviewing their actual diffs and obtaining the owner's integration approval.

## 4. Static UI audit

The development Slint interface is approximately 2,141 lines. The following are source-level findings; real device appearance and touch behaviour still require physical-device QA.

1. Several supporting labels were only 8–10 px, which is unnecessarily small on phones.
2. The masthead used a fixed-width title plus fixed controls and a Back button, creating a potential overflow risk at the 360 px minimum viewport.
3. Twenty-five map viewers, two inheritance diagrams and three figures were placed inline before the chapter body. This can force users to scroll through a long visual stack before reaching the text.
4. The map viewer already supports an Open Image flow, full-screen display, zoom and scroll-based panning. Preserve it.
5. The newer UI uses an expandable drawer with seven destinations (Home, One-Liners, Mindmaps, Quiz, Search, Saved and Original Reader); persistent bottom navigation is removed to preserve reading space.
6. The chapter files contain 138 distinct MCQs across Chapters 1 and 4–13. The Rust parser extracts all 138 with structured options and explanations, and the Quiz UI now supports selectable answers, per-question feedback, chapter filtering, session scoring and reset. Chapters 2 and 3 retain short-answer self-tests.
7. README, manifest, master plan, AI handoff and curriculum now describe the live thirteen-chapter, 780-One-liner and 138-question interactive Quiz state; keep them synchronized with future changes.
8. Structural review flags to investigate (not automatic proof of missing content): Chapters 2 and 3 do not use the same ACTIVE RECALL / MCQ SELF-TEST markers as most other chapters, and Chapter 5 does not use the same SELECTED REFERENCES marker. Review the actual chapter text before changing it.

## 5. Execution plan

### Phase A — Preserve and document the project

- [x] Identify the real repository, approved development branch and open PR.
- [x] Compare main and development branch heads.
- [x] Verify all thirteen chapter files and the 780 One-liners.
- [x] Count mindmap sources and inspect the viewer wiring.
- [x] Verify Rust checks and all 30 tests on commit 3b54daf808de3c05bbb09d29f5ed1db2bef53223; verify signed APK/AAB on the latest completed artifact commit 0ce6a611487402b615dfb6b78d70bab8415f7bf2.
- [x] Synchronise README, manifest, master plan, AI handoff and curriculum with the current 138-question interactive Quiz and CI evidence.
- [x] Add this master plan and a durable AI handoff document.
- [x] Correct stale architecture, roadmap and UI design documentation.

### Phase B — Visual refinement without content loss

- [x] Make the masthead title flexible and reduce fixed-width controls for narrow phones.
- [x] Raise the smallest interface font sizes while retaining the adjustable chapter-reading size.
- [x] Collapse the Visual Learning resources by default; keep every map and figure available on demand.
- [x] Reduce inline map-preview height while retaining the full-screen zoom/pan viewer.
- [x] Fit every map to the live canvas using its intrinsic aspect ratio. Verify zoom and reset on phone-width previews and the wider canvas. Restore the shared reader icon from its vector source.
- [ ] Verify the masthead, drawer overlay, status/navigation-bar spacing and touch targets on a physical Android device.
- [ ] Inspect light/dark mode and teal/violet/amber palettes on-device.
- [ ] Verify long titles, tables, TOC rows and all visual assets at 360 px and standard phone widths.

### Phase C — Improve the study workflow

- [x] Implement and test a format-aware Rust parser for all 138 existing MCQs, including four options, correct-option indices and explanations.
- [x] Wire all 138 questions into the Quiz UI with chapter filtering, selectable answers, immediate feedback, original explanations, session score and reset.
- [x] Preserve the distinct short-answer self-tests in Chapters 2 and 3; do not invent options or answers.
- [ ] Complete physical-device QA for quiz interaction, filter/reset behaviour and performance when All MCQs is selected.
- [ ] Keep timed/randomized examination mode as an optional future feature; current mode is intentionally untimed.
- [x] Implement one-question-at-a-time Quiz navigation with chapter filtering, previous/next controls and session progress; keep the 138-question bank and Chapters 2–3 short-answer exercises intact.
- [ ] Add optional offline spaced repetition after Quiz attempts can be stored safely in SQLite.
- [x] Retain exactly 780 One-liners, replace two duplicates and enforce exactly 60 unique statements per chapter in CI.
- [ ] Test chapter filters, search, bookmarks and navigation state for regressions.

### Phase D — Scientific and editorial quality

- [x] Complete focused scientific audits of Chapters 10–13 against their supplied sources, learning outcomes, references and existing anchors.
- [x] Strengthen Chapter 10 translation fidelity, tRNA charging, ribosome sites, targeting and protein quality control.
- [x] Strengthen Chapter 11 DNA methylation, histone-mark context, miRNA processing and noncoding genome coverage.
- [x] Correct Chapter 12's duplicated BER explanation and add repeat expansions, NMD, variant classification and repair mechanisms.
- [x] Strengthen Chapter 13 karyotype notation, method limitations, cfDNA screening, chromothripsis and UPD.
- [x] Remove duplicate One-liners and enforce exactly 60 unique statements per chapter in CI.
- [x] Complete a focused structural, learning-outcome, reference and assessment audit of Chapters 1–9; Chapter 4 is independently authored and was reviewed against its own objective map because no source chapter PDF is included.
- [x] Review Chapters 2, 3 and 5 structural conventions; expand Chapter 2 learning outcomes and restore source-aligned Chapter 3 outcomes.
- [x] Correct Chapter 2's four-class biological-molecule explanation, distinguish lipid classification from covalent polymer structure, and add aligned active recall, high-yield and One-liner material.
- [x] Correct Chapter 3's PCSK9 gain-of-function/loss-of-function distinction and clarify the inherited early-life LDL-C elevation of familial hypercholesterolaemia; add a self-test, high-yield point and references.
- [x] Reorganise the research-source index into chapter order, add the missing Chapter 6 source section, and align content-format documentation with thirteen chapters and 780 One-liners.
- [x] Validate the 138-question bank's parser structure and answer-position distribution through automated regression checks; correct the ambiguous maternal mtDNA stem and rebalance answer positions.
- [x] Complete a first-pass scientific/key review of all 138 MCQs; record coverage and revisions in `docs/mcq-audit/MCQ_QUALITY_AUDIT.md`.
- [x] Refocus four under-tested questions to cover Hardy–Weinberg carrier-frequency calculation, epistasis, Manhattan-plot interpretation and nucleosome/chromatin packaging without increasing the 138-question bank.
- [x] Map all 138 MCQs to one primary chapter learning outcome and assessed topic; assign provisional Basic/Intermediate/Advanced difficulty labels in `docs/mcq-audit/MCQ_LEARNING_OUTCOME_MAP.csv`.
- [x] Expand Chapter 10 MCQ coverage from four to seven objectives using existing question slots.
- [x] Broaden Chapter 12 to eight objectives in eight questions, including mosaicism and exon skipping.
- [x] Reproduce the blank One-liners and Quiz chapter filters at 360 px and supply the selected chapter rows before layout.
- [ ] Complete second-pass distractor calibration and compare question weighting against the intended examination blueprint.
- [ ] Introduce stable concept IDs and section-level cross-chapter links after the complete content audit.
- [x] Check Chapters 10–13 for adequate mechanism depth without padding word count.
- [ ] Complete the remaining line-by-line clinical/source verification of all thirteen chapters, including caveats, calculations, terminology, references and cross-chapter links.
- [x] Reorder the existing 138 MCQ answer options to remove deterministic letter cycles while preserving every stem, distractor, correct-answer text, explanation, question count and the global 35/35/34/34 answer-position distribution.
- [x] Add a Rust regression test that rejects triple-identical answer positions and repeated four-question answer patterns within a chapter.
- [x] Add the missing adult-onset disease coverage to Chapter 3, with current NIDDK, CDC, NIA and NCI references.
- [x] Add a worked Hardy–Weinberg carrier-frequency calculation to Chapter 1, with explicit assumptions and a population-level interpretation caveat.
- [x] Add Manhattan-plot interpretation to Chapter 7, including the genomic-position and −log10(P) axes, significance threshold and causality/effect-size limitations.
- [x] Clarify Chapter 8's distinction between common polygenic psychiatric risk and rare high-impact syndromic neurodevelopmental variation; update its high-yield one-liner.
- [x] Update the existing Chapter 1, 7 and 8 mindmaps to reflect Hardy–Weinberg calculations, Manhattan-plot interpretation and common-versus-rare psychiatric genetic architecture; retain all 25 mindmap source files.
- [ ] Introduce stable concept IDs and section-level cross-chapter links only after the content audit establishes the authoritative concept map.
- [ ] Add applied genetics exercises only where they test a distinct skill not already covered by chapter examples or MCQs.
- [ ] Preserve original meaning, existing anchors and source distinctions.

### Phase E — Integration and release

- [x] Reconcile main's nine commits by merging main history into genetics-depth-foundation, preserving all main paths and selecting the integrated new UI/course versions for the eight overlapping legacy files.
- [x] Replace the superseded main-branch Slint UI with the validated drawer-based reader UI through the reviewed development promotion.
- [ ] Keep PR #1 open until the owner authorizes integration and conflicts are resolved.
- [ ] Run Rust checks, unit tests, manifest schema validation, study-asset validation and release-contract validation on the final candidate.
- [ ] Verify APK/AAB workflows and signing when the release candidate is ready.
- [ ] Complete physical-device install, navigation, reading, tables, maps and upgrade QA.

## 6. Non-negotiable preservation rules

- Never delete or silently rewrite any of the thirteen chapter files.
- Preserve chapter IDs, section anchors, block-index relationships, search targets and Rust/Slint callbacks.
- Preserve all 780 One-liners: exactly 60 unique statements per chapter; replace duplicates or weak points only with a justified, source-aligned improvement.
- Preserve all 25 mindmap sources, their local SVG generation, the two inheritance diagrams and the three Chapter 9 figures.
- Keep Rust + Slint, SQLite FTS5 and the offline-first model.
- Do not add Cargo dependencies without explicit user approval.
- Do not change the Android application ID, package signing identity or build toolchain casually.
- Do not commit private PDFs, extracted source pages, page images, private book packages or secrets.
- Do not wait for APK/AAB completion as a blocker unless the owner asks; never claim a build passed before GitHub reports success.

## 7. Definition of done

The app is ready when all thirteen chapters and their navigation remain intact; the 780 One-liners (exactly 60 unique points per chapter) and visual assets are preserved; the interface is readable and unclipped on real Android devices; visual resources do not obstruct the reading flow; quiz interactions are useful and accurate; offline operation remains intact; scientific content has been reviewed; and required CI and device checks pass.


## 6. Chapter-by-chapter MCQ upscaling (started 15 December 2026)

The owner has requested a full-bank quality upgrade across all thirteen chapters, proceeding one chapter at a time. C2 (understanding) and C3 (application) stems should dominate. Distractors must be plausible and misconception-based; explanations must justify the correct answer and explain why tempting alternatives fail. Every item must be mapped to a learning outcome, cognitive level and difficulty.

### Chapter 1 — completed first pass

- Retained all 25 stable question IDs and the existing parser-compatible format.
- Rewrote all 25 stems to assess C2/C3 reasoning: 9 C2 and 16 C3; 9 Intermediate and 16 Advanced.
- Mapped all sixteen Chapter 1 learning outcomes.
- Expanded answer explanations and balanced correct-answer positions A/B/C/D = 7/6/6/6.
- Updated `docs/mcq-audit/MCQ_LEARNING_OUTCOME_MAP.csv` and `docs/mcq-audit/MCQ_QUALITY_AUDIT.md`.

### Remaining sequence

1. Chapter 2 — add an MCQ section while retaining its short-answer exercises.
2. Chapter 3 — add an MCQ section while retaining its short-answer exercises.
3. Chapters 4–13 — audit and upgrade in order, preserving useful items and stable IDs.
4. After each chapter, validate parser count, four options, answer key, explanation, cognitive-level mapping, distractor quality and learning-outcome coverage. Run Rust checks before proceeding to the next chapter.
5. Update parser tests and chapter filters when Chapters 2 and 3 gain MCQs. Keep the Quiz offline and preserve the existing one-question-at-a-time interface.

Do not increase question counts without a learning-outcome or application-coverage reason.


### CI correction — 15 December 2026

The first Chapter 1 upgrade commit failed the shared asset validator because the existing `MCQ_LEARNING_OUTCOME_MAP.csv` validator requires its exact four-column schema. Preserve that file's schema and keep cognitive-level tags in the separate `MCQ_COGNITIVE_LEVEL_MAP.csv`. The failed validation occurred before Rust compilation or Android packaging; rerun the complete workflow after the schema correction.


The Chapter 1 C2/C3 mapping uses all sixteen outcomes present in the actual chapter objective block. A stale hard-coded count of twelve in `scripts/validate-study-assets.py` was corrected to sixteen; retain the chapter content and mapping as the source of truth.


### Chapter 2 — completed first pass

- Added 18 MCQs in a separate section; retained the original short-answer self-test.
- 8 C2 and 10 C3 questions; 8 Intermediate and 10 Advanced.
- Mapped all eleven Chapter 2 learning outcomes.
- Correct-answer positions A/B/C/D = 5/5/4/4, with no repeated four-item pattern.
- Updated parser tests, Quiz chapter-filter test, validator expected IDs, README, manifest, audit and handoff.
- Current bank: 156 MCQs across Chapters 1, 2 and 4–13. Chapters 2 and 3 retain their short-answer exercises alongside MCQs.

Next chapter: Chapter 3.


### Chapter 3 — completed first pass

- Added 20 MCQs in a separate section; retained the original short-answer self-test.
- 8 C2 and 12 C3 questions; 8 Intermediate and 12 Advanced.
- Mapped all eleven Chapter 3 learning outcomes.
- Correct-answer positions A/B/C/D = 5/5/5/5, with no repeated four-item pattern.
- Updated parser tests, Quiz chapter-filter tests, validator expected IDs, README, manifest, audit and handoff.
- Current bank: 176 MCQs across all thirteen chapters. Chapters 2 and 3 retain their short-answer exercises.

Next chapter: Chapter 9.


### Chapter 4 — completed second pass

- Rewrote all 20 existing MCQs without changing stable IDs or total bank count.
- 8 C2 and 12 C3 questions; 8 Intermediate and 12 Advanced.
- Mapped all nine Chapter 4 learning outcomes and updated cognitive-level metadata.
- Correct-answer positions A/B/C/D = 5/5/5/5, with no repeated four-item pattern.
- Updated parser test, quality audit, README/manifest status and handoff.
- Current bank remains 176 MCQs; Chapters 1–4 have completed the C2/C3 upgrade.

Next chapter: Chapter 5.


### Chapter 5 — completed second pass

- Rewrote all 20 existing MCQs without changing stable IDs or total bank count.
- 8 C2 and 12 C3 questions; 8 Intermediate and 12 Advanced.
- Mapped all eleven Chapter 5 learning outcomes and updated cognitive-level metadata.
- Correct-answer positions A/B/C/D = 5/5/5/5, with no repeated four-item pattern.
- Updated parser test, quality audit, manifest and handoff.
- Current bank remains 176 MCQs; Chapters 1–5 have completed the C2/C3 upgrade.

Next chapter: Chapter 6.


### Chapter 6 — completed first pass

- Rewrote nine existing MCQs and added six new items, for 15 total.
- 6 C2 and 9 C3 questions; 6 Intermediate and 9 Advanced.
- Mapped all seven Chapter 6 learning outcomes and updated cognitive-level metadata.
- Correct-answer positions A/B/C/D = 4/4/4/3, with no repeated four-item pattern.
- Updated parser tests, Quiz bank counts, asset validator, maps, audit and handoff.
- Current bank: 182 MCQs across all thirteen chapters.

Next chapter: Chapter 7.


### Chapter 7 — completed first pass

- Rewrote all 10 existing MCQs and added five new items, for 15 total.
- 6 C2 and 9 C3 questions; 6 Intermediate and 9 Advanced.
- Mapped all nine Chapter 7 learning objectives and updated cognitive-level metadata.
- Correct-answer positions A/B/C/D = 4/4/4/3, with no repeated four-item pattern.
- Updated parser tests, Quiz bank counts, asset validator, maps, audit and handoff.
- Current bank: 187 MCQs across all thirteen chapters.

Next chapter: Chapter 8.


### Chapter 8 — completed first pass

- Rewrote all 10 existing MCQs and added five new items, for 15 total.
- 6 C2 and 9 C3 questions; 6 Intermediate and 9 Advanced.
- Mapped all eight Chapter 8 learning objectives and updated cognitive-level metadata.
- Correct-answer positions A/B/C/D = 4/4/4/3, with no repeated four-item pattern.
- Updated parser tests, Quiz bank counts, asset validator, maps, audit and handoff.
- Current bank: 192 MCQs across all thirteen chapters.

### Chapter 9 — second-pass review

All seven objectives are represented across 15 questions (6 understanding, 9 application). The bank covers 195 questions across 13 chapters. The replication map now focuses on strand polarity, parental-strand inheritance and fragment completion.

Chapter 10 is now upgraded to 15 C2/C3 questions covering all ten objectives; continue with Chapter 11, then Chapters 12–13.

### Chapter 10 — C2/C3 upgrade and chapter-selection corrections

- Rewrote all eight existing Chapter 10 MCQs without discarding their original learning targets and added seven application-focused questions, bringing Chapter 10 to 15 items.
- All ten learning outcomes are mapped. The bank contains 6 C2 and 9 C3 items, with 8 Intermediate and 7 Advanced difficulty labels; answer positions A/B/C/D = 4/4/4/3.
- Updated parser expectations, answer-position distribution, Chapter 10 parser assertions, learning-outcome map, cognitive-level map and asset validator. The total bank is now 202 MCQs.
- Fixed One-liner chapter selection so the Rust model supplies only the selected chapter's group and the drawer and ComboBox share the same filter state.
- Fixed Quiz labels for Chapters 2 and 3, which now correctly advertise both MCQs and retained short-answer practice. Inactive question cards collapse to zero height inside a zero-spacing layout while keeping their individual answer state.
- Rust, manifest, content and Android workflow verification is required before treating this checkpoint as complete. Physical-device QA remains pending.

### Final Chapters 11–13 C2/C3 upgrade — 15 December 2026

- Chapter 11: 15 MCQs (8 revised, 7 new), all 6 learning outcomes mapped; 6 C2 and 9 C3.
- Chapter 12: 17 MCQs (8 revised, 9 new), all 15 learning outcomes mapped; 6 C2 and 11 C3.
- Chapter 13: 16 MCQs (8 revised, 8 new), all 13 learning outcomes mapped; 6 C2 and 10 C3.
- The complete Quiz now contains 226 MCQs. Chapters 1–10 account for 178 questions; Chapters 11–13 account for 48. Global answer-position distribution is A/B/C/D = 59/58/57/52.
- Parser assertions, chapter filters, answer-key distribution, learning-outcome map, cognitive-level map and CI validator have been updated. The validator rejects missing or unreviewed C2/C3 mappings.
- CI for the new content commit must pass before this checkpoint is marked verified. Physical Android Quiz QA remains pending.
