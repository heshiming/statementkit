# PLAN-field-rename — standardize output field names

Renames vendor-branded and inconsistent output field names to industry
vocabulary (OFX / ISO 20022 / GIPS / us-gaap). Each step is one commit; the
commit carries the code rename AND the test/vector updates together. Steps 1–9
are independent in effect but listed so each still passes every gate.
Tier-C candidates (grain, gross_over_nav, delta_unrealized, hours class,
pay-month) are deliberately NOT in this plan.

## Contract context (verified)

- Field names are pinned in two places: shared vectors `tests/vectors/*.json`
  and Rust report-text assertions (`report.contains("\"key\":…")`) in
  `crates/statementkit/tests/target_*.rs`.
- Bindings carry no field names: python/go/node suites run only
  `stream.json` / `stream_filter.json` (neither opens `syep`); Java runs the
  vectors dir generically. No binding source changes for any step.
- `docs/book/` is a build artifact (untracked); rebuild with
  `scripts/docs.sh`. `docs/src/extractors.md` embeds example JSON per target
  and must be updated in the same commit.
- Statement INPUT text keeps vendor wording: fixture CSVs and description
  matchers (`d.contains("syep")`, `"yield enhancement"`) never change — the
  library still classifies on statement text (AGENTS rule: labels
  sub-categorize). Only OUTPUT keys/values change.
- `tests/fixtures/` never change in any step.

## Rename table (decisions)

| # | Old (output) | New | Rationale |
|---|---|---|---|
| 1 | target `syep`; `income.account_years[].syep`; bucket value `"syep"`; `syep_rate_pct`; notes text "SYEP …" | target `stock-loan`; `income.account_years[].stock_loan`; bucket `"stock_loan"`; `fee_rate_pct`; "Stock loan …" | "Stock Yield Enhancement Program" is a broker program brand; industry term is stock lending/loan |
| 2 | `basis_recon`: `ib_cost_price`, `rel_diff_vs_ib` | `statement_cost_price`, `rel_diff_vs_statement` | vendor name in field; "statement" is truthful and portable |
| 3 | `income.account_years[].withholding`; `dividends.withholding` | `withholding_tax` (both) | ISO 20022 `WhldgTaxAmt`, OFX `WITHHELD` |
| 4 | `allocation`: `classes[].share`, `currency_shares[].share`, `top_classes[].share` | `weight` | same concept as `weights` target; `weight` is the portfolio standard; `share` collides with share-counts |
| 5 | `nav_total` (allocation, weights, cash_coverage) | `nav` | leverage already uses `nav`; NAV is the standard noun |
| 6 | `financing_legs`: `buckets[].usd` | `amount_usd` | one money-suffix convention `<measure>_usd` (flow_timing already) |
| 7 | `flow_timing`: `twr.total` | `twr.cumulative_return` | GIPS "cumulative return"; matches `twr` target's `chain.cumulative_return` |
| 8 | `nav_series`: `starting_value`/`ending_value`; `twr`+`xirr`: `prior_total`/`current_total` | `opening_nav`/`closing_nav` (all three) | one opening/closing convention, NAV-noun consistent with #5 |
| 9 | `cash_coverage`: `periods[].cash_base` | `cash_total` | leverage/idle_cash already use `cash_total` |

Kept on purpose: `wash_sales.symbols[].share` (share of loss flagged — a
proportion, not a portfolio weight); `hold_seconds.same_day_share` (same
reading); all verbatim statement-label pass-throughs
(`nav_series…components.*`, `ticker_map.sections.*`, section/bucket names that
echo statement text); `accruals` keys; `xirr` name; `syep` matcher strings.

## Commit template (every step)

1. Edit vectors `tests/vectors/*.json` to the new names → suite goes RED.
2. Rename in `crates/statementkit/src/targets/*.rs` (and `src/target.rs` for
   step 1) and fix assertions in `crates/statementkit/tests/target_*.rs`
   (+ `session_selection.rs` where listed).
3. Update the affected excerpts/prose/anchors in `docs/src/extractors.md`.
4. Gates, all green, every commit:
   `cargo fmt --all --check` ·
   `cargo clippy --workspace --all-targets -- -D warnings` ·
   `cargo test --workspace` ·
   `bash scripts/c-smoke.sh` ·
   `bash scripts/bindings-test.sh`
5. Commit: short subject, bullet body (AGENTS style), e.g.
   `Rename syep surface to stock-loan` — body: keys renamed, matcher text
   kept, vectors + tests updated.

## Steps

### Step 1 — `syep` → `stock-loan` (target + keys + bucket value)

- `src/target.rs`: registry name `syep` → `stock-loan`.
- `src/targets/syep.rs` → `src/targets/stock_loan.rs` (module rename; `name()`
  returns `"stock-loan"`); output key `syep_rate_pct` → `fee_rate_pct`;
  matcher strings unchanged.
- `src/targets/income.rs`: output key `syep` → `stock_loan`; note text
  "SYEP customer interest…" → "Stock loan interest…". Classifier unchanged.
- `src/targets/interest.rs`, `src/targets/financing_legs.rs`: emitted bucket
  label `"syep"` → `"stock_loan"`. Classifiers unchanged.
- Rename `tests/vectors/syep.json` → `stock_loan.json`; update bucket values
  in `interest.json`, `financing_legs.json`; key/note edits in `income.json`.
  (`stream.json` opens no `syep` — verified.)
- Rename `crates/statementkit/tests/target_syep.rs` →
  `target_stock_loan.rs`; fix `Session::open(&["syep"])` → `["stock-loan"]`
  and pinned keys in target_income/target_financing_legs tests.
- Docs: quick-index row + `### syep` section rename, income/interest/
  financing-legs excerpts.

### Step 2 — basis_recon vendor names

- `ib_cost_price` → `statement_cost_price`, `rel_diff_vs_ib` →
  `rel_diff_vs_statement` in `basis_recon.rs`, `basis_recon.json`,
  `target_basis_recon.rs` (incl. test fn name `…_vs_ib_cost_price` and
  `// … vs IB …` comments); notes text "IB Cost Price (WAC)…" → "Statement
  cost price (WAC)…" (vector pinned — update both). Docs excerpt.

### Step 3 — `withholding` → `withholding_tax`

- Keys in `income.rs` (`account_years[].withholding`) and `dividends.rs`
  (`withholding` object).
- Vectors `income.json`, `dividends.json`, `stream.json` (embedded income
  fragment).
- Tests `target_income.rs`, `target_dividends.rs`, `session_selection.rs`.
- Docs excerpts. `attribution.buckets.tax` and ticker_map's
  `"Withholding Tax"` section key: unchanged.

### Step 4 — allocation `share` → `weight`

- Keys `snapshots[].classes[].share`, `snapshots[].currency_shares[].share`,
  `latest_by_account[].top_classes[].share` in `alloc.rs`,
  `allocation.json`, `target_allocation.rs`, docs. wash_sales untouched.

### Step 5 — `nav_total` → `nav`

- `alloc.rs`, `weights.rs`, `cash_coverage.rs` + their tests +
  `allocation.json`, `weights.json`, `cash_coverage.json` + docs.

### Step 6 — financing_legs `buckets[].usd` → `amount_usd`

- `financing_legs.rs`, `financing_legs.json` (+ `target_financing_legs.rs`
  if it pins `"usd"`), docs.

### Step 7 — flow_timing `twr.total` → `twr.cumulative_return`

- `flow_timing.rs`, `flow_timing.json` (+ test if pinned), docs.

### Step 8 — opening/closing NAV, one convention

- `nav_series.rs`: `starting_value`/`ending_value` →
  `opening_nav`/`closing_nav`; `twr.rs` + `xirr.rs`:
  `prior_total`/`current_total` → same names.
- Vectors `nav_series.json`, `twr.json`, `xirr.json`; tests
  `target_nav_series.rs`, `target_xirr.rs` (target_twr.rs pins no these
  keys — verify by grep at execution). `target_risk_series.rs`'s
  `files_without_ending_value_are_skipped` is a test fn name, not a pinned
  key — leave.
- Docs excerpts for nav-series/twr/xirr.

### Step 9 — cash_coverage `cash_base` → `cash_total`

- `cash_coverage.rs`, `cash_coverage.json`, `target_cash_coverage.rs`, docs.

### Step 10 — codify the naming rule + sweep

- Add a short "Field naming" section to `docs/src/extractors.md`: snake_case;
  ISO 8601 dates; ISO 4217 currency values; signed amounts (positive =
  received); `<measure>_usd` suffix for USD-normalized money; statement
  labels echo verbatim where they are traceability, never renamed;
  vendor/program brands never appear in output keys.
- Sweep gate (assert old names 0 hits, allowlist = fixtures, matcher
  strings, this plan file):
  `grep -rn 'syep_rate_pct\|"syep"\|ib_cost_price\|rel_diff_vs_ib\|"nav_total"\|"cash_base"\|prior_total\|current_total\|starting_value\|ending_value\|"withholding"\|"usd"\|"share"' crates tests docs/src`
  — remaining hits must be matcher code or prose that legitimately cites
  statement text.
- Rebuild docs (`scripts/docs.sh`); full gate battery once more; commit.

### Step 11 — release vehicle (separate go-ahead required)

Breaking change: bump workspace `0.2.0 → 0.3.0` (0.x breaking-minor policy).
Re-stage Java natives (`scripts/stage-java-natives.sh` — local `.so`s still
embed old keys; they are build inputs, not tracked) and publish per the
standing release flow only on explicit instruction (AGENTS: public API +
publish are ask-first).

## Exit criteria

- `cargo test --workspace` + `scripts/bindings-test.sh` green at every
  commit (vectors ARE the cross-binding contract; bindings pass untouched).
- Steps 1–9 each = exactly one commit with code + vectors + tests + docs.
- Step 10 sweep shows zero stale output names outside the allowlist.

## Results

Landed 2026-11-20 as commits (one per step, each fmt+clippy+test+c-smoke+
bindings-test green at its own HEAD):

1. syep → stock-loan (target/module/vector file/income key/bucket value/notes) — 9f228b1
2. ib_cost_price → statement_cost_price, rel_diff_vs_ib → rel_diff_vs_statement
3. withholding → withholding_tax
4. allocation share → weight (19 leaves); wash_sales share kept
5. nav_total → nav
6. financing-legs usd → amount_usd
7. flow-timing twr.total → twr.cumulative_return
8. starting/ending_value + prior/current_total → opening_nav/closing_nav
9. cash_coverage cash_base → cash_total
10. this section + sweep + naming rule codified in docs/src/extractors.md

Deviations: none from the rename table. Internal struct fields
(`prior_total`/`current_total` in twr/xirr) keep their names — only output
keys changed. `share()` helper in alloc.rs renamed to `weight()`.
Bindings shipped zero changes (verified by bindings-test at every step).
