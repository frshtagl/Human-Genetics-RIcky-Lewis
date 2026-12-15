# Interface design system

## Product direction

Human Genetics is a private, offline-first scientific reading app. The interface should feel like a polished reference book, not a dashboard, social app or generic collection of decorative cards. The study text is the primary content; navigation and visual learning support it.

## App identity

- Use the custom teal-and-gold double-helix mark on a deep-navy field for the launcher and desktop window, with a small masthead mark.
- Keep the academic byline (Dr. Usman · UHS Lahore) small and secondary to the app name.
- Preserve the stable Android application ID and existing signing identity.

## Visual language

- Primary canvas: cool near-white #F3F6FA.
- Masthead: deep navy #142638.
- Primary accent: scientific teal #087E8B.
- Highlight: pale cyan #E3F3F5; brighter cyan #67D3D5 is reserved for the dark masthead.
- Text: deep blue-black #142638; secondary text #647589.
- Surfaces: white #FFFFFF with restrained blue-grey borders #E0E8EF.
- Dark mode uses the existing deep navy/blue-grey palette.
- Retain teal, violet and amber accent choices.
- Avoid decorative gradients, fake statistics, redundant title blocks, placeholder images and unnecessary motion.

## Android-first layout

- Respect Android status-bar and navigation-bar safe areas; verify the reserved areas on a real device with gesture and three-button navigation.
- Keep a compact masthead with one app title, the small academic byline, a Back action on secondary screens and a MENU action. Put light/dark and accent-palette controls inside the drawer so the reading header stays uncluttered.
- The masthead title must use flexible width. Fixed controls must fit a 360-logical-pixel viewport without clipping or horizontal scrolling.
- Use 44–48 logical-pixel touch targets for primary navigation actions, restrained 10–12 px corner radii and widths that fit their labels.
- Use a compact MENU control in the masthead to open an overlay navigation drawer. It contains Home, all 13 expandable chapters with numbered section/subsection links, One-Liners, Mindmaps, Quiz, Search, Saved, Original Reader and appearance controls.
- Remove persistent bottom navigation; it duplicates the drawer and consumes reading height. Keep the masthead compact with Back and MENU controls.
- On phones, the drawer overlays the reader and occupies up to about 88% of the viewport width; consider a persistent sidebar on wider screens in a later responsive pass.
- Use explicit MENU text and accessible touch targets rather than unsupported icon-font glyphs.
- Chapter, section and subsection rows must use readable 12–13 px labels and at least 44 logical pixels of touch height. Highlight the open chapter and last section selected from the drawer; selecting a subsection must reopen its parent section when the drawer is next opened.
- Keep the drawer width continuous across phone breakpoints (approximately 86% of narrow screens, capped at 360 logical pixels).

## Home

- Show one compact start/continue card, then the chapter list.
- Chapter cards use consistent padding, a clear chapter title, a concise subtitle and one compact Open action.
- Keep the original textbook reader entry secondary to the built-in study chapters.
- Do not display fake progress or chapter-completion percentages.

## Study reader

- The study content gets the largest visual area.
- Keep the chapter title and subtitle compact. Place Save and text-size controls on one aligned action row.
- Body text remains serif, high-contrast and left-aligned. The default reader size is 16 px and remains adjustable from 12–24 px, with line-height near 1.35.
- Headings remain sans-serif with a clear chapter/section/subsection hierarchy.
- Center the reading column and cap it near 760 logical pixels on wider windows; on phones use available width without horizontal scrolling.
- Render paragraphs, bullets, numbered items and native two-column comparison tables as text, never as screenshots.
- Tables must remain legible on phones: short first column, explanatory second column, wrapped cell text, subtle borders and no horizontal scrolling.
- Do not wrap the entire chapter in a decorative card or repeat navigation actions already provided by Back.
- Provide chapter contents through the global drawer. It expands all thirteen chapters, their main headings and nested subsections; selecting a heading scrolls to the existing heading in the same reader without copying text.
- Do not render a duplicate chapter-contents card inside the study reader.

## Visual learning

- Keep the visual-resource section collapsed by default so the chapter text appears without a long stack of diagrams.
- The section contains the 25 PlantUML mindmaps, two inheritance diagrams and three Chapter 9 reference figures.
- Preserve the inline map preview, Open Image action, full-screen viewer, zoom controls and scroll-based panning.
- All visual resources must be local and work offline. Never replace a missing figure with a fake placeholder.
- Test the image viewer on a physical Android device; do not claim pinch-zoom unless it is implemented and verified.

## One-liners

- Provide a dedicated 1-Liners destination, separate from the full chapter reader.
- Group the 780 statements by chapter and provide one compact chapter filter, defaulting to All chapters. The drawer's per-chapter One-Liners row and the filter control must stay synchronised; only the selected chapter's group should occupy the layout.
- Keep each point as one mechanism-rich sentence with a short topic cue and sequence number.
- Use restrained chapter grouping; do not create a separate decorative card for every fact.
- Preserve all existing statements and the user's chapter filter when navigating away and back.

## Quiz

- The Quiz tab uses the current 202-question bank across all thirteen chapters.
- Each question has four selectable options, a Check Answer action, immediate correct/incorrect feedback, the verified correct option and the original explanation.
- The chapter filter includes MCQs from every chapter. Chapters 2 and 3 also retain their original short-answer self-tests in the Reader.
- A session score counts correct and answered questions; changing the chapter filter or pressing Reset clears the session. Display only the active question card, collapse inactive cards without layout gaps, and preserve each question's answer state when navigating.
- This is an untimed study-practice mode. Randomization and a timed exam mode are future options, not part of the current implementation.
- Do not invent answer keys, duplicate questions or remove source explanations.

## Search, saved items and original reader

- Search results show the matching chapter/page, a short excerpt and one clear Open action.
- Preserve search across all thirteen study chapters and imported textbook pages.
- Preserve local bookmarks, previous/next page navigation, resume-reading and extracted-text reading.
- Display original page images only when a real local image exists; otherwise show extracted text without a fake image placeholder.
- Keep the private .local-book package on-device.

## Typography and accessibility

- Avoid tiny interface labels: target at least 10–11 px for secondary labels and 12–14 px for supporting text where space permits; licensing attribution may remain smaller.
- Main reader text remains adjustable from 12–24 px.
- Maintain high contrast in both themes and all accent palettes.
- Use touch targets around 40–54 px high where possible.
- Wrap long scientific terms and chapter titles.
- Ensure system status and navigation bars never obscure controls.


## Mobile rendering correction — 13 December 2026

- Text-first screen ScrollViews must explicitly constrain `content-width` to their own viewport width and set their primary VerticalBox to `width: 100%`. Do not let wide conditional figure content determine the width of the entire reading page.
- The chapter drawer must use one source-ordered `SectionNavRow` per section-index entry. A `shown` property collapses unrelated rows to zero height; do not add a second wrapper rectangle.
- Size each chapter/section/subsection row from its wrapped label's measured `preferred-height + 16px`, with a 52px minimum. Do not hard-code 62–64px row heights or force wrapped `Text` to `height: 100%`.
- Keep the 44px expand/collapse action vertically centred and independently clickable.
- Keep the Appearance controls in the fixed drawer header area, outside the chapter ScrollView, so dark mode and palette selection remain discoverable regardless of scroll position.
- Ocean, Violet and Amber are full light/dark palettes, not accent-only variations. Save the selected palette in the existing local preferences table. Palette options must stretch evenly within the available width rather than using fixed 80px widths; verify at 320dp and 360dp.
- Keep text size controls compact on 360 dp screens. Test at 360 dp width and verify that the SAVE and font-size controls remain fully visible.

The Quiz currently presents 226 explained MCQs across all thirteen chapters. Chapters 2 and 3 retain their separate short-answer self-tests.
