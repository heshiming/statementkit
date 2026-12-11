# Changelog

Output shapes are part of the public contract: a shape change gets a
release note here.

## 0.7.1 — 2026-12-11

The stated period return (`twr`) now arrives from all three input
encodings. Additive: existing monthly activity output is
byte-identical, and the C ABI and bindings are unchanged.

- `twr` emits a record from any unit that states a rate or prints a NAV
  anchor (the table 1 gate is relaxed — a strict superset of the old
  rule): daily curve files and EAV-only monthlies now yield records,
  with the `Change in Combined NAV` EAV values echoing into
  `opening_nav`/`closing_nav` where table 1 is absent.
- Flex XML: `ChangeInNAV/@twr` prints at percent scale; it rescales to
  a fraction and sources `table2`, counted in a note.
- Portfolio-analysis CSV: `Time Period Benchmark Comparison` rows feed
  the same fragment. Monthly rows pass through (`source`
  `stated_series`); daily rows chain per calendar month
  (`stated_chain`, decimal product). `period` echoes the ISO month;
  `opening_nav`/`closing_nav` echo the `Allocation by …` NAV column,
  seeded from `Key Statistics` `BeginningNAV` for the file's first
  month. A file printing no series rows and no NAV column still
  yields zero records.
- `source` vocabulary gains `stated_series` and `stated_chain` beside
  `table2 | nav_chain | none`.
- The allocation-NAV reader moved from `nav_series` to the shared
  `targets/pa_nav.rs` (moved verbatim; `nav-series` output
  byte-identical).
- Shared vectors: `flex_stream.json` and `portfolio_daily.json`,
  `portfolio_stream.json`, `portfolio_multi.json` gained the `twr`
  leg. Docs carry the flipped emptiness contract for `twr` on
  analysis files.

## 0.7.0

Flex XML ingestion reaches CSV parity: NAV class tables, per-record
`account` merge keys, realized P/L and borrow fees by symbol, typed
cash from the statement-of-funds section, and per-currency ending cash
as the primary cash figure. 47 targets, output shapes and ABI
unchanged, CSV output byte-identical.

Earlier releases (0.1.0–0.6.0): see the annotated tags and git history.
