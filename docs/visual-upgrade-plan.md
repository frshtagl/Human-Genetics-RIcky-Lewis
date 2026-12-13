# Human Genetics visual and product upgrade plan

## Objective

Improve the visual hierarchy, navigation, reading comfort and exam-revision flow without removing study content, changing the offline-first architecture, or adding a web runtime. Each stage is designed to be independently buildable and reversible.

## Current baseline audit

- Native Rust + Slint UI with SQLite FTS5 search.
- Built-in study notes, chapter-wise one-liners, mindmaps, MCQs, bookmarks and optional local textbook pages.
- Content is embedded at compile time and should remain text-first for speed and offline use.
- The main UI file had literal newline escape sequences in source-level locations. These were normalized in Stage 1.
- The navigation row used widths that exceeded 100 percent. Stage 1 gives every destination equal width.
- The app already has the correct separation between content, storage, Rust state and Slint presentation. Preserve that separation.

## Staged execution

### Stage 1 — Visual foundation and syntax safety

Status: implemented in this checkpoint.

- Normalize malformed source-level newline sequences in `src/lib.rs`, `src/content.rs` and `ui/app-window.slint`.
- Give the window a wider reading canvas while preserving the mobile minimum size.
- Establish a dark teal application header, lighter study surface, softer cards and larger touch targets.
- Fix the navigation row so its seven destinations fit within the available width.
- Do not alter content parsing, search, bookmarks, page loading or callbacks.

### Stage 2 — Navigation and reading ergonomics

- Add a compact active-view visual state to the navigation controls.
- Keep the seven destinations, but group them visually into study, revision and library actions.
- Improve chapter cards with a clear number badge, title, description and primary action.
- Add a persistent reader toolbar with page context and predictable previous/save/next actions.
- Keep all actions mapped to the existing callbacks.

### Stage 3 — Content browsing and chapter subsections

- Extend the content model with section metadata derived from the existing chapter text format.
- Render a chapter contents panel before the long body text.
- Make section selection scroll or focus within the same study view without duplicating content.
- Preserve the original chapter text and search index. Add metadata only.

### Stage 4 — High-yield revision surfaces

- Keep one-liners chapter-by-chapter with robust filtering and counts.
- Expand mindmaps into readable visual cards with optional pan/zoom only if the chosen Slint version supports it without a heavy dependency.
- Convert MCQs from one static block into structured question cards with answer reveal state, while keeping all data local.

### Stage 5 — Accessibility, performance and QA

- Verify readable contrast, minimum touch sizes and narrow-window behavior.
- Keep long text inside `ScrollView` and avoid image-heavy backgrounds.
- Run `cargo fmt --check`, `cargo check --all-targets`, `cargo test` and Python importer checks.
- Verify Android APK and AAB workflows separately.

## Handoff protocol

After each stage, commit one focused change and record the commit SHA in the next chat. A plain GPT can continue by reading this file, running `git status`, inspecting the latest commit, and starting at the first stage marked `Status: pending`.

Suggested continuation prompt:

> Continue the Human Genetics app upgrade from `docs/visual-upgrade-plan.md`. Inspect the latest commit, preserve all existing content and callbacks, complete only the next pending stage, run every available validation command, and report the exact files changed and any build limitation.

## Guardrails

- Do not replace the Rust/Slint architecture with HTML or a browser runtime.
- Do not delete supplied chapter notes, one-liners, mindmaps or search behavior.
- Do not invent missing textbook content. Mark unavailable source material clearly.
- Do not add network calls, analytics or cloud sync.
- Keep visual changes in Slint and keep content changes in `content/` or `src/content.rs`.


## Cross-branch coordination — 13 December 2026

The global expandable chapter drawer is being implemented on `codex/global-study-drawer` (draft PR #3), stacked on `genetics-depth-foundation` (PR #1). That branch is the correct implementation base because it already contains the complete thirteen-chapter study content, numbered heading index, and in-reader block-jump mechanism.

- Do not independently recreate chapter/subsection navigation in this visual-foundation branch.
- PR #2 remains the visual-foundation stream based on the current main branch; keep its existing commits intact.
- After PR #1 and PR #3 are reconciled with main, review and port only the visual improvements from this branch that are still needed. Avoid merging the divergent branches blindly.
- Stage 2 and Stage 3 are considered implemented in the stacked PR #3, but not yet integrated into the main product until the stacked PR sequence is merged and the Android build is verified.
