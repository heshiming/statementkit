# DESIGN.md — statementkit docs

The visual system for the mdBook site in `docs/`. World: "canon" — mainstream
developer-docs craft at the level of Bun's docs. Replaces the earlier "Ledger"
identity (warm paper + teal). Rendered surfaces: `docs/ledger.css` (all
tokens + structure), `docs/fonts.css` (embedded fonts), `docs/canon-chrome.js`
(wordmark, Install language tabs, group icons), `docs/footer-notice.js`.

## Principles

- White ground, hairline rules; structure by 1px lines, never shadows or heavy borders.
- One blue accent, only on state: active nav item, active tab underline, links. Red is error-only and unused here.
- Brand and chrome stay neutral; the content carries the color.
- Native mdBook affordances (theme popup, search, sidebar drawer, print) are restyled, never replaced.

## Type

| role | face | size / weight |
|---|---|---|
| everything UI + prose | Schibsted Grotesk (variable 400–700, self-hosted OFL) | body 15.5px/1.72, H1 2.35em/600, H2 1.62em/600 with 1px rule above, H3 1.17em/600 |
| code + identifiers | JetBrains Mono (variable 400–700, self-hosted OFL) | 0.9em in blocks; inline `.88em`, no chip, accent-colored |
| brand wordmark only | Hanken Grotesk 700 (static, self-hosted OFL; not for UI/prose) | menu-bar wordmark 16.5px, -.01em |
| chrome labels, tabs, nav | Schibsted Grotesk | 13.5–14.5px, weight 500; active = ink + accent underline, never heavier-only |

Wordmark: Hanken Grotesk 700, 16.5px, -.01em tracking, ink. Brand tile is
the real `mark.svg` (azure #1574c1, white sk — same file as the README
logo family), not a CSS-drawn tile.

## Color (light / coal)

| token | light | coal |
|---|---|---|
| ground | #ffffff | #101214 |
| rail | #fafafa | #0b0c0e |
| ink (headings, active text) | #101012 | #e8eaed |
| body | #3f3f46 | #b4b7bd |
| muted / inactive tabs | #6b7280 | #9aa0a8 |
| hairline | #e8e8e5 | #2a2c30 |
| panel tint (code, kbd, quote) | #f6f6f4 | #15171a |
| accent (links, active) | #1574c1 | #67afe9 |

Light code-pane tokens: keyword #574b7a, string #3f6b47, number #8a5636,
title/section #1574c1, type/built_in #0f6a8f, comment #8f8f8c. Coal reuses
mdBook's tomorrow-night palette on the #15171a pane.

## Components

- **Menu bar** (`#mdbook-menu-bar` — id-specificity required): fixed to the
  viewport top, full width, 57px (`--menu-bar-height` overridden), white,
  1px bottom hairline, 22px inline padding. Left→right: `mark.svg` 21px brand tile (theme-independent;
  copied to `docs/src/` by `.impeccable/logo_build.py`) + 16.5px/700
  Hanken wordmark, nav pills Docs (active = tint pill, ink 600) + GitHub
  (external), 240px search pill (magnifier mask + `kbd /`, opens native
  search via `#mdbook-search-toggle`; the native `/` keybinding is
  mdBook's own — re-binding it double-toggles). Printer and octocat
  buttons hidden (octocat duplicates the GitHub pill); hamburger + theme
  toggle kept. Below 1200px the search pill yields to the native
  magnifier icon.
- **Sidebar**: starts below the menu bar (`top: --menu-bar-height`), so the
  bar spans full width and nav/content split under it; below 620px it
  overlays the full-width content (shadow, z 100) instead of pushing.
  Default width 224px (`--sidebar-target-width` override;
  drag-resizable, and a dragged width persists in localStorage and wins
  over the default). White (light theme), 1px right hairline; chapter links
  13.5px/500, hover ink; active = ink 600 + 2px accent left bar (not blue
  text); group headers = SUMMARY part titles with drawn 13px line icons
  (book / crosshair / external-link) via `data-skicon` set in
  canon-chrome.js; `SUMMARY.md` carries `# Get started` so the first part
  gets a header too; resize dots hidden until hover.
- **Install language tabs** (`.sk-tabs/.sk-tab/.sk-pane`): built at runtime from the six `h3` blocks under `## Install` in quickstart.md; sticky under the bar; 500-weight labels, active = ink 600 + 2px accent underline; choice persisted in `localStorage['sk-tab-lang']`, hashable (`#go`), sidebar anchors re-activate the tab via hashchange.
- **Code panels**: #f6f6f4 (or #15171a) + hairline border + 8px radius; no left accent bar.
- **Inline code**: JetBrains Mono .88em, accent color, transparent (no chip) — must out-specify mdBook's `html.light .hljs` rule (theme-scoped selector required).
- Footer notice is muted gray, no opacity hack.

## Motion & interaction

None beyond native transitions; sticky tab strip is the only movement. Hover states are tint (`rgba(16,16,18,.05)` / `.06`) + accent text.

## Layout

Content column is set by the theme, not mdBook: the wrapper
`#mdbook-content` caps at 1160px (centered); the inner `main` has
mdBook's 750px cap (`--content-max-width`) lifted to none; prose
(`p`, `blockquote`, `ul`, `ol`) is capped at 740px so code panels,
tables and hairline rules use the full width. mdBook sets
`html{font-size:62.5%}` — 1rem = 10px in its pages — so theme
dimensions are written in px, never rem.

## Verification

Drilled live at 2560 / 1440 / 820 / 390 in light + coal: content 1160px column (prose 740px), six tabs switch panes and persist; nested pages get correct wordmark depth; search native; `mdbook build` clean (CI builds `./mdbook build docs`).
