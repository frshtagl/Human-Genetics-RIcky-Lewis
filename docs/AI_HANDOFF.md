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
- Open PR: #1, “Polish genetics chapters and native reading experience”
- PR base: main
- PR head: genetics-depth-foundation
- At the last audit, PR #1 was open and GitHub reported mergeable=false.
- At the last audit, main was 9 commits ahead and genetics-depth-foundation was 93 commits ahead of their common ancestor.

Do not commit directly to main. Do not force-push, reset shared history, merge/close/retarget PR #1 or replace the development branch without explicit owner authorization. Work on genetics-depth-foundation unless the owner changes direction.

## 3. Verified baseline before the visual-refinement commit

Baseline development commit: 07796d155f3de4f6e4c28ad90c480e914c73c0bc.

All three baseline workflows passed on that commit:

- Rust checks: run 49066041577.
- Android APK Builder: run 49066041559; artifact 16656066715; 12,728,946 bytes; scheduled expiry 2027-01-12.
- Android AAB Builder: run 49066041531; artifact 16655773819; 21,593,127 bytes; scheduled expiry 2027-01-12.

The AAB workflow verified the upload-key signer. These results apply to the baseline commit only. The visual-refinement commit that adds this handoff and master plan must be checked independently. Do not claim it passed until its own workflow runs report success.

Latest main-branch failure at the last audit:

- Rust-check run 49041304860 failed in Check all targets.
- Slint parse error: ui/app-window.slint line 23, where a literal escaped newline sequence follows an exported struct declaration.
- The development branch's UI file is the working version; do not replace it with main's malformed file.

## 4. Protected project facts

- Native application: Rust 2024 + Slint 1.19.
- Database: SQLite / FTS5.
- Android application ID: com.frst.humangeneticsreader.
- Android target: arm64-v8a; minimum API 26; target API 35.
- Built-in chapters: 1–13.
- One-liners: 780 total, exactly 60 per chapter.
- PlantUML mindmaps: 25 source files covering all thirteen chapters.
- Additional visuals: two inheritance diagrams and three Chapter 9 reference figures.
- MCQ content inventory: 138 distinct questions in Chapters 1 and 4–13. The Rust function all_quiz_questions() parses all 138 into structured stems, four options, correct-option indices and explanations. The Quiz UI now uses the full bank with chapter filtering, selectable answers, per-question feedback, explanations, session score and reset. Chapters 2 and 3 retain separate short-answer self-tests. The current mode is untimed.
- The optional private textbook package is local-only. Never upload its PDFs, extracted pages or page images to the public repository.

Preserve all chapter IDs, section anchors, content, one-liners, search targets, block indices, callbacks, maps and existing offline features. No new Cargo dependencies without explicit owner approval. Do not add Chapter 14 or unrelated systems.

## 5. Current visual-refinement work

The source audit found:
- a fixed masthead title width and fixed controls that could crowd the 360 px minimum phone width;
- many supporting labels at 8–10 px;
- 25 map viewers, two inheritance diagrams and three figures placed before the chapter body;
- six bottom-navigation destinations, while the older UI design document described five;
- a full-screen map viewer already supports zoom and scroll-based panning.

The visual-refinement commit makes the masthead title flexible, slightly raises the small UI type scale, makes the Visual Learning section collapsed by default, and reduces inline map-preview height. All maps and figures must remain present and openable. Physical-device verification is still required.

## 5.1 MCQ parser and interactive Quiz progress

- Parser commit: 7b69bd55b507cfd21676fa3140a323248c8af3ae.
- Parser Rust checks: run 49073487035 — passed, 27 tests passed, 0 failed.
- Parser APK: run 49073487034 — passed; artifact 16659381108 (12,753,902 bytes).
- Parser AAB: run 49073487037 — passed; artifact 16659193317 (21,593,127 bytes); signer certificate matched the configured upload keystore.
- Interactive Quiz UI commit: 9532188096790a3fcdcbee52d7eae3aff139c619.
- Interactive Quiz Rust checks: run 49074795906 — passed; all-target compilation, 27 tests, manifest schema, PDF importer syntax and local book configuration passed.
- APK run 49074795907 — passed; artifact 16658953629 (12,797,763 bytes; scheduled expiry 2027-01-12T06:08:11Z). The artifact is downloadable from the [APK Actions run](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49074795907).
- AAB run 49074795909 was still running at the last check. Check live status; do not treat it as failed or successful until GitHub reports a conclusion.
- The UI now uses all 138 questions, chapter filtering, four selectable options, per-question feedback, original explanations, session scoring and reset. Chapters 2–3 remain short-answer practice.
- Physical Android QA is still required, especially All MCQs performance and touch/scroll behaviour. No timed/randomized exam mode has been added.

## 6. Immediate next steps

1. Fetch the live development branch head and verify PR #1 before editing.
2. Check the new visual-refinement commit's Rust-check workflow and inspect logs if it fails.
3. Do not block progress waiting for APK/AAB completion unless the owner explicitly asks; the owner prefers continuing work while those builds run. Never report an unverified build as successful.
4. Ask for or inspect a real Android screenshot when doing visual QA. Static Slint source review is not proof of device appearance.
5. Test 360 px and standard phone widths, all six navigation destinations, Back, theme and accent controls, text sizes, TOC jumps, tables, bookmarks, search, Reader and map full-screen zoom/pan.
6. The interactive Quiz UI is implemented in commit 9532188096790a3fcdcbee52d7eae3aff139c619. Rust checks/tests passed in run 49074795906 and APK build/signing passed in run 49074795907. Install that APK and perform physical-device QA: filter Chapters 1 and 4–13, confirm Chapters 2–3 show the short-answer note, answer correct and incorrect options, verify explanations, score increments, filter reset and Reset behaviour. Check scroll performance with All MCQs selected. AAB run 49074795909 remains to be checked.
7. Audit Chapters 2, 3 and 5 for structural consistency and review Chapters 10–13 for depth. Read the actual content and references before editing.
8. Reconcile the nine main-branch commits with the richer development branch only after reviewing each changed file and obtaining owner authorization for the integration action.
9. Update this handoff, MASTER_PLAN, roadmap and manifest when verified state changes.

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
