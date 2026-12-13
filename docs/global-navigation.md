# Global study drawer — implementation handoff

## Objective
Replace persistent bottom navigation and the duplicated in-reader chapter contents card with one compact, expandable navigation drawer. Keep the native Rust + Slint app offline-first and text-first.

## Navigation behavior
- MENU opens a temporary overlay drawer on mobile; tapping the dimmed area or CLOSE dismisses it.
- Home, One-Liners, Mindmaps, Quiz, Search, Saved and Original Reader remain available from the drawer.
- All thirteen chapters are listed. Each chapter row expands its numbered main headings; headings with subsections expand a third level.
- Tapping a chapter opens its study reader. Tapping a heading or subsection opens the correct chapter and scrolls to the original content block.
- The currently selected chapter is expanded when the drawer opens.
- Dark mode and accent palette controls live in the drawer's Appearance section.
- The masthead retains Back and MENU. Back closes an open drawer before navigating back.

## Data and safety boundaries
- Drawer rows are metadata only: chapter index, block index, parent index, hierarchy level, label and child count.
- Labels are derived from existing chapter headings via the existing content formatter and section index.
- No chapter text, tables, figures, search documents, bookmarks or answer keys are duplicated or rewritten for navigation.
- Existing chapter IDs, search index, bookmark storage, reading position, Android application ID, Rust dependencies and offline package boundary must remain unchanged.
- Selecting a heading uses the original block index and the existing StudySectionHeading ensure-visible mechanism.

## Files touched by this stage
- ui/app-window.slint: drawer row component, global drawer model/state, compact MENU masthead, drawer overlay, removal of bottom navigation and duplicate chapter contents card.
- src/lib.rs: build a combined all-chapter section index, populate it, route heading selection to the existing reader, and test target integrity.
- docs/ui-design.md: document drawer-first navigation.
- .github/workflows/rust-checks.yml: include codex/** in push validation.
- docs/global-navigation.md: this handoff.

## Validation
Run cargo fmt --check, cargo check --all-targets and cargo test. Verify Android APK and AAB workflows separately when requested. Do not weaken tests to make a build pass. The preceding test-only commit corrected two assertion errors without changing source study material.

## Branch strategy
Work is isolated on codex/global-study-drawer, created from genetics-depth-foundation. Do not reset, force-push, merge or overwrite PR #1 or PR #2. PR #1 and PR #2 remain separate active streams until an explicit reconciliation review.
