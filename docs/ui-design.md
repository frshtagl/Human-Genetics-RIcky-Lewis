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
- Keep a compact masthead with one app title, the small academic byline, a Back action on secondary screens, a light/dark control and the accent-palette control.
- The masthead title must use flexible width. Fixed controls must fit a 360-logical-pixel viewport without clipping or horizontal scrolling.
- Use consistent controls around 40 logical pixels high, restrained 10–12 px corner radii and widths that fit their labels.
- Bottom navigation has six destinations: Home, 1-Liners, Quiz, Search, Saved and Reader. Keep all six labels explicit, equal-width and readable on narrow phones.
- Keep navigation visible and reachable; do not rely on unsupported icon-font glyphs.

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
- Keep the chapter contents panel available for direct jumps; preserve its existing IDs, block-index relationships and callbacks.

## Visual learning

- Keep the visual-resource section collapsed by default so the chapter text appears without a long stack of diagrams.
- The section contains the 25 PlantUML mindmaps, two inheritance diagrams and three Chapter 9 reference figures.
- Preserve the inline map preview, Open Image action, full-screen viewer, zoom controls and scroll-based panning.
- All visual resources must be local and work offline. Never replace a missing figure with a fake placeholder.
- Test the image viewer on a physical Android device; do not claim pinch-zoom unless it is implemented and verified.

## One-liners

- Provide a dedicated 1-Liners destination, separate from the full chapter reader.
- Group the 780 statements by chapter and provide one compact chapter filter, defaulting to All chapters.
- Keep each point as one mechanism-rich sentence with a short topic cue and sequence number.
- Use restrained chapter grouping; do not create a separate decorative card for every fact.
- Preserve all existing statements and the user's chapter filter when navigating away and back.

## Quiz

- The chapter files contain 138 distinct MCQs across Chapters 1 and 4–13. The Rust data parser now exposes structured stems, four options, correct-option indices and explanations for all 138; the current Quiz tab still displays only 32 from Chapters 10–13.
- Chapters 2 and 3 contain short-answer self-tests and should remain a distinct practice format.
- MCQ formats vary: separate A–D option lines with inline answers (Chapters 1, 4 and 5), separate numbered answer-key explanations (Chapters 6–9), and inline A–D choices with inline answers (Chapters 10–13).
- Next, wire the full bank into selectable-answer practice with per-question feedback, retained explanations, chapter filtering and scoring.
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
