# PLAN-field-standardization — units, signs, types, and one-name-one-concept

Fixes the output-vocabulary audit findings: two unit-in-name lies, one
mis-scoped key, one sign-reversed name, one brand key, magnitude/boolean/enum
type splits, and the synonym fragmentation across ~330 pinned output keys.
Each step is one commit carrying code + vectors + Rust tests + docs; gates
green at every commit. Same mechanics as PLAN-field-rename: output keys and
values change, statement INPUT text and matcher strings never do.

## Contract context (verified)

- Keys are pinned in `tests/vectors/*.json` and Rust `report.contains(...)`
  assertions; bindings run only `stream.json`/`stream_filter.json` and carry
  no field names — zero binding source changes in every step (verify by
  `git show --stat` per commit).
- Sites for the flagged keys: `flow_timing.rs:265` (`flow_pct_of_nav`),
  `flow_timing.rs:338` (`behavior_gap_pp_yr`), `subset_ledger.rs:252`
  (`subset_metrics`), `subset_calendar.rs:216` (`stats`),
  `nav_series.rs:239` (`day_pnl` — emitted for range-grain records too),
  `dividends.rs:212` + `stock_loan.rs:163,230` (`present` as
  `Value::Str("true"/"false")` while `Value::Bool` exists and is used by
  `family_detected`, `leverage`, `nav_series`, `weights`).
- Kebab enum values (complete set, `Value::Str` sweep): `nav-chain`,
  `net-key`, `bought-strength`, `bought-weakness`, `sold-strength`,
  `sold-weakness`, `symbol-column`, `description-prefix`; plus
  `family_detected.combine_reason` classified prose
  (e.g. `"securities + digital-asset accounts"`).
- Value math verified from vectors: `behavior_gap_pp_yr` 0.623786 =
  `mwr_xirr_annualized` 0.504705 − `twr.annualized` (−0.119081) — a decimal
  fraction mislabeled percentage points by 100x.
- `interest` nets magnitudes: `usd_paid` 253.75 positive with signed `net`
  −53.15; `income` posts the same concept signed-negative
  (`debit_interest` −30). Two conventions for one concept.
- `tests/fixtures/` never change. `docs/src/extractors.md` excerpts update in
  the same commit as the target they show.

## Decisions (final; implementation does not re-decide)

### Rationale-bearing renames

Notation: no output key contains a dot — category lives in the JSON structure
(`targets.<name>.<key>`), and only in the structure. The `Target` column names
the fragment; paths inside the other columns are locations within it (dots and
`[]` are notation, not key text). Renames change ONE key token; the key stays
in the same fragment, at the same location.

| # | Target | Location in fragment | Old key | New key | Rationale |
|---|---|---|---|---|---|
| 1 | `flow-timing` | top | `behavior_gap_pp_yr` | `behavior_gap_annualized` | value is a decimal fraction, not pp; name now matches its operands (`mwr_xirr_annualized`) |
| 2 | `twr`, `flow-timing` | `chain`, `twr` | `annualized` | `return_annualized` | bare "annualized" names no metric; suffix form unifies the family |
| 3 | `capital-base` | `bases[]` | `ann_return` / `ann_vol` | `return_annualized` / `volatility_annualized` | one affix for annualization; the `_annualized` suffix is the shipped majority (sharpe ×4 targets, volatility, xirr, mwr_xirr, gap = 7 vectors) vs the `ann_` prefix (2 keys, 1 vector); unifying on the suffix breaks the fewer consumers — external references are split, so internal majority decides |
| 4 | `capital-base` | `bases[]` | `cum_pct` | `cum_ratio` | decimal fraction, not percent; sibling `k` states the base |
| 5 | `roll-yield` | `rolls[]` | `gap_pct` / `cost_pct_of_nav` | `gap_ratio` / `cost_over_nav` | `_pct` reserved for the statement's percent figure (kept: `fee_rate_pct` verbatim echo) |
| 6 | `flow-timing` | `events[]` | `flow_pct_of_nav` | `flow_over_nav` | one affix for per-NAV exposure ratios: `_over_nav` |
| 7 | `subset-calendar` | `marks.roots[]` | `pct_of_nav` | `weight` | it is a position weight against the account NAV — the library word for that is `weight` |
| 8 | `nav-series` | `records[]` | `day_pnl` | `period_pnl` | key is emitted on range-grain (monthly) records too |
| 9 | `capital-base`, `subaccount-ledger`, `subset-ledger`, `subset-calendar` | `ratios`, metric-set objects | `max_drawdown` (dollars) | `max_drawdown_usd` | same key carried ratio (-0.1) in risk-series and dollars (-2010) here; `max_drawdown` now means ratio only, dollars take the `_usd` suffix |
| 10 | `subset-calendar`, `subset-ledger` | `calendar`, top | `stats`, `subset_metrics` | `metrics` | one name for the metric set |
| 11 | `interest` | buckets + top | `usd_received` / `usd_paid` | `received_usd` / `paid_usd`, **paid sign-flipped to negative** | one money rule: signed, positive = received (OFX); affix is a suffix; `net = received_usd + paid_usd` becomes an exact identity — new Rust test pins it |
| 12 | `interest` | top | `nav_anchor` | `nav_interest_component` | internal slang out of the public surface; names the `Change in NAV` `Interest` component it ties to |
| 13 | `income` | `accruals` | `dividend_tax` | `dividend_withholding` | one withholding concept per account, matching postings-side `withholding_tax` |
| 14 | `stock-loan` | `symbols[]` | `interest_paid` | `interest_paid_to_customer` | it is income received (+); bare "paid" reads as expense; the new name is the statement column verbatim |
| 15 | `dividends`, `stock-loan` | `withholding_tax`, top | `present` (string `"true"/"false"`) | `present`, **`Value::Bool`** | `Value::Bool` exists; a JSON string `"true"` is a type bug, not a style |
| 16 | `quality` | `checks[]` | `ok` / `bad` | `passed` / `failed` | they are counts; `ok` reads as a boolean |
| 17 | `quality` | `shares.open_rows_with_realized` | `artifacts` | `marker_like` | jargon; sibling `rows`/`share` kept (`share` = fraction, standing precedent) |
| 18 | `family-stated` | `families[]` | `twr_cells` | `twr_rate_rows` | "cells" is implementation shape; rows is the accounting unit |
| 19 | `trades` | top | `marker_closes` | `marker_close_rows` | same reason; row count, not "closes" |
| 20 | `idle-cash` | `latest_segments` | `paxos` | `digital_asset_cash` | brand name in output key violates the naming rule (SYEP→stock-loan precedent); vendor renamed the underlying program again in 2025 — the generic name survives |
| 21 | `xirr` | `records[]` | `twr_style` / `roi_style` / `roai_style` | `twr_approx` / `return_on_opening_capital` / `return_on_average_capital` | "-style" is coined; ROAI is the real term spelled out; `xirr` name itself stays (XIRR is the industry term) |

### Enum value style (closed-set values → snake_case)

`nav_chain`, `net_key`, `bought_strength`, `bought_weakness`,
`sold_strength`, `sold_weakness`, `symbol_column`, `description_prefix`;
`combine_reason` classified phrases to snake_case (`securities + digital-asset
accounts` → `securities_digital_asset_accounts`, full set enumerated at
execution from `family_detected.rs`). Statement-label echoes stay verbatim
(section titles, class labels, `"(Custom Consolidated)"`, `fee_rate_pct`
figures) — traceability contract, untouched.

### Kept on purpose

- `risk_series.max_drawdown` (ratio), `sharpe_annualized`,
  `volatility_annualized`, `recovery`, `profit_factor`, `coverage`
  (cash-coverage is standard credit vocabulary), `weight`, `residual`,
  `control`, `identity_exact`, `flagged_upper_bound`, `closes_censored`,
  `cash_in_numerator`, `same_day_share`, `wash_sales…share`, all
  `_usd`-suffix money, all ISO 8601/4217 usage, `week_of`, `run_rate_monthly`,
  `annualized_yield[_on_collateral]` (established terms).
- Casing needs no work: sweep found zero camelCase/PascalCase keys.

### Behavioral changes (value-level, flagged as such)

Only two: #11 (`paid_usd` sign flip; `net` unchanged) and #15
(string→boolean). Everything else is key spelling, or value spelling for the
closed enum set. `behavior_gap_annualized` value unchanged (the fix is the
name).

## Commit template (every step)

1. Vectors + code + Rust assertions + `docs/src/extractors.md` excerpt in one
   commit (RED-first: rename the vector, then the source).
2. Gates, all green, every commit:
   `cargo fmt --all --check` ·
   `cargo clippy --workspace --all-targets -- -D warnings` ·
   `cargo test --workspace` ·
   `bash scripts/c-smoke.sh` ·
   `bash scripts/bindings-test.sh`
3. `git show --stat` proves zero `bindings/` files in every step.
4. Commit: short subject, bullet body (AGENTS style).

## Steps

### Step 1 — codify the vocabulary rules (docs only)

Append to the Field naming section of `docs/src/extractors.md`: library ratios
are decimal fractions (`_ratio`); per-NAV exposure ratios take `_over_nav`;
position weights are `weight`; `max_drawdown` is a ratio, dollars are
`max_drawdown_usd`; `_pct`/`_pp` keys carry PERCENT scale (0.35 → 35.0) —
a fraction under a pct name is renamed to `_ratio`, never silently rescaled:
a renamed key fails loudly, a re-united value fails silently; `_pct` appears
on statement echoes only verbatim; annualization is the `_annualized` suffix
on a named metric (`sharpe_annualized`, `return_annualized`,
`volatility_annualized`, `xirr_annualized`) — the `ann_` prefix and bare
nounless `annualized` are retired, and `annualized_yield*` stays exempt
because "yield" is quoted as an annual rate: the word is part of the term,
not an affix pattern; money is always signed positive=received — no magnitude
columns;
booleans are JSON booleans, never strings; closed-set classifier values are
snake_case; statement-label echoes stay verbatim. Established metric terms
carry their term as-is (`calmar`, `win_rate`, `coverage`, `weight`,
`tax_efficiency`) — affixes apply only to compound descriptive keys.
No code, no vectors.

### Step 2 — ratio and annualization affixes

Keys 1–7: `flow_timing` (behavior_gap_annualized, flow_over_nav,
twr.return_annualized), `twr.chain.return_annualized`, `capital_base`
(return_annualized, volatility_annualized, cum_ratio),
`roll_yield` (gap_ratio, cost_over_nav),
`subset_calendar.marks…weight`. Vectors `flow_timing.json`, `twr.json`,
`capital_base.json`, `roll_yield.json`, `subset_calendar.json`; tests + docs.

### Step 3 — the dollar/day precision and the metrics object

Keys 8–11 (subset_calendar `metrics` only): `nav_series.period_pnl`;
`max_drawdown_usd` in `capital_base`, `subaccount_ledger`, `subset_ledger`,
`subset_calendar`; `stats`→`metrics`, `subset_metrics`→`metrics`;
`trades.marker_close_rows`. Vectors `nav_series.json`, `capital_base.json`,
`subaccount_ledger.json`, `subset_ledger.json`, `subset_calendar.json`,
`trades.json`.

### Step 4 — interest signs and income vocabulary

Keys 11–13: `interest` `received_usd`/`paid_usd` (paid negative at bucket and
top level; `net` value unchanged) + new identity test `net == received +
paid`; `nav_interest_component`; `income.accruals.dividend_withholding`.
Vectors `interest.json`, `income.json`, `stream.json` (embedded income
fragment — bindings re-pin WITHOUT source change; `stream.json` expect
strings updated in-repo).

### Step 5 — labels and types

Keys 14–19: `stock_loan.interest_paid_to_customer`, `present` as Bool
(`dividends`, `stock_loan`), `quality.passed/failed`, `quality…marker_like`,
`family_stated.twr_rate_rows`. Vectors `stock_loan.json`, `dividends.json`,
`quality.json`, `family_stated.json`.

### Step 6 — brand sweep and enum values

`paxos`→`digital_asset_cash` (+ note text); kebab→snake value sweep per the
Decision list; `combine_reason` phrase set enumerated from source and
converted. Vectors `idle_cash.json`, `twr.json` (`source`), `xirr.json`
(`flow_source`), `flow_timing.json` (`class`), `ticker_map.json`
(`carrier`), `family_detected.json` (+ `stream_filter.json` if it pins any —
verify by grep at execution).

### Step 7 — xirr style renames

Key 21: `twr_approx`, `return_on_opening_capital`,
`return_on_average_capital`. Vector `xirr.json`; docs.

### Step 8 — sweep, cross-plan sync, rebuild

Sweep gate (old names zero hits outside allowlist = fixtures, matcher strings,
both PLAN docs, the naming-rule prose that legitimately cites old names):
`grep -rn 'behavior_gap_pp_yr\|"ann_return"\|"ann_vol"\|"cum_pct"\|"gap_pct"\|pct_of_nav\|"day_pnl"\|subset_metrics\|"stats"\|usd_paid\|usd_received\|nav_anchor\|dividend_tax\|"interest_paid"\|"present":"true"\|"artifacts"\|twr_cells\|marker_closes\|"paxos"\|_style\|nav-chain\|net-key\|-strength\|-weakness\|symbol-column\|description-prefix\|"annualized":' crates tests docs/src`
(`"annualized":` catches the bare nounless key; `annualized_yield*` and
`*_annualized` are KEPT vocabulary and stay out of the pattern.)
Verify the vocabulary-precedence note in `docs/plan/PLAN-measure-knobs.md`
(already folded into its Decisions section — its tables use
`return_annualized`/`volatility_annualized`, `max_drawdown_usd` ledger
rendering, percent-scale `turnover_pct`, `var_amount` base-ccy dollars, Bool
types); correct it if it drifted.
`scripts/docs.sh` rebuild; full battery; commit.

## Release vehicle (separate go-ahead required)

Breaking output change at 0.x: workspace bump 0.2.0 → 0.3.0, re-stage Java
natives, publish per standing flow — on explicit instruction only (AGENTS).

## Interaction with PLAN-measure-knobs

This plan lands FIRST. If knobs already landed some step, its new vectors get
one extra rename commit at the head of the affected step here, and step 8's
cross-reference note is written as a correction instead of a preemption.

## Exit criteria

- Every step: full battery green; `git show --stat` shows zero `bindings/`
  paths; `stream.json`/`stream_filter.json` pass in all four suites with
  expect-strings updated in-repo.
- After step 4: `net == received_usd + paid_usd` holds exactly (new test),
  `nav_interest_component` residual check unchanged.
- Step 8 sweep: zero stale names outside the allowlist; every remaining hit
  justified (matcher code or prose citing statement text).
- One concept one name re-verified: the audit's fragmentation table rows
  (`weight`/`coverage`/`_over_nav`, `metrics`, `withholding*`) each resolve
  to a single vocabulary, with the two documented keeps.

## Results

Landed 2026-11-30, seven rename commits + this sweep commit, every gate
(fmt/clippy/test/c-smoke/bindings-test) green at every commit, zero
`bindings/` paths in every commit's `git show --stat`.

| Step | Commit | Verified |
|---|---|---|
| 1 | docs: codify units and affix vocabulary rules | docs-only, `extractors.md` +2 lines |
| 2 | rename: unify annualization and ratio affixes | 6 vectors re-pinned; `stream.json` untouched |
| 3 | rename: grain-honest pnl, drawdown units, one metrics name | `risk_series` ratio `max_drawdown` unchanged (pin still -0.1) |
| 4 | rename: signed money rule in interest and income | `net_equals_received_plus_paid` pins 200.6 + -253.75 = -53.15 exactly; `stream.json` income fragment re-pinned, bindings green with zero binding changes |
| 5 | fix: honest labels and JSON booleans in report values | `"present":true` Bool renders; quality counts renamed |
| 6 | rename: generic segment key and snake_case classifier values | brand out of key + note; kebab set zero-hit |
| 7 | rename: xirr approximations named | `xirr.json` re-pinned |
| 8 | this commit | sweep pattern zero hits outside allowlist; internal `twr_cells` struct field also renamed |

Deviations (recorded, not silent): `subset-ledger` `capital_bases` rows
emitted the same `ann_return`/`ann_vol`/`cum_pct` keys as `capital-base` —
renamed in step 2 together (one concept one name forces it);
`marker_close_rows`/`dividend_withholding` also appear in the six
`docs/src/languages/*` excerpts — updated in the same commits; the
`interest` reconciliation test fn renamed to match the new key.
Allowlist hits that legitimately keep old tokens: `tests/fixtures/*.csv`
statement text (`Paxos` column), matchers (`row.cell("Paxos")`), module-doc
prose naming statement columns, this plan doc.
One concept one name: `weight`, `metrics`, `_over_nav`, `dividend_withholding`
+ `withholding_tax`, `*_annualized` — each resolves to a single vocabulary.
Release vehicle (0.3.0 + publish): pending explicit go-ahead.
