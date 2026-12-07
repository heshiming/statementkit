---
version: 1
slug: "readme-md"
primary_target: "README.md"
related_targets: ["assets/logo.svg", "assets/mark.svg", "assets/mark-16.svg",
  "assets/badge-license.svg", "assets/badge-docs.svg", "assets/badge-release.svg"]
---

# Surface brief — GitHub README

Mode: Persuade (first-visit evaluation) executed with Read discipline.
Visitor: fintech developer deciding whether to adopt, before installing.

## Direction contract

THESIS: the repo front page is the canon world's second surface — the same
white/hairline/single-blue identity as the docs site, compressed into a
GitHub card. No popularity figures anywhere (project is early by owner's
call): badges are facts only — license, docs, version.

FIRST VIEWPORT: centered lockup (sk tile + Schibsted 700 wordmark), one-line
tagline, badge row (license / docs / release), language tag row. Then: one
paragraph, one-line pipeline diagram, install table, one Python example.

ASSETS (committed, self-contained SVG — text converted to paths from the
docs' embedded fonts; no external fetches; `@media (prefers-color-scheme)`
inside each SVG flips ink/badge surfaces for GitHub themes; blue tile is
theme-fixed):
- assets/logo.svg — 44px lockup, wordmark -0.01em.
- assets/mark.svg — 64px tile ("sk", 0.60em, rx 0.23·size).
- assets/mark-16.svg — small-size optical variant, single "s" at 0.72em.
- assets/badge-*.svg — 22px pills, JetBrains Mono 500 @11.5px, hairline,
  rx 5.5, hover stroke blue; not shields.io.
Tile/accent blue: #1574c1 (owner asked "slightly greener" than the docs'
#1d4ed8; hue 224→207, white-on-tile 4.88:1, tile-on-GitHub-dark 3.88:1).
Builder: .impeccable/logo_build.py (stdlib + fontTools + brotli; badge
mono extracted from docs/fonts.css, wordmark from the vendored font).
Wordmark + tile: Hanken Grotesk 700 paths (owner pick, round 2), static
woff2 vendored at .impeccable/fonts/ with OFL text. Wordmark size is
x-height-matched to a 15.8px canon on the 44px tile (fsize 32.07);
hand-kerns {nt -0.012em, tk -0.004em}; 1.5px optical raise for the
all-lowercase mass. Badges stay JetBrains Mono. Vision-reviewed: ship.
Variant sheets (round 1 blues/fonts, round 2 faces x-height-matched,
light+dark, kerned rows): .impeccable/review/logo-variants{,-2}.html.

## Guarantees of content truth

Install lines, example, and version taken from docs/src/quickstart.md and
docs/src/languages/*.md. C example deliberately omitted from README (ABI
names live in the docs' C guide). Disclaimer stays on-surface (footer).

## Open items

None. Docs integration landed: menu-bar tile is `mark.svg` (ledger.css
background-image), wordmark is Hanken 700 (face appended to docs/fonts.css),
accent is #1574c1 light / #67afe9 coal (7.94:1 on coal ground), favicon is
mark-16.svg swapped at runtime (canon-chrome.js holds it against mdBook's
book.js reset with a head observer). logo_build.py copies both marks into
docs/src/. Also fixed: wordmark/Docs-link depth came from counting URL
slashes, which mis-resolved one level too high under the Pages
/statementkit/ prefix (live prod bug); rootPrefix() now reads mdBook's own
pre-computed ../ off a stylesheet link.
