# Interface design system

## Product direction

Human Genetics is a private, offline-first scientific reading app. The interface should feel like a well-designed reference book, not a dashboard, social app or generic collection of cards.

## Visual language

- Primary canvas: cool near-white #F3F6FA.
- Masthead: deep navy #142638.
- Primary accent: scientific teal #087E8B.
- Highlight: pale cyan #E3F3F5; brighter cyan #67D3D5 is reserved for the dark masthead.
- Text: deep blue-black #142638; secondary text #647589.
- Surfaces: white #FFFFFF with restrained blue-grey borders #E0E8EF.
- Avoid the previous cream-and-olive palette, excessive decorative graphics, gradients, fake statistics and redundant cards.

## Layout rules

- Android-first layout with a compact masthead, persistent bottom navigation, an in-app back control and a persistent light/dark theme toggle.
- Four destinations only: Home, Search, Saved and Reader. Chapters are opened from the home study library; no separate empty destination is added.
- Home has one clear next action, then the chapter list and a compact link to original textbook pages.
- Study content gets the largest visual area. The reader renders parts, numbered sections, subsections, internal headings, paragraphs and lists as distinct text levels. Body text is serif and high contrast; headings remain sans-serif. A−/A+ controls (12–24 px) remain available. Do not wrap the whole chapter in a decorative card or repeat navigation actions already provided by Back.
- On wider windows, center the reading column and cap it at approximately 760 logical pixels; on phones, use the available width without horizontal scrolling.
- Search results show the matching chapter/page, a short excerpt and one clear open action.
- Empty states explain what is missing and what the user can do next.
- Use touch targets around 40–54 px high. Keep borders subtle and radii consistent.
- No fake progress, page counts, statistics, decorative image placeholders or unsupported feature claims. Show source-page imagery only when a real local page image exists.

## Existing functionality to preserve

- Offline built-in study chapters.
- Full-text search across study content and imported source pages.
- Bookmarks for chapters and original pages.
- Original page image and extracted-text reader.
- Previous/next page navigation and resume-reading callback.
- Private local .local-book package remains on device; do not upload textbook PDFs, extracted source text or page images to the public repository.

## Accessibility and readability

- Maintain high contrast for all body and secondary text.
- Keep labels explicit; do not rely on icons alone.
- Use larger reading text than navigation metadata.
- Preserve wrapping for long scientific terms and chapter titles.
- Keep navigation visible and reachable on small Android screens. The back control returns to the actual previous screen, including search/bookmark result origins. Theme and reading-size preferences persist locally.
