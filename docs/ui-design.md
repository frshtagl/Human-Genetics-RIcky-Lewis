# Interface design system

## Product direction

Human Genetics is a private, offline-first scientific reading app. The Android launcher label and desktop window title are both Human Genetics; the Android application ID remains stable for in-place upgrades. The interface should feel like a well-designed reference book, not a dashboard, social app or generic collection of cards.

## App identity

- Use the custom teal-and-gold double-helix mark on a deep-navy field for the launcher and desktop window, with a small 36px identity mark in the masthead; never use it as a large decorative reading image.
- Keep the academic byline (Dr. Usman · UHS Lahore) small and secondary to the app name.

## Visual language

- Primary canvas: cool near-white #F3F6FA.
- Masthead: deep navy #142638.
- Primary accent: scientific teal #087E8B.
- Highlight: pale cyan #E3F3F5; brighter cyan #67D3D5 is reserved for the dark masthead.
- Text: deep blue-black #142638; secondary text #647589.
- Surfaces: white #FFFFFF with restrained blue-grey borders #E0E8EF.
- Dark mode uses the existing deep navy/blue-grey palette.
- Avoid decorative graphics, gradients, fake statistics, redundant title blocks and placeholder images.

## Android-first layout

- Respect Android status-bar and navigation-bar safe areas. The masthead must begin below the status bar; bottom navigation must sit above the system navigation area.
- Keep a compact masthead with one app title, the supplied academic byline (Dr. Usman · UHS Lahore), an in-app Back action on secondary screens and a compact light/dark toggle.
- Use a consistent button system: controls are 40 logical pixels high, restrained 10–12 px corner radii, and widths that fit the label rather than oversized pills.
- Bottom navigation has five destinations: Home, 1-Liners, Search, Saved and Reader. Use readable text labels rather than unsupported font-glyph icons; keep all five touch targets equal and readable on narrow phones.
- Keep navigation visible and reachable on small Android screens. Labels must be explicit; do not rely on icons alone.

## Home

- Remove the repeated large “Human Genetics” hero title and generic promotional sentence.
- Show one compact start/continue card, then the study-chapter list.
- Chapter cards use consistent padding, a short title, a concise subtitle and one compact Open action.
- Keep the original textbook reader entry as a secondary action, not a second hero.
- Do not display fake progress or a chapter-completion percentage.

## Study reader

- The study content gets the largest visual area.
- Do not repeat a “Study Chapter” kicker when the title already identifies the screen.
- Keep the chapter title and subtitle compact. Place Save and text-size controls on one aligned action row.
- Body text remains serif, high-contrast, left-aligned and adjustable from 12–24 px, with a comfortable line-height near 1.3; headings remain sans-serif with clear section/subsection hierarchy. The native Slint Text element does not provide full paragraph justification, so do not simulate it by inserting variable spaces.
- Center the reading column and cap it at approximately 760 logical pixels on wider windows; on phones use available width without horizontal scrolling.
- Render paragraphs, bullets, numbered items and native two-column comparison tables as text, never as screenshots.
- Tables must remain legible on phones: short first column, explanatory second column, wrapped cell text, subtle borders and no horizontal scrolling.
- Do not wrap the whole chapter in a decorative card or repeat navigation actions already provided by Back.

## One-liners revision tab

- Provide a dedicated 1-Liners destination in bottom navigation, separate from the full chapter reader.
- Group statements by chapter and provide one compact chapter filter; default to All chapters.
- Keep each point as one mechanism-rich sentence with a short topic cue and sequence number.
- Use restrained chapter grouping and clear text hierarchy; do not create a separate decorative card for every fact.
- Preserve the user's current filter while navigating away and back.

## Search, saved items and original reader

- Search results show the matching chapter/page, a short excerpt and one clear open action.
- Empty states explain what is missing and what the user can do next.
- Preserve original page image and extracted-text reading only when a real local image exists; otherwise show extracted text without a fake image placeholder.
- Preserve previous/next page navigation, resume-reading and local bookmarks.

## Existing functionality to preserve

- Offline built-in study chapters.
- Full-text search across study content and imported source pages.
- Bookmarks for chapters and original pages.
- Original page image and extracted-text reader.
- Previous/next page navigation and resume-reading callback.
- Private local .local-book package remains on device; do not upload textbook PDFs, extracted source text or page images to the public repository.
- Theme and reading-size preferences persist locally.

## Accessibility and readability

- Maintain high contrast for body and secondary text in both themes.
- Use touch targets around 40–54 px high where possible.
- Keep labels explicit and text wrapped for long scientific terms and chapter titles.
- Do not depend on unsupported icon-font glyphs.
- Ensure system status and navigation bars never obscure app controls.
