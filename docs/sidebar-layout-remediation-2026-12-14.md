# Study Library sidebar layout remediation — 14 December 2026

## Scope

Repair the Android Study Library drawer so every chapter, section, and subsection title is fully readable at narrow phone widths. Keep the current Rust + Slint architecture and all existing study/navigation data intact.

## Verified repository state

- Repository: `frshtagl/Human-Genetics-RIcky-Lewis`
- Working branch: `codex/reader-ui-audit`
- PR #4 remains a draft targeting `codex/global-study-drawer`.
- PR #3 and PR #1 are separate open workstreams.
- At the inspected head, Rust checks, Android APK build, and Android AAB build all passed. Those checks do not include a physical-device screenshot assertion.
- Do not merge, rebase, reset, force-push, or rewrite PR #1, PR #3, or PR #4 as part of this correction.

## Confirmed defects

1. Chapter 1 and its wrapped section labels have their first/last lines visibly clipped.
2. The source imposes fixed heights twice: `SectionNavRow` uses 62–64px, and the repeated section wrapper also uses 62–64px. Fixing only one level would leave the other constraint in place.
3. The wrapped label is explicitly assigned `height: 100%`, although the surrounding nested layout does not provide a reliable content-measured height.
4. The Appearance palette buttons use fixed widths and exceed the card width in the supplied narrow-screen screenshots.

## Root-cause correction

### Step 1 — Content-aware navigation rows

- Give the label a stable element ID and let it wrap naturally.
- Remove the explicit `Text height: 100%`.
- Calculate a measured row height from the wrapped label's `preferred-height + 16px`, with a 52px minimum touch target; bind the row's height to that measurement.
- Set the row's outer HorizontalBox padding to zero so theme-default padding cannot steal measured text space. Keep the expand/collapse button at 44×44px, vertically centred, with an independent click target.
- Do not reduce the label font to hide the defect.

### Step 2 — Remove the second fixed-height constraint

- Keep the source-ordered section loop, but remove the extra wrapper Rectangle. Pass a `shown` property to each `SectionNavRow`; hidden rows must have zero height and be invisible, while visible rows use their measured content height.
- Preserve the original `chapter_index`, `block_index`, `parent_index`, hierarchy, selection callbacks, and original reader anchors.

### Step 3 — Make appearance controls responsive

- Remove the fixed 80px width from each palette option.
- Give Ocean, Violet, and Amber equal horizontal stretch within the Appearance card.
- Explicitly remove extra padding from the palette row so its width calculation is predictable.
- Preserve the existing theme colours, light/dark toggle, selected-state indicators, and preference persistence.

### Step 4 — Protect the app foundation

Do not modify chapter source text, section IDs, Rust content parsing, bookmark storage, progress, search indexing, answer keys, mindmaps, offline packaging, Android application ID, signing configuration, dependencies, or APK/AAB workflows.

## Validation gates

### Automated

- `cargo fmt --check`
- `cargo check --all-targets`
- `cargo test`
- Android APK workflow: build, ARM64 library check, signature verification, artifact upload.
- Android AAB workflow: build, upload-key/signature verification, artifact upload.
- Keep both existing release pipelines intact.

### Physical Android device

Test at approximately 320dp, 360dp, and 411dp widths:

- Open Study Library; confirm the header and Appearance card do not overlap the list.
- Expand CH 01; verify the complete chapter title and every visible heading.
- Expand a main heading with nested subsections; verify the full subsection labels.
- Test the longest chapter and longest headings, not only short labels.
- Scroll to the first and last chapters; verify no row is clipped at the viewport boundaries.
- Tap a chapter title, a main heading, a subsection title, and each plus/minus control; verify each opens or expands the correct existing content.
- Confirm the three palette buttons fit entirely inside the Appearance card.
- Switch Ocean/Violet/Amber and Light/Dark; close and reopen the drawer, then relaunch the app to verify persisted appearance settings.
- Confirm the drawer still closes by CLOSE and by tapping the dimmed outside area.
- Confirm the study reader, bookmarks, search, progress, and offline use are unchanged.

### Screenshot evidence required

Capture:
1. Drawer at the top with CH 01 expanded.
2. CH 01 with a nested subsection expanded.
3. Appearance card at the narrowest supported width.
4. Drawer scrolled near the final chapters.

A successful compile or package is not a substitute for these screenshots.

## Completion status

- [x] Repository and active branch verified.
- [x] Source of the clipping and palette overflow identified.
- [x] Content-aware row sizing and responsive palette correction committed.
- [ ] Rust/APK/AAB CI rechecked on the correction commit.
- [ ] Physical-device screenshots reviewed.
- [ ] Only then consider marking PR #4 ready for review.
