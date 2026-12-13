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


## Refinement pass — 13 December 2026

- Chapter rows identify the open study chapter; heading/subheading rows identify the last section selected from the drawer.
- The last selected subsection's parent is automatically expanded when the drawer is reopened. This is a last-navigation indicator, not a claim to track the reader's live scroll position.
- Drawer width uses a continuous narrow-screen proportion (86%, capped at 360 logical pixels) to avoid the previous width jump at 420 px.
- Increase section/subsection text to 12 px and row heights to 44–48 px; increase drawer destinations and appearance actions to at least 44 px.
- Add one concise instruction explaining row tap versus plus-button expansion.
- Remove the unused NavItem component and obsolete state/setters left behind by the removed chapter-local TOC card.
- Add a unit test for expansion restoration when selecting a main heading, nested subsection, standalone heading or unknown target.
- Keep the drawer metadata-only; do not add a second copy of chapter text or a second independent heading parser.


## Android screenshot correction — 13 December 2026

The first device screenshots exposed five runtime issues despite successful compilation and packaging:
1. Nested per-row VerticalBoxes in the drawer generated empty layout entries for unrelated chapter sections, creating large blank gaps.
2. Fixed 44–48 px navigation rows clipped wrapped heading labels.
3. The text-first ScrollViews inferred their content width from child minimum sizes, allowing wide conditional visual content to push the reading page beyond the phone viewport.
4. Appearance controls were placed after all 13 chapters, making dark mode effectively undiscoverable.
5. The three palette choices only changed accent colours and the selected palette was not persisted.

Correction pass:
- Replace the nested section tree with one source-ordered repeated list; non-matching rows have zero height and the list uses zero spacing.
- Give drawer rows 62–64 px height and 13–14 px labels with a controlled line height.
- Set main text-first ScrollViews' content width to their viewport width and their content VerticalBoxes to 100% width; disable horizontal scrolling on those screens.
- Keep the appearance card fixed above the independently scrolling chapter list.
- Add complete Ocean, Violet and Amber light/dark palettes, explicit selected swatches, and persist the palette through the existing preferences table.
- Keep the original chapter content and study data unchanged.

Validation must include Rust tests, signed APK/AAB builds, and a fresh Android screenshot. Do not claim visual verification from a successful compile alone.
