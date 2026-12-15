# Human Genetics — AI Handoff / Resume Instructions

This file exists so another GPT can continue the project without asking the owner to repeat the history. Treat it as a snapshot, not live authority: check GitHub before every new work session.

## 1. Read these files first

1. EMPIRE_MANIFEST.json
2. EMPIRE_MANIFEST.schema.json
3. docs/MASTER_PLAN.md
4. docs/architecture.md
5. docs/ui-design.md
6. docs/content-authoring-standard.md
7. docs/roadmap.md

Then verify the live repository state through GitHub.

## 2. Repository and branch

- Repository: frshtagl/Human-Genetics-RIcky-Lewis
- Default branch: main
- Approved development branch: genetics-depth-foundation
- PR #1, “Polish genetics chapters and native reading experience”, was merged into `main` on 15 December 2026; the newer drawer UI is now on the repository default branch.
- The Chapter 1 C2/C3 MCQ upgrade is being developed on `genetics-depth-foundation` and requires a new reviewed promotion PR after CI passes.
- Always verify the current branch head, main head and PR state before further work.

Do not commit directly to main. Do not force-push, reset shared history, merge/close/retarget PR #1 or replace the development branch without explicit owner authorization. Work on genetics-depth-foundation unless the owner changes direction.

## 3. Latest verified development baseline

Rust checks and all 30 tests passed on the latest source commit:

- Rust checks: run 49079405586 — passed on 3b54daf808de3c05bbb09d29f5ed1db2bef53223.
- Latest signed APK: run 49078413190 — passed on 0ce6a611487402b615dfb6b78d70bab8415f7bf2; artifact 16661566546; 12,819,027 bytes.
- Latest signed AAB: run 49078413182 — passed on 0ce6a611487402b615dfb6b78d70bab8415f7bf2; artifact 16660907415; 21,773,611 bytes.
- New APK/AAB runs for 3b54 are in progress; verify them before claiming the latest source is fully release-verified.

Physical-device visual, touch, installation and upgrade QA remain outstanding.

PR #1 remains open and not mergeable. The live branch comparison reports main 9 commits ahead and genetics-depth-foundation 104 commits ahead of their common ancestor. Do not merge, reset, force-push, close or retarget the PR without owner authorization.

## 4. Protected project facts

- Native application: Rust 2024 + Slint 1.19.
- Database: SQLite / FTS5.
- Android application ID: com.frst.humangeneticsreader.
- Android target: arm64-v8a; minimum API 26; target API 36 (compile SDK 36; build-tools 36.0.0).
- Built-in chapters: 1–13.
- One-liners: 780 total, exactly 60 unique statements per chapter; CI rejects duplicate statements and incorrect counts.
- PlantUML mindmaps: 25 source files covering all thirteen chapters.
- Additional visuals: two inheritance diagrams and three Chapter 9 reference figures.
- MCQ content inventory: 156 distinct questions in Chapters 1, 2 and 4–13. The Rust function all_quiz_questions() parses them into structured stems, four options, correct-option indices and explanations. The Quiz UI uses the full bank with chapter filtering, selectable answers, per-question feedback, explanations, session score and reset. Chapters 2 and 3 retain separate short-answer self-tests; Chapter 2 now also has an MCQ bank. The current mode is untimed.
- The optional private textbook package is local-only. Never upload its PDFs, extracted pages or page images to the public repository.

Preserve all chapter IDs, section anchors, content, one-liners, search targets, block indices, callbacks, maps and existing offline features. No new Cargo dependencies without explicit owner approval. Do not add Chapter 14 or unrelated systems.

## 5. Current visual-refinement work

The source audit found:
- a fixed masthead title width and fixed controls that could crowd the 360 px minimum phone width;
- many supporting labels at 8–10 px;
- 25 map viewers, two inheritance diagrams and three figures placed before the chapter body;
- the newer UI replaces persistent bottom navigation with an expandable global drawer containing seven destinations; the older design guide described the superseded bottom-navigation layout;
- a full-screen map viewer already supports zoom and scroll-based panning.

The visual-refinement commit makes the masthead title flexible, slightly raises the small UI type scale, makes the Visual Learning section collapsed by default, and reduces inline map-preview height. All maps and figures must remain present and openable. Physical-device verification is still required.

## 5.1 MCQ parser and interactive Quiz progress

- The Rust parser handles all 138 existing MCQs in Chapters 1 and 4–13, including the supported source formats, four options, correct-option indices and explanations.
- The Quiz UI presents all 138 questions with chapter filtering, selectable answers, per-question feedback, original explanations, session scoring and reset.
- Chapters 2 and 3 retain their distinct short-answer exercises; no MCQs or answer keys were invented for them.
- Interactive Quiz remains based on the 138-question parser/UI integration; subsequent content audits preserve the bank and answer structure.
- Rust checks: run 49075251109 — passed.
- APK: run 49075251166 — passed; artifact 16659544699; 12,797,757 bytes. [APK Actions run](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49075251166).
- Signed AAB: run 49075251215 — passed; artifact 16659712473; 21,729,564 bytes. [AAB Actions run](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49075251215).
- AAB signature and contents checks passed, and the signer certificate matched the persistent upload key.
- Physical Android QA is still required: test chapter filters, correct and incorrect selections, feedback, explanations, score/reset, All MCQs scrolling, navigation and small-screen layout.
- The Quiz remains untimed. Do not add a timer or randomized mode until the user asks for it.

## 5.2 Content-quality audit branch (14 December 2026)

- Review branch: `codex/content-quality-upgrade`, created from the approved `genetics-depth-foundation` baseline to isolate course-content changes from reader UI work.
- The approved MCQ baseline contained 138 questions across Chapters 1 and 4–13 before the new chapter-by-chapter upgrade. The separate reader-UI branch once reported 160 parsed questions; do not copy that count into release metadata unless the current parser verifies it.
- This upgrade restores explicit Chapter 2 and Chapter 3 learning outcomes; adds a Chapter 1 Hardy–Weinberg calculation, Chapter 3 adult-onset disease coverage, Chapter 7 Manhattan-plot interpretation and Chapter 8 common-versus-rare psychiatric genetics; updates the corresponding three existing mindmaps and high-yield one-liners; corrects an ambiguous maternal mtDNA question; and reorders existing MCQ options to remove predictable answer-letter cycles.
- Phase 1 follow-up: corrected Chapter 2's four-class biomolecule heading and explicitly distinguished lipid classification from polymer structure; clarified the PCSK9 gain-of-function versus loss-of-function mechanisms and the inherited, early-life nature of familial hypercholesterolaemia in Chapter 3; added short-answer practice, high-yield points, references and aligned One-liners; reorganised the research source index into Chapters 1–13; corrected stale nine-chapter documentation; and separated automated MCQ structural checks from the still-pending full item-level content audit.
- MCQ first-pass review: all 138 questions in Chapters 1 and 4–13 were checked for scientific correctness, best answer and explanation. No incorrect keys were identified. Three repeated assessment targets and twelve distractor sets were revised in commit `4b365c4192fb19b8e80967b06ded11f3653b6478`; all answer letters were preserved. See `docs/mcq-audit/MCQ_QUALITY_AUDIT.md`. Question-to-learning-outcome mapping, difficulty labels and second-pass distractor calibration remain in progress.
- A further content pass refocused C05-Q10, C07-Q04 and C09-Q03 to cover epistasis, Manhattan-plot interpretation and nucleosome/chromatin packaging. C01-Q19 was also changed from a repeated heritability definition to an applied Hardy–Weinberg carrier-frequency calculation. All four changes preserve the answer letters and 138-question count; the MCQ audit log lists all 19 revised items.
- All 138 stems, option texts, correct-answer texts and explanations are preserved; the global correct-position distribution remains 35/35/34/34. Phase 1 content commit `db9056f8a55e3f28b0f9baf4847d79f01ca82402` was validated on an identical-commit validation branch. Rust all-target checks and tests passed in run 49279614814; all 25 mindmaps, all 780 One-liners (60 per chapter), AAB release-contract, manifest schema, PDF importer and local book configuration checks passed. Android arm64 APK build and artifact upload passed in run 49279614741; artifact ID 16746994001 (12,845,476 bytes; expiry 13 January 2027). No new signed AAB was produced on this review branch. The 138-question bank's full item-by-item scientific/distractor audit and physical-device QA remain pending.
- Review PR: [#5 — Improve Human Genetics course content and MCQ integrity](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/pull/5), open and ready for review against `genetics-depth-foundation`.
- Do not merge PR #5 into `genetics-depth-foundation` or change PR #1 without the owner's approval.

## 5.3 New default UI and course-content integration (15 December 2026)

- Integration candidate branch: `codex/default-ui-course-integration`, based on the newer reader UI commit `f362f1bf32223bcbe00c3c52a9419a428d968866`.
- Course-content source: `codex/content-quality-upgrade` at `941a97444b98ca3d4090940fd7e72f0d27c0c9cf`.
- The integration keeps the newer UI's expandable global study drawer, chapter/section navigation, dark/light mode, teal/violet/amber palettes, one-question-at-a-time Quiz, previous/next controls, and current filtering logic as the default application experience.
- The 13-chapter content, 780 One-liners (60 per chapter), 138 MCQs, MCQ learning-outcome map, quality audit, 25 mindmap sources, refreshed diagrams, and research-source index are taken from the content-quality branch.
- The old content branch's `ui/app-window.slint` and `src/lib.rs` are intentionally not copied: their filtering callbacks belong to the older layout. The newer UI already implements One-liner chapter visibility and Quiz chapter filtering with single-question navigation. Its `src/lib.rs` remains paired with that UI.
- The content parser and MCQ integrity tests are aligned to the 138-question bank (including eight Chapter 13 MCQs); the newer UI's older 160-question expectation is not retained.
- Android API 36, build-tools 36.0.0, and the newer branch's APK/AAB workflow triggers are retained. Integration-branch CI must pass before promotion to the approved development branch.
- Physical Android visual/touch QA remains pending. The integration branch is a release candidate, not yet the repository's `main` default branch.

## 5.4 Development-branch promotion and default-branch plan (15 December 2026)

- PR #7 was merged into `genetics-depth-foundation` at `b72d06d3fe6d98d557a260504b884360dc5635e7`.
- The approved development branch now contains the newer drawer-based UI as the default application interface, together with the updated 13-chapter course, 780 One-liners, 138 MCQs, quality-audit files and 25 mindmap sources.
- The repository default branch remains `main` until PR #1 is merged. No direct push to `main` is permitted.
- Live comparison found nine main-only commits since common ancestor `945dce839e93ca457b5e896bc3c7fb0c4bd66c7c`, affecting eight overlapping paths. Every file path present in `main` is also present in the integrated development tree; the newer development versions of the overlapping UI/content files supersede the older main versions.
- A two-parent merge commit is being added to `genetics-depth-foundation` with current `main` as its second parent and the integrated development tree as the conflict resolution. This preserves main's history and all its file paths without restoring the old UI or short chapter notes.
- After that merge, verify PR #1 is clean and wait for Rust, APK and signed AAB checks. Merge PR #1 to `main` only when those checks pass. Physical-device visual/touch QA remains a release gate.

## 6. Immediate next steps

1. Verify the main-history merge and PR #1 on `genetics-depth-foundation`. Keep the newer drawer-based UI as the default application interface and merge PR #1 to `main` only after Rust, API 36 APK and signed AAB checks pass.
2. The focused scientific audit of Chapters 10–13 is complete. Chapters 1–9 have now received a focused structure, learning-outcome, reference and assessment audit; complete the remaining line-by-line clinical/source verification across all thirteen chapters. Do not add Chapter 14.
3. Keep exactly 60 unique One-liners per chapter. The two duplicate statements have been replaced, and CI now rejects duplicate statements and incorrect chapter counts.
4. The first-pass scientific/key review of all 138 MCQs is recorded in `docs/mcq-audit/MCQ_QUALITY_AUDIT.md`; no incorrect answer keys were identified. Three repeated assessment targets and twelve distractor sets were improved without changing the 138-question count or answer-position distribution. Question-to-learning-outcome mapping and provisional Basic/Intermediate/Advanced labels are now recorded for all 138 questions in `docs/mcq-audit/MCQ_LEARNING_OUTCOME_MAP.csv`; 29 targeted distractor sets have received a second-pass revision; full-bank distractor calibration and examination-blueprint weighting remain pending. Chapter 4 Q13 now tests LO08 using two transmissions and age-specific penetrance. The Q05/Q15 overlap has been resolved: Q05 tests father-to-son X-linked exclusion and Q15 tests maternal carrier-daughter risk. The Chapter 4 Quiz and map overlay were rendered at 360 px using Slint 1.19. Map Fit and zoom-out were compared pixel-for-pixel against a fitted reference. Next verify physical Android touch panning and rotation. Preserve the bank and answer-pattern regression test. Chapter 10 now assesses seven distinct outcomes in eight MCQs. Its map and one-liner bank include the poly-U inference. Chapter 12 now has eight distinct assessed outcomes, including tissue mosaicism and exon skipping. Filtering now supplies only matching chapter rows to the One-liners and Quiz layouts. Verify switching between chapters, All and the short-answer chapters on Android.
5. Design stable concept IDs and section-level cross-chapter links only after the full content audit establishes the authoritative concept map.
6. One-question-at-a-time Quiz navigation, chapter filtering and previous/next controls are implemented in the newer UI. Keep them as the default; physical-device interaction QA remains pending.
7. Add optional offline spaced repetition using local SQLite review history only after the Quiz attempt model is stable.
8. Physical-device QA remains pending. Verify all seven drawer destinations, chapter anchors, palettes, text sizes, Quiz interactions and mindmap touch pan/zoom. Static source inspection is not device QA.
9. The owner has authorised making the new UI and updated course the default. Reconcile main history without force-pushing, then merge PR #1 to `main` only after all required checks pass; never bypass CI or directly push to `main`.
10. Update this handoff, MASTER_PLAN and manifest when verified state changes. Keep every next step independently resumable.

## 7. Safe verification commands

Run from the repository root when a local checkout is available:

- cargo check --all-targets
- cargo test
- bash scripts/render-mindmaps.sh
- python3 scripts/validate-study-assets.py
- python3 scripts/validate-release-contract.py
- python3 -m json.tool EMPIRE_MANIFEST.json
- python3 -m json.tool book-config.example.json

The GitHub Rust-check workflow also validates the manifest against EMPIRE_MANIFEST.schema.json. Android workflows build the ARM64 APK and signed AAB. Never commit generated private book-package output or signing material.

## 8. Copy/paste prompt for the next GPT

~~~~text
Continue my Human Genetics Android app project. Repository: frshtagl/Human-Genetics-RIcky-Lewis. Read EMPIRE_MANIFEST.json, EMPIRE_MANIFEST.schema.json, docs/MASTER_PLAN.md and docs/AI_HANDOFF.md first. Then check the live GitHub branch heads, PR #1 and Actions runs; do not assume the handoff snapshot is still current.

Work only on the approved development branch genetics-depth-foundation unless I explicitly change it. Do not commit directly to main, force-push, reset history, merge/close/retarget PR #1 or replace branches without asking me. Preserve all thirteen chapters, IDs, anchors, 780 One-liners, 25 mindmaps, diagrams, search, bookmarks, offline operation, Android application ID and signing identity. Do not add Cargo dependencies or commit private textbook files/secrets.

Continue the master plan step by step. Make small tested changes, update the handoff and project docs, and report the exact commit and CI evidence. Do not wait for APK/AAB builds unless I ask, but never claim success before the workflow reports it. If GitHub access is unavailable, do not guess repository contents; tell me exactly what access or files you need.
~~~~


## 5.3 Chapter-by-chapter MCQ upscaling (15 December 2026)

- Owner request: upgrade the MCQ collection across all thirteen chapters, step by step, using high-yield C2 (understanding) and C3 (application) stems, tricky but fair distractors, and explanations that justify the correct option and reject tempting alternatives.
- Work branch: `genetics-depth-foundation`; do not alter `main` directly. Current pre-upgrade head: `1862f1039c1d5edb93a48bbb6ad8f159942ca51b`.
- Chapter 1 is the first completed upgrade. Its 25 stable MCQ IDs remain intact; all 25 items were rewritten for contextual reasoning/application (9 C2, 16 C3), with 9 Intermediate and 16 Advanced items. All 16 Chapter 1 learning outcomes are mapped. Correct-answer positions are balanced A/B/C/D = 7/6/6/6.
- Each Chapter 1 explanation now states the reasoning and addresses tempting distractors. Topics include sequence orientation, GC content, exon/UTR distinctions, genomics, exome limitations, alternative splicing, mitochondrial heteroplasmy, chromosome/chromatid counting, reference bias, pangenomes, differentiation, pharmacogenetics, transcription, frameshifts, somatic variants, VUS, Hardy–Weinberg, allele frequencies, heritability, metagenomics, forensic STRs, ancestry, consent and polygenic scores.
- The source format remains compatible with `all_quiz_questions()`: each item has four inline A–D choices and an inline `Answer:` explanation. No parser or UI schema change was required for Chapter 1.
- `docs/mcq-audit/MCQ_LEARNING_OUTCOME_MAP.csv` retains its validator-required four-column schema. The new `docs/mcq-audit/MCQ_COGNITIVE_LEVEL_MAP.csv` tags Chapter 1 as C2/C3 and marks other existing chapters Pending until their chapter-level audit is completed.
- Chapters 2 and 3 currently contain short-answer exercises and no MCQ bank. The owner now requests MCQs for all chapters. Preserve the short-answer work and add separate MCQ sections when those chapters are reached; update parser tests that currently expect no MCQs in Chapters 2–3.
- Next sequence: Chapters 10–13 in order. For each chapter, first inspect learning outcomes and existing assessment, then rewrite/rebalance items, update mapping and audit log, validate parsed count/answers, and run Rust/CI checks before proceeding to the next chapter.
- Do not inflate question counts just to increase volume. Retain useful existing questions and stable IDs; add items only where learning-outcome coverage or a meaningful application task is missing.


## 5.4 CI correction after Chapter 1 MCQ upgrade

- The first Chapter 1 content commit was `da83eb30f9f8daed40785f61034a4f8e48a47ea9`.
- The first validation run failed before Rust compilation because `scripts/validate-study-assets.py` requires the exact four-column header `question_id,chapter_learning_outcome,difficulty,assessed_topic` in `MCQ_LEARNING_OUTCOME_MAP.csv`.
- Do not change that validated schema. Restore its four-column structure and store C2/C3 metadata in the separate `MCQ_COGNITIVE_LEVEL_MAP.csv` file. Rerun all checks after this correction.
- This was an audit-metadata schema failure, not an Android packaging or Rust source error. No release build from the failed run should be treated as valid.


## 5.5 Chapter 1 validator outcome-count correction

The second CI run confirmed the MCQ map schema was restored, then found a stale hard-coded validator limit: `LEARNING_OUTCOME_COUNTS[1]` was 12 while `content/chapter-01.txt` contains 16 learning outcomes. The Chapter 1 mappings to LO13 are valid; the validator is corrected to 16. Do not weaken the assessment map or remove valid outcome coverage to work around the stale count.


## 5.7 Chapter 2 MCQ upgrade (15 December 2026)

- Added 18 MCQs as a separate `MCQ SELF-TEST` section in `content/chapter-02.txt`. The original 13-question short-answer self-test and answer explanations remain unchanged.
- Chapter 2 bank: 8 C2, 10 C3; 8 Intermediate and 10 Advanced. All eleven chapter learning outcomes are mapped.
- Correct-answer positions A/B/C/D = 5/5/4/4; no three identical consecutive answers and no repeated four-question answer-position pattern.
- The current bank contains 176 MCQs: Chapters 1 (25), 2 (18), 3 (20) and 4–13 (113). Chapters 2 and 3 retain their short-answer exercises.
- Updated parser tests, Quiz chapter-filter test, asset validator and mapping files. The asset validator now expects 156 IDs and eleven Chapter 2 learning outcomes.
- Chapter 1 verification on commit `f322932939d9571d848cefeace648d12fcea51c7`: Rust checks passed; Android arm64 APK build passed; signed ARM64 AAB build and signature/content verification passed.
- Next: Chapter 10, then continue sequentially through Chapter 13.


## 5.8 Chapter 3 MCQ upgrade (15 December 2026)

- Added 20 MCQs as a separate `MCQ SELF-TEST` section in `content/chapter-03.txt`. The original 13-question short-answer self-test and explanations remain unchanged.
- Chapter 3 bank: 8 C2, 12 C3; 8 Intermediate and 12 Advanced. All eleven learning outcomes are mapped.
- Correct-answer positions A/B/C/D = 5/5/5/5; no three identical consecutive answers and no repeated four-question answer-position pattern.
- The current bank contains 176 MCQs: Chapters 1 (25), 2 (18), 3 (20) and 4–13 (113). Chapters 2 and 3 retain their separate short-answer exercises.
- Updated parser tests, Quiz chapter-filter tests, asset validator and mapping files. The validator now expects 176 IDs and eleven Chapter 3 learning outcomes.
- Next: Chapter 4, then continue through Chapter 13.


## 5.9 Chapter 4 MCQ upgrade (15 December 2026)

- Rewrote all 20 existing items in `content/chapter-04.txt`; stable question IDs C04-Q01–C04-Q20 were retained and no questions were added or removed.
- Chapter 4 bank: 8 C2, 12 C3; 8 Intermediate and 12 Advanced. All nine chapter learning outcomes remain mapped.
- Correct-answer positions A/B/C/D = 5/5/5/5; no three identical consecutive answers and no repeated four-question answer-position pattern.
- Distractors now target common reasoning errors in segregation, penetrance, carrier-risk calculations, X-linked inheritance, dominant-negative effects, germline mosaicism, compound heterozygosity, mitochondrial heteroplasmy, exome limits, phenocopy, imprinting and variable expressivity.
- Current bank remains 176 questions. Chapters 1–4 have completed the second-pass C2/C3 upgrade; Chapter 5 is next.


## 5.10 Chapter 5 MCQ upgrade (15 December 2026)

- Rewrote all 20 existing items in `content/chapter-05.txt`; stable question IDs C05-Q01–C05-Q20 were retained and no questions were added or removed.
- Chapter 5 bank: 8 C2, 12 C3; 8 Intermediate and 12 Advanced. All eleven chapter learning outcomes remain mapped.
- Correct-answer positions A/B/C/D = 5/5/5/5; no three identical consecutive answers and no repeated four-question answer-position pattern.
- Distractors now target common errors in survivor ratios, allele diversity, penetrance, epistasis, mitochondrial inheritance, recombination, LOD interpretation and linkage disequilibrium.
- Current bank remains 176 questions. Chapters 1–5 have completed the second-pass C2/C3 upgrade; Chapter 6 is next.


## 5.11 Chapter 6 MCQ upgrade (15 December 2026)

- Rewrote the original nine items and added six new MCQs in `content/chapter-06.txt`, for 15 total.
- Chapter 6 bank: 6 C2, 9 C3; 6 Intermediate and 9 Advanced. All seven chapter learning outcomes are mapped.
- Correct-answer positions A/B/C/D = 4/4/4/3; no three identical consecutive answers and no repeated four-question answer-position pattern.
- The upgraded bank distinguishes chromosomal complement, gonadal development and identity; SRY–SOX9; AMH, testosterone and DHT; androgen insensitivity and 5-alpha-reductase deficiency; sex-linked inheritance; sex-limited traits; X inactivation, mosaicism and Barr bodies; XIST; imprinting; Prader-Willi and Angelman syndromes.
- Current bank contains 182 questions. Chapters 1–6 have completed the second-pass C2/C3 upgrade; Chapter 7 is next.


## 5.12 Chapter 7 MCQ upgrade (15 December 2026)

- Rewrote all 10 existing items and added five new MCQs in `content/chapter-07.txt`, for 15 total.
- Chapter 7 bank: 6 C2, 9 C3; 6 Intermediate and 9 Advanced. All nine learning objectives are mapped.
- Correct-answer positions A/B/C/D = 4/4/4/3; no three identical consecutive answers and no repeated four-question answer-position pattern.
- New application items cover liability thresholds, gene–environment interaction, twin-based heritability calculation, adoption-study inference and cohort design.
- Current bank contains 187 questions. Chapters 1–7 have completed the second-pass C2/C3 upgrade; Chapter 8 is next.


## 5.13 Chapter 8 MCQ upgrade (15 December 2026)

- Rewrote all 10 existing items and added five new MCQs in `content/chapter-08.txt`, for 15 total.
- Chapter 8 bank: 6 C2, 9 C3; 6 Intermediate and 9 Advanced. All eight learning objectives are mapped.
- Correct-answer positions A/B/C/D = 4/4/4/3; no three identical consecutive answers and no repeated four-question answer-position pattern.
- New application items cover FKBP5 gene–environment interaction, orexin loss and narcolepsy type 1, tolerance versus dependence versus addiction, common polygenic versus rare high-impact autism risk, and PRS interpretation.
- Current bank contains 192 questions. Chapters 1–8 have completed the second-pass C2/C3 upgrade; Chapter 9 is next.

## 5.14 Chapter 9 assessment and visuals

The bank contained 195 questions after the Chapter 9 assessment upgrade. Chapter 10 has now been upgraded to 15 C2/C3 questions; continue with Chapter 11.

## 5.15 Chapter 10 MCQ upgrade and chapter-selection corrections (15 December 2026)

- Development branch: `genetics-depth-foundation`; build on the latest Chapter 9 checkpoint `2ebcd993d3405a5e330b8603550652db033c21b8`. Do not commit directly to `main`.
- Chapter 10 now contains 15 MCQs. All eight original assessment targets were retained and rewritten for contextual reasoning; seven new questions extend coverage across all ten learning outcomes. Stable IDs C10-Q01–C10-Q08 remain, with C10-Q09–C10-Q15 added.
- Chapter 10 metadata: 6 C2 and 9 C3 questions; 8 Intermediate and 7 Advanced; answer positions A/B/C/D = 4/4/4/3. Explanations justify the mechanism and address the tempting alternatives.
- The total MCQ bank is now 202 across all thirteen chapters. Chapters 1–10 (178 questions) have completed the C2/C3 upgrade; Chapters 11–13 are next. Chapters 2 and 3 retain their original short-answer self-tests.
- The Quiz screen no longer claims the bank contains 138 questions or labels Chapters 2–3 as short-answer-only. It identifies their MCQs and additional short-answer practice accurately.
- One-liner selection now updates the Rust model and summary from the shared chapter filter. Drawer links and the ComboBox remain synchronised.
- Inactive Quiz cards now collapse to zero height inside a zero-spacing layout, preserving each question's submitted answer when navigating. This avoids blank-space gaps caused by Slint's layout behavior for invisible elements.
- Required checks: `cargo fmt --check`, `cargo test`, manifest schema validation, study-asset validation, Rust checks and Android APK/AAB workflows. Physical-device QA for chapter switching, answer retention, feedback, score/reset and scrolling remains pending.

## 5.16 Final Chapters 11–13 MCQ upgrade (15 December 2026)

- Development branch: `genetics-depth-foundation`; base checkpoint: `e35aff374fe7bb0bc61cbedb857f30f0a29b52e1` (49 Rust tests, Android APK and signed AAB workflows passed).
- Chapter 11 now contains 15 MCQs (8 revised + 7 added), mapped to all 6 outcomes.
- Chapter 12 now contains 17 MCQs (8 revised + 9 added), mapped to all 15 outcomes. Q17 tests homologous recombination versus non-homologous end joining.
- Chapter 13 now contains 16 MCQs (8 revised + 8 added), mapped to all 13 outcomes.
- The complete Quiz bank is now 226 MCQs across all thirteen chapters. Chapters 1–10 contain 178; the final three contain 48.
- Global correct-answer positions are A/B/C/D = 59/58/57/52. New chapter sequences have balanced answer keys, no triple repeats and no repeated four-question patterns.
- Both MCQ maps classify every item by learning outcome, C2/C3 level and difficulty. CI validates the completeness and reviewed status of the cognitive map.
- Chapters 1–13 have completed the C2/C3 second-pass upgrade. Chapters 2 and 3 retain their original short-answer self-tests alongside MCQs.
- Parser tests expect 226 questions; the new-chapter parser test expects 63 questions across Chapters 10–13. Quiz-filter tests cover 15, 17 and 16 questions in Chapters 11–13.
- New CI runs are pending for the current content commit. Do not claim APK/AAB or Rust checks passed on the new commit until the live workflow results are inspected. Physical-device QA remains pending.
