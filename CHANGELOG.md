# Changelog

Output shapes are part of the public contract: a shape change gets a
release note here.

## 0.7.3 — 2026-12-12

- New target `benchmark-series`: daily benchmark and account percent
  series from `Cumulative Benchmark Comparison`. Benchmark fields are
  the printed cumulative levels' day differences (decimal);
  `account_return_pct` sources ONLY `Time Period Performance
  Statistics` — the comparison section's own account column merely
  validates (chain-within-printed-rounding) and nulls the account
  field with a counted note on disagreement. Vector
  `benchmark_series.json` joins the shared envelope set.
- `dividends`: `calendar_view` now states what the table is —
  `accrual (pay date)` (it is built from accrual rows; the `cash`
  label misrepresented it). Additive `postings.accrual_only_net`: net
  accruals for pay months with no posted cash in the file.
- JSON writer: non-finite ratio text renders as `null`, never the
  literal `NaN`/`Infinity` token (reports are always strict JSON).
  Reachable path: a seeded book stating a return ≤ -100% in one
  period makes the compounded factor negative, so annualization is
  undefined — `risk-ratios` and `tail-risk` print `null` for every
  ratio derived from it.
- `realized-stlt`: a file whose `Period` is missing or unparseable
  yields no account-year record (counted once in a report note)
  instead of a `year:"????"` bucket.
- `dividends`: an accrual row without a parseable `Pay Date`, or a
  posting without a parseable posting date, is dropped (counted once
  in a report note); the raw-echo and `????` month buckets are gone.
- `income`: a booked detail row with a missing or unparseable date is
  dropped (counted once in a report note) instead of landing on a
  `year:"????"` book; accrual sections still need no row date.
- Posting-date precedence: `Value Date` is the fourth source
  (`Date` → `Date/Time` → `Pay Date` → `Value Date`). Activity
  `Borrow Fee Details` rows print no `Date`; their detail rows key
  the year of their `Value Date` instead of `year:"????"`.
- `income`: `Borrow Fee Details` footers (label in the `Currency`
  cell, blank `Symbol`) are excluded by `footer_row` like every other
  section; `borrow_fees` and `borrow_fee_rows` count detail rows only.
- `risk-series`, `risk-ratios`, `tail-risk`: portfolio files now feed the
  shared equity curve by chaining their stated portfolio returns at the
  file's cadence, anchored at the file's first positive NAV (`Key
  Statistics` `BeginningNAV`, else the first positive allocation `NAV`
  cell). Activity-file output is byte-identical; ratio measures are
  anchor-independent.
- `cash-books`: `cash_all_ccy` reads the block's `Ending Cash` row; a
  printed `Ending Settled Cash` twin no longer shadows it (the block
  marker rides every base-block row, so the last numeric row used to
  win). `cash_base_ccy`, `forex_balances_usd` and all shapes unchanged.
- `economics` and `idle-cash`: the all-currency cash read goes through
  the same `Ending Cash` gate (label-agnostic on their own template,
  so existing outputs are unchanged; it rejects a settled twin on
  exports that print one).
- Detail-row attribution (`income`, `financing-legs`, `dividends`,
  `economics`, `capital-base`, `subaccount-ledger`): a detail row
  without an `Account` cell inherits the unit's primary account
  (statement meta, `Account Information`, or `Introduction` — bare
  tokens only); the empty `account` and `year:"????"` rows on
  portfolio books are gone (`Pay Date` now feeds the posting-date
  precedence). Entity rollups attribute to `unknown`; funder ids in
  interest descriptions are never routed.
- Section summary rows (`income`, `dividends`, `financing-legs`): the
  printed `Total` / `Total in USD` / `Total Interest in USD` /
  `Starting/Ending … in USD` lines inside Dividends, Withholding Tax,
  Interest and Change in Dividend Accruals are excluded from all sums
  (they double-counted their sections); exact-label vocabulary, rows
  with any attribution never match. A section printing only summary
  rows is a counted note, not a silent zero.

## 0.7.2 — 2026-12-11

Cash arrives as the three books the statements print. BREAKING: one
target is removed; the others keep their shapes.

- Removed: `cash-coverage`. The coverage ratio was the consumer's one
  division; the raw books now arrive per file from the new target below.
- Added: `cash-books` — per file `as_of`, `base_currency`,
  `cash_base_ccy` (the base currency's own cash block; null, with a
  note, when the file discloses no base), `cash_all_ccy` (the all-
  currency cash converted to base — the `Base Currency Summary` CSV
  ledger / Flex `BASE_SUMMARY` block, the NAV cash class) and
  `forex_balances_usd` (currency-position market values; a printed
  `Asset Category` `Total` subtotal is counted once). No rates derive
  money; no ratio is computed.
- `leverage`: a `Forex Balances` `Total` subtotal row no longer joins
  the fx-leg sum (`cash_total` was 2x on CSVs that print one).
- Flex: `FxPosition` `value`/`costBasis` project as `Value in USD`/
  `Cost Basis in USD`, their CSV twin's column names, so the fx book is
  visible to `Forex Balances` readers on both families.
- Target count unchanged at 47; C ABI shape unchanged (registry entry
  removed, no signature moves).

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
