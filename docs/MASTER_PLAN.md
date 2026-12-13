# Human Genetics — Master Upgrade Plan

Status snapshot: 13 December 2026. This document describes the verified development baseline and the next controlled upgrade steps. Always refresh live GitHub state before acting.

## 1. Target product

A polished, high-density, low-bloat Human Genetics reference and exam-revision app built with Rust + Slint. It must run offline, remain fast on Android, preserve the existing study library and make dense scientific material easier to navigate.

The goal is not to decorate every screen. The goal is better hierarchy, legibility, navigation and visual learning with minimal extra runtime cost.

## 2. Verified development baseline

Repository: frshtagl/Human-Genetics-RIcky-Lewis  
Default branch: main  
Approved development branch: genetics-depth-foundation  
Stable Android application ID: com.frst.humangeneticsreader  
Technology: Rust 2024, Slint 1.19, SQLite FTS5, Android ARM64.

Verified development commit: 618fc04f6db03d41f8c6b341a65c413f101f99e5.

- Thirteen built-in chapter files, Chapters 1–13.
- 780 One-liners, exactly 60 per chapter.
- Twenty-five PlantUML mindmap sources covering all thirteen chapters.
- Two additional inheritance diagrams and three Chapter 9 reference figures.
- Chapter-wise hierarchical contents navigation and direct jumps.
- Native text/table rendering, adjustable reading font size, bookmarks and FTS5 search.
- Light/dark mode and teal, violet and amber accent palettes.
- Full-screen mindmap image viewer with zoom and scroll-based panning.
- Interactive Quiz with all 138 existing MCQs from Chapters 1 and 4–13, chapter filtering, selectable options, per-question feedback, explanations, session score and reset. Chapters 2–3 retain separate short-answer exercises.
- Optional private local textbook package; private PDFs and extracted pages remain outside the public repository.

GitHub Actions evidence on the same verified commit (all passed):

- Rust checks: run 49075251109 — passed.
- Android APK Builder: run 49075251166 — passed; artifact 16659544699, 12,797,757 bytes.
- Android AAB Builder: run 49075251215 — passed; artifact 16659712473, 21,729,564 bytes. The workflow verified the AAB signature and confirmed that the signer certificate matches the configured persistent upload key.
- Artifacts are retained for 30 days and were scheduled to expire on 12 January 2027.

The current source/build baseline is CI-verified. Physical-device installation, touch, layout and visual QA remain outstanding. Always check live workflow runs before claiming a later commit is verified.

## 3. Repository integrity warning

The branches remain divergent. The live GitHub comparison at this audit reports that main is 9 commits ahead of the common ancestor and genetics-depth-foundation is 104 commits ahead. PR #1 is open and GitHub reports mergeable=false.

Do not merge, reset, force-push, close or retarget PR #1 without owner authorization. Do not copy files between branches merely to clear conflicts. Reconcile the nine main-only commits deliberately after reviewing their actual diffs and obtaining the owner's integration approval.

## 4. Static UI audit

The development Slint interface is approximately 2,141 lines. The following are source-level findings; real device appearance and touch behaviour still require physical-device QA.

1. Several supporting labels were only 8–10 px, which is unnecessarily small on phones.
2. The masthead used a fixed-width title plus fixed controls and a Back button, creating a potential overflow risk at the 360 px minimum viewport.
3. Twenty-five map viewers, two inheritance diagrams and three figures were placed inline before the chapter body. This can force users to scroll through a long visual stack before reaching the text.
4. The map viewer already supports an Open Image flow, full-screen display, zoom and scroll-based panning. Preserve it.
5. The bottom navigation has six destinations, while the older design guide described five.
6. The chapter files contain 138 distinct MCQs across Chapters 1 and 4–13. The Rust parser extracts all 138 with structured options and explanations, and the Quiz UI now supports selectable answers, per-question feedback, chapter filtering, session scoring and reset. Chapters 2 and 3 retain short-answer self-tests.
7. README, manifest, master plan, AI handoff and curriculum now describe the live thirteen-chapter, 780-One-liner and 138-question interactive Quiz state; keep them synchronized with future changes.
8. Structural review flags to investigate (not automatic proof of missing content): Chapters 2 and 3 do not use the same ACTIVE RECALL / MCQ SELF-TEST markers as most other chapters, and Chapter 5 does not use the same SELECTED REFERENCES marker. Review the actual chapter text before changing it.

## 5. Execution plan

### Phase A — Preserve and document the project

- [x] Identify the real repository, approved development branch and open PR.
- [x] Compare main and development branch heads.
- [x] Verify all thirteen chapter files and the 780 One-liners.
- [x] Count mindmap sources and inspect the viewer wiring.
- [x] Verify Rust checks, APK and signed AAB workflows on commit 618fc04f6db03d41f8c6b341a65c413f101f99e5.
- [x] Synchronise README, manifest, master plan, AI handoff and curriculum with the current 138-question interactive Quiz and CI evidence.
- [x] Add this master plan and a durable AI handoff document.
- [x] Correct stale architecture, roadmap and UI design documentation.

### Phase B — Visual refinement without content loss

- [x] Make the masthead title flexible and reduce fixed-width controls for narrow phones.
- [x] Raise the smallest interface font sizes while retaining the adjustable chapter-reading size.
- [x] Collapse the Visual Learning resources by default; keep every map and figure available on demand.
- [x] Reduce inline map-preview height while retaining the full-screen zoom/pan viewer.
- [ ] Verify header, bottom navigation, status/navigation-bar spacing and touch targets on a physical Android device.
- [ ] Inspect light/dark mode and teal/violet/amber palettes on-device.
- [ ] Verify long titles, tables, TOC rows and all visual assets at 360 px and standard phone widths.

### Phase C — Improve the study workflow

- [x] Implement and test a format-aware Rust parser for all 138 existing MCQs, including four options, correct-option indices and explanations.
- [x] Wire all 138 questions into the Quiz UI with chapter filtering, selectable answers, immediate feedback, original explanations, session score and reset.
- [x] Preserve the distinct short-answer self-tests in Chapters 2 and 3; do not invent options or answers.
- [ ] Complete physical-device QA for quiz interaction, filter/reset behaviour and performance when All MCQs is selected.
- [ ] Keep timed/randomized examination mode as an optional future feature; current mode is intentionally untimed.
- [ ] Retain all 780 existing One-liners and improve only through evidence-based additions or corrections.
- [ ] Test chapter filters, search, bookmarks and navigation state for regressions.

### Phase D — Scientific and editorial quality

- [ ] Review all thirteen chapters against their learning outcomes and cited sources, starting with Chapter 11's epigenetic mechanisms.
- [ ] Review Chapters 2, 3 and 5 structural conventions before making edits.
- [ ] Check Chapters 10–13 for adequate mechanism depth without padding word count.
- [ ] Verify clinical caveats, calculations, MCQ explanations, terminology, references and cross-chapter links.
- [ ] Introduce stable concept IDs and section-level cross-chapter links only after the content audit establishes the authoritative concept map.
- [ ] Add applied genetics exercises only where they test a distinct skill not already covered by chapter examples or MCQs.
- [ ] Preserve original meaning, existing anchors and source distinctions.

### Phase E — Integration and release

- [ ] Reconcile main's nine commits with the richer development branch without overwriting either side.
- [ ] Resolve the main-branch Slint syntax failure on the correct integration path.
- [ ] Keep PR #1 open until the owner authorizes integration and conflicts are resolved.
- [ ] Run Rust checks, unit tests, manifest schema validation, study-asset validation and release-contract validation on the final candidate.
- [ ] Verify APK/AAB workflows and signing when the release candidate is ready.
- [ ] Complete physical-device install, navigation, reading, tables, maps and upgrade QA.

## 6. Non-negotiable preservation rules

- Never delete or silently rewrite any of the thirteen chapter files.
- Preserve chapter IDs, section anchors, block-index relationships, search targets and Rust/Slint callbacks.
- Preserve all 780 One-liners unless a specific correction is justified and tested.
- Preserve all 25 mindmap sources, their local SVG generation, the two inheritance diagrams and the three Chapter 9 figures.
- Keep Rust + Slint, SQLite FTS5 and the offline-first model.
- Do not add Cargo dependencies without explicit user approval.
- Do not change the Android application ID, package signing identity or build toolchain casually.
- Do not commit private PDFs, extracted source pages, page images, private book packages or secrets.
- Do not wait for APK/AAB completion as a blocker unless the owner asks; never claim a build passed before GitHub reports success.

## 7. Definition of done

The app is ready when all thirteen chapters and their navigation remain intact; the 780 One-liners and visual assets are preserved; the interface is readable and unclipped on real Android devices; visual resources do not obstruct the reading flow; quiz interactions are useful and accurate; offline operation remains intact; scientific content has been reviewed; and required CI and device checks pass.
