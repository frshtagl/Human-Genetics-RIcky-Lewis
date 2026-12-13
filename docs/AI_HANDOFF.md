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
- Live verified development head: 618fc04f6db03d41f8c6b341a65c413f101f99e5.
- PR #1 is open and GitHub reports mergeable=false.
- Live comparison: main is 9 commits ahead and genetics-depth-foundation is 104 commits ahead of their common ancestor.

Do not commit directly to main. Do not force-push, reset shared history, merge/close/retarget PR #1 or replace the development branch without explicit owner authorization. Work on genetics-depth-foundation unless the owner changes direction.

## 3. Latest verified development baseline

Verified development commit: 618fc04f6db03d41f8c6b341a65c413f101f99e5.

All three GitHub Actions workflows passed on this same commit:

- Rust checks: run 49075251109 — passed.
- Android APK Builder: run 49075251166 — passed; artifact 16659544699; 12,797,757 bytes; scheduled expiry 2027-01-12T06:13:50Z.
- Android AAB Builder: run 49075251215 — passed; artifact 16659712473; 21,729,564 bytes; scheduled expiry 2027-01-12T06:14:44Z.
- The AAB workflow verified the generated bundle and confirmed its signer certificate matches the configured persistent Play upload key.

The current branch has a CI-verified source/build baseline. Physical-device visual, touch, installation and upgrade QA are still outstanding. Do not claim those checks have passed without evidence.

PR #1 remains open and not mergeable. The live branch comparison reports main 9 commits ahead and genetics-depth-foundation 104 commits ahead of their common ancestor. Do not merge, reset, force-push, close or retarget the PR without owner authorization.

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

- The Rust parser handles all 138 existing MCQs in Chapters 1 and 4–13, including the supported source formats, four options, correct-option indices and explanations.
- The Quiz UI presents all 138 questions with chapter filtering, selectable answers, per-question feedback, original explanations, session scoring and reset.
- Chapters 2 and 3 retain their distinct short-answer exercises; no MCQs or answer keys were invented for them.
- Current verified interactive Quiz baseline: commit 618fc04f6db03d41f8c6b341a65c413f101f99e5.
- Rust checks: run 49075251109 — passed.
- APK: run 49075251166 — passed; artifact 16659544699; 12,797,757 bytes. [APK Actions run](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49075251166).
- Signed AAB: run 49075251215 — passed; artifact 16659712473; 21,729,564 bytes. [AAB Actions run](https://github.com/frshtagl/Human-Genetics-RIcky-Lewis/actions/runs/49075251215).
- AAB signature and contents checks passed, and the signer certificate matched the persistent upload key.
- Physical Android QA is still required: test chapter filters, correct and incorrect selections, feedback, explanations, score/reset, All MCQs scrolling, navigation and small-screen layout.
- The Quiz remains untimed. Do not add a timer or randomized mode until the user asks for it.

## 6. Immediate next steps

1. Continue on genetics-depth-foundation. Recheck the live branch head and PR #1 before each write.
2. Begin the scientific/editorial audit with Chapter 11. Inspect the actual text, section anchors, existing references and supplied source material before proposing changes.
3. Check Chapter 11 coverage of DNA methylation, CpG regulation, histone-mark context, chromatin accessibility, imprinting, X-inactivation and non-coding RNA. Add only genuine gaps; do not pad word count.
4. Continue the audit through Chapters 10, 12 and 13, preserving every existing section anchor and useful explanation.
5. Do not add more One-liners or mindmaps merely to increase counts. Replace duplicated or weak material only with a verified improvement.
6. Keep the 138-question bank intact while reviewing each question for one defensible answer, plausible distractors, explanation quality and duplication.
7. Physical-device QA remains pending. When the owner can provide an Android test result or screenshot, verify the six navigation destinations, chapter anchors, palettes, text sizes, Quiz interactions and mindmap touch pan/zoom. Static source inspection is not device QA.
8. Do not merge, close, retarget or force-update PR #1. The branches are divergent (main 9 commits ahead; development 104 commits ahead); review the main-only commits and obtain owner approval before integration.
9. Update this handoff, MASTER_PLAN and manifest when verified state changes. Keep every next step independently resumable.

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
