# PLAN-measure-knobs — risk/performance measures with caller-declared scalars

Adds measure targets (equity-curve ratios, tail-risk, account economics) and a
parameter grammar so a caller can declare scalars like `rf=0.03` on a target
spec (`"risk-ratios?rf=0.03"`). Scalars are caller-declared constants, never
fetched: the library keeps no network, no data dependencies. Defaults reproduce
today's output byte-for-byte — every existing vector stays unchanged until the
one step that deliberately extends `stream.json`. Each step is one commit
carrying code + vector + tests + docs, gates green at every commit.

## Contract context (verified)

- `Session::open(&[&str])` (`src/session.rs:278`) maps each name through
  `target::build(name)` (`src/target.rs:129`); unknown names →
  `SessionError::UnknownTargets`, C message text starts
  `unknown targets: ` (asserted verbatim by `bindings/node/test/stream.test.js`
  — that prefix and list format must not change).
- All four bindings run only `stream.json` / `stream_filter.json` and pass the
  vector's `targets` array through as opaque strings
  (`bindings/python/test_stream.py`, `bindings/node/test/stream.test.js`,
  `bindings/go/stream_test.go`, `bindings/java/test/.../StatementKitTest.java`).
  Therefore new targets AND parameterized names cross the FFI with zero binding
  source changes — the C ABI already takes arbitrary NUL-terminated strings.
- Per-topic vectors (`tests/vectors/<topic>.json`) hold the expected fragment
  text and are pinned by the Rust `fixtures_match_vector` test in
  `crates/statementkit/tests/target_*.rs` (strip `{"files":N,"targets":{"<t>":`
  prefix, compare, minus trailing 2 chars). New targets follow this pattern.
- `target::build` keys the report fragment by `Target::name()` (base name), so
  two specs sharing a base name would collide as duplicate JSON keys — opens
  must reject duplicates (decision below).
- Curve ingest today lives in `risk_series.rs` (`Change in Combined NAV`
  `Ending Value` − `Deposits & Withdrawals` per file, grain via
  `dates::stated_period`, annual freq: 252 on day grain, else
  `365.25 / mean-calendar-gap`). Ledger series + population-sd metrics are
  duplicated across `capital_base.rs`, `subaccount_ledger.rs`,
  `subset_ledger.rs`, `subset_calendar.rs` — all four use population variance
  (÷n); `risk_series.rs` uses sample variance (÷n−1). This split is PRE-SERVED,
  not unified (decision below).
- `Trades` rows carry `Buy/Sell` (`tests/fixtures/activity_sample.csv`);
  `Cash Report` month-average basis precedent lives in `idle_cash.rs`.
- No third-party deps anywhere in this plan (AGENTS: std first). The inverse
  normal CDF is an Acklam rational approximation in `f64`, ~20 lines, tested
  against tabulated z values.
- Fixtures are synthetic only; money stays `Dec`, ratios stay `f64` rounded to
  6 decimals (existing `risk-series` note pattern).

## Decisions (one per row; implementation must not re-decide)

Vocabulary follows PLAN-field-standardization, which lands FIRST: annualized
metrics take the `_annualized` suffix (`ann_` prefixes retired),
`max_drawdown_usd` in ledger-family renderings, JSON booleans, snake_case
enum values, `_pct` keys carrying percent scale. `_cum` stays as the
cumulative abbreviation (empyrical `cum_returns` precedent). No key here
re-introduces a name the standardization retires.

### Parameter grammar

| Item | Decision |
|---|---|
| Spec form | `name` or `name?k=v&k=v`; keys lowercase snake_case, values bare finite decimals (`Dec::parse`, so `NaN`, percents, parens rejected); no URL-encoding; empty query / unknown key / bad value → `SessionError::BadSpec(spec)` with message naming spec and the target's accepted keys |
| Where parsed | `target.rs`: `Params` (ordered map, `take_f64(key, lo, hi)` + reject-unknown); registry `Factory = fn(&Params) -> Option<Box<dyn Target>>`; knobs validated inside each target's factory |
| Duplicate base | `Session::open` rejects two specs with the same base name (`BadSpec`, names both) |
| Echo | a parameterized fragment echoes the knob key (`"rf":0.03`); a fragment WITHOUT the key means default (rf=0). Default output byte-identical |
| C header | comment-only update on `***` doc block; no discriminant change |

### Knobs and limits

| Knob | Accepted on | Limits | Default |
|---|---|---|---|
| `rf` | `risk-ratios`, `tail-risk`, `xirr` | |rf| ≤ 0.5 (annual decimal) | 0 |
| `alpha` | `tail-risk` | 0.5 < α < 0.999; adds a level beside defaults {0.95, 0.99} | — |
| `horizon` | `tail-risk` | integer 1..252 days | 1 |
| `vol_target` | `capital-base` | 0 < v ≤ 1 | 0.15 |

Decision (2026-11-30): `rf` is OFFERED NOWHERE on the dollar-ledger targets
(`capital-base`, `subaccount-ledger`, `subset-ledger`, `subset-calendar`). An
annual decimal needs a capital base to become dollars, and these targets'
Sharpe is base-free by design (K cancels at rf=0, not otherwise); a dollar rf
would be a different knob with a different limit. rf applies only where the
series or the result is itself a decimal rate.

### Measure conventions — `risk-ratios` (curve returns r_i, n points, freq =
existing `annual_freq`, rf_pp = rf/freq; all ratios f64)

| Key | Convention (pinned) | Floor |
|---|---|---|
| `return_annualized` | (Π(1+r_i))^(freq/n) − 1, geometric | n≥2 |
| `volatility_annualized` | sample sd ÷(n−1) × √freq — the `risk-series` engine, reused verbatim | n≥2 |
| `sharpe_annualized` | (return_annualized − rf) / volatility_annualized | n≥2 |
| `sortino_annualized` | (return_annualized − rf) / (√(Σ min(r_i−rf_pp,0)²/(n−1)) × √freq) | ≥2 negative deviations |
| `omega` | Σ(r_i−rf_pp)⁺ / Σ(r_i−rf_pp)⁻ | denom > 0 |
| `calmar` | return_annualized / |maxDD|; null when return_annualized ≤ 0 or no DD | — |
| `sterling` | return_annualized / ((max_dd + mean_dd)/2); episodes peak→trough→recovery, open episode contributes trough depth | ≥1 episode |
| `burke` | return_annualized / √(Σ dd_i²/N_episodes) | ≥1 episode |
| `k_ratio` | return_annualized / (underwater_days / span_days), `dates::iso_to_days` | never-underwater → null |
| `ulcer_index` | √(mean((equity/running_peak − 1)²)) × √freq | n≥2 |
| `ulcer_performance_ratio` | (return_annualized − rf) / ulcer_index | >0 |
| `time_under_water` | points strictly below running peak ÷ (n−1) | n≥2 |
| `sharpe_std_error` | √freq × √((1 + 0.5·sp²)/(n−1)), sp = (mean r − rf_pp)/sample sd; note: iid assumption | n≥2 |
| `excess_return_cum` / `excess_return_annualized` | Π(1+r) − (1+rf)^years ; (Π(1+r))^(1/years) − (1+rf)^(1/years); years = n/freq | years > 0 |

Grain series never mix (per `risk-series`): one record per grain, as today.

### Measure conventions — `tail-risk` (excess returns x_i = r_i − rf_pp;
levels array keyed by α; dollars = ratio × final de-flowed equity, base ccy,
noted; q = type-7 linear-interpolated quantile)

| Key | Convention | Floor |
|---|---|---|
| `var_hist_ratio` | −q(α; x) | n≥20 |
| `cvar_hist_ratio` | −mean(x_i ≤ q(α; x)) | n≥20 |
| `var_norm_ratio` | −(mean(x) + z_α·sd_sample(x)) (μ-included, Jorion) | n≥2 |
| `var_cf_ratio` | −(mean(x) + sd·z_cf), z_cf = z + (z²−1)g1/6 + (z³−3z)g2/24 − (2z³−5z)g1²/36 | n≥30 |
| `var_amount` / `cvar_amount` | `var_hist_ratio`·equity_last, `cvar_hist_ratio`·equity_last; statement base currency — no suffix, `_usd` is reserved for rate-converted money | n≥20 |
| `skew` / `excess_kurtosis` | adjusted Fisher–Pearson g1, g2 | n≥3 / n≥4 |
| `tail_ratio` | fixed |q(0.95)| / |q(0.05)|, not α-driven | n≥20 |
| horizon | every ratio × √h; note "√h scaling assumes iid" | — |

Below-floor measures render `null` + note naming the floor and the point count
— a confident number from 12 monthly points is banned.

### Measure conventions — `economics` (per account-year; avg_nav = mean of
file Ending Values, min/max disclosed; ledger legs keyed as in `capital_base`)

| Key | Convention |
|---|---|
| `turnover_pct` | min(gross_buys, gross_sells) / avg_nav × 100 — PERCENT scale (35.0 = 35% turnover, the SEC-prospectus convention); gross = |Quantity×Trade Price| base-ccy Trades rows, non-USD counted+dropped |
| `cost_ratio` | (|commissions| + |borrow_fees|) / avg_nav |
| `income_yield` | gross_div / avg_nav, gross_div = Dividends postings − Withholding Tax (wwt negative) |
| `tax_efficiency` | 1 − |wwt|/gross_div; null when gross_div ≤ 0 |
| `effective_borrow_rate` | |debit interest| / avg negative Cash Report days; null when no negative day; note "Cash Report month-average basis" |
| `win_rate` | periods pnl > 0 ÷ periods pnl ≠ 0 (file-grain leg series) |
| `payoff_ratio` | mean(win pnl) / |mean(loss pnl)|; null without both sides |
| `expectancy` | mean(pnl) per period, base-ccy dollars (signed) |

### Preserved on purpose

- Sample-vs-population sd split (`risk-ratios`/`tail-risk` sample; ledger
  family population) — unifying it would move every shipped Sharpe vector; out
  of scope, recorded here so it is not re-litigated silently.
- `xirr` semantics, `twr` table-2-first, `risk-series` output: unchanged.
- Benchmark-series measures (beta, alpha, IR, TE, capture) stay out: a series
  is data, not a knob.

## Commit template (every step)

1. Code + new fixtures (synthetic) + vector + Rust tests in the same commit.
2. Docs in the same commit: `docs/src/extractors.md` quick-index row, target
   section with example excerpt from the vector, Field-naming compliance.
3. Gates, all green, every commit:
   `cargo fmt --all --check` ·
   `cargo clippy --workspace --all-targets -- -D warnings` ·
   `cargo test --workspace` ·
   `bash scripts/c-smoke.sh` ·
   `bash scripts/bindings-test.sh`
4. Commit: short subject, bullet body (AGENTS style).

## Steps

### Step 1 — parameter grammar (core plumbing)

- `src/target.rs`: `Params` type; spec split on `?`/`&`/`=`; registry
  `Factory` takes `&Params` and returns `Option` (None = bad knob); all 32
  existing factories accept empty Params and ignore the rest; `build` keeps the
  unknown-name path byte-identical (node asserts `unknown targets: `).
- `src/session.rs`: `SessionError::BadSpec(String)` variant + Display;
  `open` rejects duplicate base names.
- C header + `statementkit-c`: pass-through unchanged; doc-comment on
  `***` describing the grammar; `SK_INVALID` already covers it.
- Tests (`crates/statementkit/tests/session_params.rs` new): unknown key,
  bad value, NaN value, out-of-limit, duplicate base, `name?` empty query;
  `"income?rf=0.03"` errors naming income's accepted keys (none); full
  existing suite proves all 35 vectors byte-identical.
- Docs: short "Target parameters" section in `extractors.md` (+ C arch page
  one-liner). No vector changes.

### Step 2 — shared curve ingest (refactor, no output change)

- New `src/targets/curve.rs`: `Point`, per-file de-flowed grain point +
  sorted_dedup + annual_freq + volatility extracted from `risk_series.rs`
  (functions moved, not rewritten).
- `risk_series.rs` consumes it; `risk_series.json` pin must pass byte-identical
  (that is the refactor's whole gate).

### Step 3 — `risk-ratios` target

- New `src/targets/risk_ratios.rs` (registry `risk-ratios`): reads via
  `curve`, renders one record per grain with the Decision-table keys, `rf`
  echo when set, notes for floors/rounding.
- Fixtures: reuse `risk_d1..risk_d4` (sub-floor null regime) and add
  `curve_d01..curve_d28.csv` — 28 synthetic single-day files; equity path
  chosen so every pinned ratio is reproducible by a one-line check quoted in
  the commit message (4 + 28 = 32 day points, ≥ all floors).
- Vector `risk_ratios.json` (default rf=0) + `target_risk_ratios.rs`:
  dense vs sub-floor reports, rf knob shifts `sharpe` by exactly
  −rf/volatility_annualized (assert algebraically chosen values), malformed
  rf rejected.

### Step 4 — `tail-risk` target

- New `src/targets/tail_risk.rs`: type-7 quantile, Acklam `z(α)` + tabulated
  unit test (z(0.05) = −1.644854, z(0.99) = −2.326348, 6 dp), skew/kurt,
  CF expansion; levels array `[{alpha, var_hist_ratio, cvar_hist_ratio,
  var_norm_ratio, var_cf_ratio, var_amount, cvar_amount, ...}, …]` +
  `tail_ratio`, `horizon`, per-grain records.
- Fixtures: reuse step-3 curve files + `risk_m1` (range grain, below floors →
  nulls pinned). Vector `tail_risk.json`; `alpha=0.99` and `horizon=10`
  parameter tests; sub-floor nulls.

### Step 5 — shared ledger metrics (refactor, no output change)

- New `src/targets/metrics.rs`: period-pnl series sums (capital_base's leg
  rule moved once) + population-sd metrics struct (pnl, max_dd, sharpe(rf),
  recovery, profit_factor) reproducing all four call sites' arithmetic
  exactly, plus win_rate/payoff/expectancy fields for step 7 (rendered only
  where asked).
- Port `capital_base.rs`, `subaccount_ledger.rs`, `subset_ledger.rs`,
  `subset_calendar.rs` to it; all four vectors byte-identical = the gate.

### Step 6 — knobs on existing targets

- `?rf=` on the four ledger targets: NOT OFFERED — see the knob-table
  decision; the dollar mean admits no annual decimal deduction.
- `capital-base?vol_target=` replaces the 15% constant (output already echoes
  `vol_target`); `xirr?rf=` adds root `"rf"` + per-record
  `"excess_return_annualized"` = xirr_annualized − rf.
- Vectors unchanged (defaults); Rust parameterized tests per target assert the
  exact expected delta; docs sections updated.

### Step 7 — `economics` target

- New `src/targets/economics.rs`: per-account-year Decision-table keys;
  sections consumed: Trades (Buy/Sell, price×qty), Dividends, Withholding Tax,
  Interest (sign-classified, `income`-style description buckets for
  credit/debit), Borrow Fee Details, Cash Report, NAV Ending Values.
- Fixtures `econ_m1..econ_m3.csv` (3 synthetic monthlies incl. one negative
  cash day; a second account-year leg for the year-rollup); vector
  `economics.json`; `target_economics.rs`.

### Step 8 — cross-binding drill via stream.json

- Extend `tests/vectors/stream.json` `targets` with
  `risk-ratios?rf=0.04`, `tail-risk?alpha=0.99&horizon=10`, `economics`
  and `files` with the curve + econ fixtures. Plain-base variants are
  NOT added: step 1 rejects duplicate base names in one session, so the
  knobbed spec carries each base (knob marshaling is the point of the
  drill; default bytes are pinned by each target's own vector).
  income/trades expect fragments regenerated as dense slices from the
  combined report — the econ fixtures' dividends/interest/trades rows
  do move the income fragment, so the expect array is regenerated, not
  hand-edited.
- Gate is `scripts/bindings-test.sh` green with `git diff` proving ZERO binding
  source changes — that identity is the drill's point; record it in the commit
  message.

### Step 9 — sweep, rebuild, count

- `scripts/docs.sh` rebuild; extractors.md quick index says 35 targets; sweep
  `grep -rn "TODO\|FIXME" crates/statementkit/src` clean; one final full
  battery.

## Out of scope (this plan does not decide)

- Version bump, publish, Maven/PyPI re-stage (AGENTS: ask-first).
- sd-convention unification across targets.
- Any measure needing an external series or sub-statement-period sampling.

## Exit criteria

- 9 commits, each green on the full battery; steps 2 and 5 prove byte-identical
  vectors as the refactor gate.
- Default `***` output for every existing target byte-identical to
  the vectors as they stand at the knobs plan's start (the post-
  standardization baseline), except `stream.json`'s deliberate extension in
  step 8.
- Every knob-bearing fragment echoes its knob; every floor breach renders
  null with a naming note; no measure ever consumes a non-finite value.
- `git show --stat` on step 8 shows `tests/vectors/stream.json` only — no
  file under `bindings/` touched.

## Results

Landed as 10 commits (step 6 split when the ledger-`?rf=` decision arose),
each green on the full battery:

1. `9f57f25` knob grammar (Params, BadSpec, dup-base reject)
2. `8bfdd0f` shared curve ingest (risk_series.json byte-identical gate)
3. `a06a342` risk-ratios + rf knob (registry 32 -> 33)
4. `a323d14` tail-risk + alpha/horizon knobs (33 -> 34)
5. `465aabb` shared ledger metrics (all four ledger vectors byte-identical)
6. `7b3734f` xirr rf + capital-base vol_target knobs
   (`c71074f` plan decision: rf stays OFF the dollar-ledger targets — the
   dollar mean admits no annual decimal deduction)
7. `9efb299` economics target (34 -> 35)
8. `ceb74a8` cross-binding drill: stream.json extended to 32 files and
   knobbed specs; all four bindings green with zero binding source changes
   (go re-run with `-count=1` to defeat test caching over runtime reads)

Every knob-bearing fragment echoes its knob only when given; defaults stay
byte-identical to the pre-plan baseline vectors; floors render null with
naming notes. Docs rebuild clean (`scripts/docs.sh`, no warnings);
`grep TODO/FIXME crates/statementkit/src` empty; extractors.md ships 35.
