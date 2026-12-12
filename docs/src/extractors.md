# Extractors

The library ships 35 pluggable extractors: *targets*. A session opens over a selection of them and the report carries exactly one fragment per target, keyed by name:

```python
from statementkit import Session
with Session(["income", "trades"], tickers=["ABC"]) as s: ...
# report: {"files": N, "filter": {...}, "targets": {"income": {...}, "trades": {...}}, "meta": {...}}
```

`target_names()` lists the registry. With a ticker selection the report also carries a `filter` fragment; the money with no ticker to be selected by is visible in `ticker-map`.

**Ticker selection:** a selection matches the contract **root**, not the product: letters shared by a stock root and a futures root select both. Money with no root to select by (financing, funding transfers, every NAV/TWR number) carries no ticker and passes through to every target as the ticker-less residual; `ticker-map` reports which sections are selectable at all. The `filter` fragment carries the accounting: `selected_roots`, `every_other_root`, `ticker_less` and `grand_total` close exactly as a partition, `non_usd_rows_held_out` counts the dropped rows, and `unmatched_selection` names every selected root that matched no row. This is a typo guard: a misspelled root and an untraded root otherwise print the same zeros.

**Record account:** when a session spans accounts (its units name more than one scope token; for portfolio-analysis files the only scope token is the `Introduction` entity, see *Report meta*), records carry `account` as their first key: the producing unit's primary (statement) account, so a consolidated unit's records are stamped with the consolidated account, not a member. Covered: `nav-series`, `twr`, `attribution`, the portfolio-analysis targets `perf-summary`, `return-series`, `growth-series`, `risk-measures`, `holdings`, `concentration`, `window-performance`, `perf-attribution` (both `contributions` and `effects`), `contribution`, `benchmark-series` and `trade-summary`, and the statement-side `weights` and `leverage`. Two exceptions: `allocation-series` records merge months across the session and name no single account, and `account-rollup` rows already name their member account as first key. Single-account sessions omit the key entirely: the output is byte-identical. The per-record key sets are tabulated under [Merge keys](#merge-keys).

**Example convention:** every example below is an excerpt of the shared synthetic vector that pins the target (`tests/vectors/`), except `risk-series` which is the live report of the library over the daily fixtures. Account numbers are relabeled `UXXXXXXX` / `UYYYYYYY`; `"..."` marks an elided array tail. All figures are synthetic fixtures, never real statements.

**Statement frequency** names the activity-statement files each extractor is designed to read: Daily, Monthly, Annual, a combination, or any frequency (one point per fed file).

**Field naming:** output keys are `snake_case`. Dates are ISO 8601 (`2026-09-08`, months as `2026-03`); currency values are ISO 4217 codes. Money is signed, positive = received (the OFX convention). Amounts normalized to USD carry a `_usd` suffix (`value_usd`, `amount_usd`). Where a key or value echoes a label printed on the statement (a section name, an NAV component key, a class label), it passes through verbatim and is a traceability contract, not a library invention. Vendor and program brand names never appear in output keys or values.

**Units and affixes:** library ratios are decimal fractions and take `_ratio`; per-NAV exposure ratios take `_over_nav`; position weights are `weight`. `max_drawdown` is a ratio; dollar drawdowns take `_usd`. `_pct` and `_pp` keys carry PERCENT scale (0.35 → 35.0); a fraction under a percent name is renamed to `_ratio`, never silently rescaled: a renamed key fails loudly, a re-united value fails silently. `_pct` appears on statement echoes only, verbatim. Annualization is the `_annualized` suffix on a named metric (`sharpe_annualized`, `return_annualized`, `volatility_annualized`, `xirr_annualized`); the `ann_` prefix and a bare nounless `annualized` are retired, and `annualized_yield*` is exempt because "yield" is quoted as an annual rate; the word is part of the term, not an affix pattern. Money is always signed: paid amounts are negative, never unsigned magnitude columns. Booleans are JSON booleans, never strings. Closed-set classifier values are `snake_case`. Established metric terms carry their term as-is (`calmar`, `win_rate`, `coverage`, `weight`, `tax_efficiency`); affixes apply only to compound descriptive keys.

**Time fields:** every period-scoped record derives a `frequency` key from its own `period_from`/`period_to`, in SDMX `CL_FREQ` adjective forms: `daily` (same day), `monthly` / `quarterly` / `annual` (calendar-aligned: first day through last day of one month/quarter/year), `irregular` (any other span), `unknown` (no parseable period). The equity-curve targets (`risk-series`, `risk-ratios`, `tail-risk`) emit one record per frequency present in the fed files; frequencies never mix. A portfolio file has no NAV-change section: its curve chains the stated portfolio returns (`Time Period Benchmark Comparison`, `Introduction`-scoped portfolio column) at the file's cadence, from the file's first positive NAV anchor (`Key Statistics` `BeginningNAV`, else the first positive `NAV` cell of the allocation sections); TWR is already de-flowed, so deposits never re-enter the chain and the anchor only scales the equity display — ratio measures are anchor-independent. A file with neither section skips. Terms that stand for standardized concepts keep their shipped short names, aliased here once: `xirr` is the GIPS-2020 money-weighted return (MWR); `flows` is external cash flows; a snapshot-as-of date is `as_of` while `period_end` marks the end of an interval; count keys shipped before v0.5 (`months`, `periods`) keep their plural names and new counts are `n_*`; `*_profit` keys echo GAAP gain/loss wording but keep the shipped spelling.

```json
{"period_from": "2026-01-01", "period_to": "2026-01-31", "frequency": "monthly"}
{"period_from": "2026-09-08", "period_to": "2026-09-08", "frequency": "daily"}
{"period_from": "2026-01-15", "period_to": "2026-02-14", "frequency": "irregular"}
```

**Target parameters:** a target spec is `name` or `name?k=v&k=v`. Knobs are caller-declared scalar constants: bare finite decimals (`NaN`, percents, parentheses are rejected), never fetched data. Each target declares its accepted knob keys; an unknown key, a malformed value, an out-of-limit value, or an empty query fails `Session::open` naming the spec and the accepted keys. Two specs sharing a base name are rejected. A fragment echoes its knob value (`"rf": 0.03`) only when the knob was given; without knobs the output is the default.

## Report meta

Every report ends with a `meta` block. `files` carries one entry per fed unit, in feed order: `index` (a session is fed bytes and never sees file names, so units are numbered and callers zip their own name list), the unit's content `format` (`"ibkr-stmt-csv"` or `"ibkr-flex-xml"`, decided from the first content byte; null only if the unit saw no bytes), the unit's `accounts` — for activity-statement and Flex units: the Statement account columns, row-level `Account` cells and Account Information members, normalized to bare ids; for a portfolio-analysis unit: exactly one entry, the report entity stated by its own `Introduction` section, in its full printed spelling (member ids, benchmark labels and the word `Consolidated` printed inside portfolio sections are row data, never scope) — its ISO period bounds `from`/`to`, the XML `period` kind when stated, and `when_generated`. `accounts` is the union across all units. `sources` carries one entry per fed file (one `end_file`), in feed order: its `format`, `bytes` fed, `units` the file produced (one Flex XML may hold many), and the `sections`, `rows` and `bad_rows` totals, content-free facts a caller uses to identify the file it fed. A wall-clock feed time is never included: the report is a pure function of the fed bytes. A portfolio-analysis unit additionally carries `currency` (its ISO 4217 base currency as stated by the file's own `Introduction` section), keyed only when known, so units of other families render byte-identical entries. A portfolio-analysis unit additionally carries `frequency`: how often the report prints its series data, `"daily"` or `"monthly"`, read from the printed granularity of its time-series sections' `Date` column (bare-month cells like `202601`/`Jan 2026` make `"monthly"`, day-carrying cells make `"daily"`; keyed only when at least one series row was seen). It also carries `consolidated`: `true` for an entity report over several accounts and `false` for a single-account member report whose `Introduction` Account cell is a `U…` account id. Units of other families keep byte-identical entries. A session fed one activity-statement CSV and one Flex XML reporting two statement blocks ends with:

```json
"meta": {
  "files": [
    { "index": 0, "format": "ibkr-stmt-csv", "accounts": ["AAA0000001"],
      "from": "2026-09-08", "to": "2026-09-08", "period": null,
      "when_generated": "September 9, 2026, 06:12:33 EST" },
    { "index": 1, "format": "ibkr-flex-xml", "accounts": ["UXXXXXXX1"],
      "from": "2024-02-01", "to": "2024-02-29", "period": "MTD",
      "when_generated": "2025-01-05, 00:01:02" },
    { "index": 2, "format": "ibkr-flex-xml", "accounts": ["UXXXXXXX2"],
      "from": "2024-03-01", "to": "2024-03-15", "period": "CUSTOM",
      "when_generated": "2025-01-05, 00:01:02" }
  ],
  "accounts": ["AAA0000001", "UXXXXXXX1", "UXXXXXXX2"],
  "sources": [
    { "index": 0, "format": "ibkr-stmt-csv", "bytes": 1260, "units": 1,
      "sections": 4, "rows": 16, "bad_rows": 0 },
    { "index": 1, "format": "ibkr-flex-xml", "bytes": 2980, "units": 2,
      "sections": 8, "rows": 20, "bad_rows": 0 }
  ]
}
```

## Input families: statements and analysis exports

An **ACTIVITY STATEMENT** (CSV or Flex XML) describes ONE period per file: event rows plus that period's NAV snapshot; a PERIOD STAMP (`period_from`/`to`) binds every fact. A **PORTFOLIO-ANALYSIS EXPORT** (CSV) covers a whole analysis window in ONE file: TIME SERIES (returns, growth, and mix, printed at monthly or daily frequency and told apart by `meta.files[*].frequency`), AS-OF SNAPSHOTS (holdings, concentration) stamped `as_of`, and PERIOD ROLLUPS (trade summary, contribution) stamped by the file's analysis period. The output shape mirrors the input: series records are frequency-stamped, snapshot records carry `as_of`, rollups state their period once per fragment. Consumers choose by `meta.files[*].format`.

Detection is content-based, never file-name-based: a CSV unit that prints a `MetaInfo` row or an `Introduction` section is tagged `"ibkr-portfolio-csv"` in place of the generic `"ibkr-stmt-csv"`; both `meta.files[*].format` and `meta.sources[*].format` carry the refined tag.

`MetaInfo` rows are a third row type of the analysis family, section-scoped key/value pairs:

```text
Key Statistics,MetaInfo,Analysis Period,"January 1, 2026 - December 31, 2026"
Dividends,MetaInfo,As Of,"December 15, 2026"
```

The session harvests `Analysis Period` into the unit's period (so `meta.files[*].from`/`to` bound the analysis window) and `As Of` into `meta.files[*].to` when no period end is otherwise known; targets receive every pair through the `on_section_meta` hook, and the count appears in `FileSummary.meta_rows`. The `Introduction` section's first data row names the report entity (the family's statement account), its `BaseCurrency` (surfaced as `meta.files[*].currency`) and the analysis window.

Three analysis sections carry content identical to activity-statement sections and are projected onto them at section open (inputs rename, output names never change) so `xirr`, `interest` and `dividends` consume portfolio files with no duplicated logic:

| analysis section (raw) | projected to | column renames |
|---|---|---|
| `Deposits And Withdrawals` | `Deposits & Withdrawals` | `Date` → `Settle Date` |
| `Interest Details` | `Interest` | none (rows are already base-currency converted; no `Currency` column) |
| `Dividends` | `Dividends` (identity) | `PayDate` → `Pay Date`, `Ex-Date` → `Ex Date` |

Everything else keeps its raw title for the analysis-only targets (`perf-summary`, `holdings`, `return-series`, …). The isolation contract: feeding a portfolio file leaves every other target's fragment in its empty shape (event readers and the nav-series block reader see no rows they can read) while the three projected sections above flow normally; the deliberate cross-family readers are the nav-series point records and `twr`, which read the analysis series sections.

**Flex XML exports** feed the same shape: the feeder projects Flex elements into the CSV twin sections, so no target is Flex-aware. `EquitySummaryInBase` expands to `Net Asset Value` long rows (`Asset Class`/`Current Total`/`Report Date` per printed class column; Long/Short splits and accrual components stay internal; the weights closure check counts their gap against Total). `FIFOPerformanceSummaryInBase` rows arrive as `Realized & Unrealized Performance Summary`, `HardToBorrowDetails` as `Borrow Fee Details`, `CashReportCurrency` rows expand long into the `Cash Report` twin (per-currency row labels under `Currency Summary`; the owner ruling names the currency's own `endingCash` the primary cash figure, no synthesized cross-currency conversion), and each unit fires `Currency`, `Period`, and (plain single id only) `Account ID` statement meta. `StmtFunds` typed-cash lines route by `activityCode`: `DIV` → `Dividends`, `DINT`/`CINT` → `Interest` (paid vs received by amount sign), `DEP`/`WITH` → `Deposits & Withdrawals`; `BUY`/`SELL` Trade-MTM lines (a duplicate of the `Trades` section) and `ADJ`/`OFEE`/`PIL` lines (position MTM, FX translation, option-settlement cash, market-data subscriptions, payments in lieu; no activity-CSV twin) are not ingested; an unknown future code passes through as a wide `Statement of Funds` row, visible rather than silently dropped.

## Fields by report

What each input report yields, in one place: the extractors below list the
fragment keys each one emits, so a consumer can pick fields before reading
target prose. Every fragment also carries a `notes` array unless the row
shows its keys inline beside `records` (where the note keys are listed
as `frag:`). `notes` never changes the value keys. The lists are pinned
from the shipped vectors in `tests/vectors/`: exactly what the
library prints today, nothing more.

`notes` is an alarms channel, not documentation. A note prints only
what a consumer cannot re-derive from the payload: a cross-record
hazard (record sets that must never be summed or merged), a
double-count warning, a corpus-conditional gap, or a run-counted
anomaly. What a key name or the target's mechanics already imply (that
a level is derived rather than parsed, what scale a `_pct` prints on,
how a null is produced) is stated once in the target's section
below, never repeated in every report.

### Portfolio-analysis export CSV (`ibkr-portfolio-csv`)

One export covers a whole analysis window. These extractors read the
named sections; `xirr`, `interest` and `dividends` also read ordinary
activity statements (the section projections above).

Two frequencies, one shape. Each series record parses its own `Date`
cell, so a file's records come out per month or per business day,
never derived, always what the export printed:

| frequency | `meta.files[*].frequency` | series rows | `Date` formats |
|---|---|---|---|
| monthly | `"monthly"` | one per period | `202601`, `Jan 2026` |
| daily | `"daily"` | one per business day | `01/26/26` (statistics and benchmark sections), `20260126` (allocation and performance sections) |

A daily record has `period_from == period_to` and fragment
`frequency: "daily"`; a section that mixes monthly and daily date labels renders
`"irregular"`. `Key Statistics` columns differ by frequency: monthly
exports print `1Month`/`3Month` return columns, daily exports print
`5Day`/`10Day` ones; `perf-summary` keys each only when its section
header prints the column.

Where daily NAV lives: `nav-series` carries the NAV curve for both
families in one target. Activity files appear as `Change in NAV`
blocks, portfolio-analysis files as point records harvested from the
`Allocation by Asset Class` / `Allocation by Financial Instrument`
`NAV` column (one point per business day on daily exports).
`allocation-series` keeps the buckets and weights and no longer
echoes the row `NAV`; `Key Statistics` prints the window's
`BeginningNAV`/`EndingNAV` anchors (`perf-summary`'s
`opening_nav`/`closing_nav`).
Across families: activity-statement dailies give exact per-day NAV
anchors, activity monthlies month-end only, and the portfolio-analysis
export gives the full printed history. On the large majority of flow
days the same-day `Deposits & Withdrawals` rows close the NAV chain
identity; residuals are counted in notes, never adjusted.

Benchmark levels in `growth-series` are the relative curve on base
100 (`level = 100 + cumulative_percent`); anchoring to index points
is consumer-side arithmetic: `SPX_t = SPX_anchor × Π(1 + r_i/100)`
over the benchmark's printed per-period returns `r_i`. Worked example:
benchmark daily returns `+0.8`, `-0.35`, `+0.25` give levels `100.8`,
`100.4472`, `100.698318`; a verified benchmark close of 5000 at the
curve's base point (level 100) anchors the days to `5040.0`, `5022.36`
and `5034.92`.

| extractor | source section(s) | available fields (fragment keys) |
|---|---|---|
| `perf-summary` | Key Statistics | `period_from, period_to, opening_nav, closing_nav, return_cumulative_pct, return_1m_pct, return_3m_pct, best_return_pct, worst_return_pct, return_1m_period, return_3m_period, best_return_period, worst_return_period, return_5day_pct, return_5day_period, return_10day_pct, return_10day_period (the four only when daily exports print them), components.Mark-to-Market, components.Deposits & Withdrawals, components.Dividends, components.Interest, components.Commissions, components.Other, components.Change in NAV, identity_exact, frag: measure, frequency, notes` |
| `account-rollup` | Breakdown of Accounts; Introduction | `account, opening_nav, closing_nav, return_pct, deposits, withdrawals, dividends, interest, fees, flows_net, frag: entity, notes` |
| `return-series` | Time Period Benchmark Comparison | `period_from, period_to, return_pct, benchmarks, frag: frequency, notes` |
| `growth-series` | Cumulative Benchmark Comparison | `period_from, period_to, vami, benchmarks, frag: frequency, notes` |
| `risk-measures` | Risk Measures Benchmark Comparison | `measure, vami_end, benchmarks, frag: notes` |
| `allocation-series` | Allocation/Performance by Asset Class + Financial Instrument | `period_from, period_to, class, weights_pct.Equities, weights_pct.Fixed Income, weights_pct.Cash, returns_pct.Equities, returns_pct.Fixed Income, returns_pct.Cash, frag: frequency, notes` |
| `window-performance` | Allocation and Performance by Region / Sector | `dimension, name, window, pnl, return_pct, frag: notes` |
| `holdings` | Open Position Summary | `as_of, symbol, description, instrument, sector, currency, quantity, close_price, market_value, cost_basis, unrealized_pnl, fx_rate_to_base, frag: notes` |
| `concentration` | Concentration | `dimension, name, as_of, long_amount, long_pct, short_amount, short_pct, gross_amount, gross_pct, net_amount, net_pct, frag: notes` |
| `perf-attribution` | Performance Attribution vs. <label> | `benchmark, contributions[]{benchmark,sector,account_contribution_pct,benchmark_contribution_pct,difference_pct}, effects[]{benchmark,sector,allocation_effect_pct,selection_effect_pct,total_effect_pct}, notes` |
| `contribution` | Performance by Symbol; by Long Short | `symbol, description, instrument, sector, avg_weight_pct, return_pct, contribution_pct, unrealized_pnl, realized_pnl, still_open, frag: notes` |
| `trade-summary` | Trade Summary | `instrument, currency, symbol, description, sector, bought.quantity, bought.avg_price, bought.proceeds, bought.proceeds_base, sold.quantity, sold.avg_price, sold.proceeds, sold.proceeds_base, frag: notes` |
| `xirr` | Deposits And Withdrawals + NAV (projected) | `period, period_from, period_to, opening_nav, closing_nav, flows_net, flow_source, flows, pnl, xirr_period, xirr_annualized, twr_approx, return_on_opening_capital, return_on_average_capital, frag: notes` |
| `interest` | Interest Details (projected) | `rows, rate_dates, buckets[]{bucket,currency_group,rows,received_usd,paid_usd}, received_usd, paid_usd, net, nav_interest_component, residual, accrual_summary, notes` |
| `dividends` | Dividends (projected) | `calendar_view, net_by_pay_month[]{month,net}, trailing_12m, forward_same_quarter_prior_year, symbols[]{symbol,net,quoted_gross_rates}, postings, withholding_tax, notes` |

### Activity-statement CSV and Flex XML (`ibkr-stmt-csv`, `ibkr-flex-xml`)

Activity statements carry one period per file; every extractor below
reads the named statement sections from either encoding (a CSV export
and its Flex XML twin produce field-identical fragments).

| extractor | statement section(s) read | available fields (fragment keys) |
|---|---|---|
| `allocation` | Open Positions | `snapshots[]{account,period_end,nav,classes,currency_shares}, latest_by_account[]{account,period_end,nav,top_classes}, notes` |
| `attribution` | Cash Report, Change in NAV | `period, period_from, period_to, frequency, buckets.income, buckets.fees, buckets.tax, buckets.fx, buckets.flows, buckets.mtm, residual, frag: notes` |
| `basis-recon` | Trades, Open Positions | `compared, symbols[]{symbol,statement_cost_price,in_window_avg_fill,rel_diff_vs_statement}, notes` |
| `borrow-fees` | Cash Report, Interest | `blocks, block_control, posting_control_files, total, symbols[]{symbol,days,peak_shares,fee,fee_per_share_day,fee_pct_of_value_day}, notes` |
| `capital-base` | Trades, Open Positions | `legs[]{account,ratios,bases}, vol_target, notes` |
| `cash-books` | Cash Report, Forex Balances | `books[]{as_of,base_currency,cash_base_ccy,cash_all_ccy,forex_balances_usd,notes[]}` |
| `economics` | Change in NAV, Cash Report | `account, year, months, avg_nav, nav_min, nav_max, turnover_pct, cost_ratio, income_yield, tax_efficiency, effective_borrow_rate, win_rate, payoff_ratio, expectancy, non_usd_rows` |
| `family-detected` | all section titles | `detections[]{account,combined_marker,legs,master_name,account_type,nav_twin,account_column_sections,member_rows,combine_reason}, corpus, notes` |
| `family-stated` | all section titles | `families[]{account,marker,account_type,capabilities,members,files,nav_files,combined_nav_files,twr_rate_rows,tagged_rows,tagged_by_account,member_named_rows}, sections_scanned, margin_like_sections, notes` |
| `financing-legs` | Open Positions, Interest | `legs[]{account,buckets,non_usd_rows}, members_without_interest, notes` |
| `flow-timing` | Cash Report, Change in NAV | `window, twr, mwr_xirr_annualized, behavior_gap_annualized, flow_periods, events[]{period_from,period_to,flow_usd,flow_over_nav,prior_drift,next_drift,class}, dated_flows[]{date,amount_usd}, notes` |
| `fx-exposure` | Open Positions, FX Translation | `snapshots, months[]{month,days,net_over_nav_avg,gross_over_nav_avg,gross_over_nav_max,top_currencies}, other_fx_translations, notes` |
| `idle-cash` | Cash Report | `sweep_posted_rate, latest_segments, months[]{month,credit_interest,avg_cash,annualized_yield,cash_basis}, accrual_view[]{month,accrued,annualized_yield,days}, notes` |
| `income` | Dividends, Interest, Tax, Fees & Commissions, Trades, Cash Report, Change in NAV | `account_years[]{account,year,dividends,credit_interest,debit_interest,borrow_fees,stock_loan,insured_deposit,borrow_fee_rows,withholding_tax,commissions}, accruals, notes` |
| `leverage` | Open Positions, Change in NAV | `snapshots[]{period_end,nav,position_rows,position_sum,position_abs,cash_total,cash_in_numerator,gross_over_nav,net_over_nav,check_pos_plus_cash_minus_nav}, notes` |
| `nav-series` | Change in NAV; portfolio: Allocation by … `NAV` column | statement block: `period, period_from, period_to, frequency, opening_nav, closing_nav, period_pnl, components.Mark-to-Market, components.Interest, components.Dividends, components.Commissions, components.Withholding Tax, components.Change in Interest Accruals, components.Change in Dividend Accruals, components.Other FX Translations, components.Position Transfers, components.Deposits & Withdrawals, identity_exact`; portfolio point: `period_from, period_to, frequency, closing_nav, flows_net, identity_exact`, `frag: notes` |
| `quality` | Trades, Open Positions, Cash Report | `checks[]{check,passed,failed}, shares, borrow_detail_rows_by_file[]{file_seq,rows}, notes` |
| `realized-stlt` | Trades | `account_years[]{account,year,st_profit,st_loss,lt_profit,lt_loss,realized_total,unreal_st_profit,unreal_st_loss,unreal_lt_profit,unreal_lt_loss,symbol_rows}, notes` |
| `risk-ratios` | Change in NAV / stated returns | `burke, calmar, excess_return_annualized, excess_return_cum, frequency, from, k_ratio, notes, omega, points, return_annualized, sharpe_annualized, sharpe_std_error, sortino_annualized, sterling, time_under_water, to, ulcer_index, ulcer_performance_ratio, volatility_annualized` |
| `risk-series` | Change in NAV / stated returns | `volatility_annualized` |
| `roll-yield` | Trades (futures) | `rolls[]{flat_date,closing_fill,next_contract,close_price,open_price,quantity,multiplier,roll_cost,gap_ratio,gap_annualized,cost_over_nav}, unmatched_closes, total_roll_cost, notes` |
| `stock-loan` | Stock Loan Interest, Open Positions | `present, symbols[]{symbol,currency,interest_paid_to_customer,fee_earned,total_lending_income,annualized_yield_on_collateral}, loan_windows[]{symbol,start,value_date,collateral,fee_rate_pct,interest,fee}, control[]{currency,detail_cash_total,interest_postings_total,residual}, notes` |
| `subaccount-ledger` | Change in NAV, Cash Report (per account) | `legs[]{account,series,metrics,excluded_rows}, notes` |
| `subset-calendar` | Change in NAV (selected tickers) | `calendar, marks, non_usd_rows` |
| `subset-ledger` | Change in NAV, Trades (selected tickers) | `roots[]{root,realized,commissions,dividends,borrow_fee,total,metrics}, subset_periods[]{period_from,period_to,total}, metrics, capital_bases[]{kind,k,return_annualized,volatility_annualized,cum_ratio}, grand_total, non_usd_rows, unattributed_rows, notes` |
| `symbol-pnl` | Trades, Open Positions, Change in NAV | `snapshots, symbols[]{symbol,realized,delta_unrealized,dividends,borrow_fee,all_in}, total, notes` |
| `tail-risk` | Change in NAV / stated returns | `frequency, points, from, to, skew, excess_kurtosis, tail_ratio, levels[]{alpha,var_hist_ratio,cvar_hist_ratio,var_norm_ratio,var_cf_ratio,var_amount,cvar_amount}` |
| `ticker-map` | all ticker-bearing sections | `sections, vocabulary_symbols, notes` |
| `trades` | Trades | `blocks, fills, transfers, marker_close_rows, closes_matched, closes_censored, hold_seconds, hours[]{class,hour,fills}, realized_pnl, notes` |
| `twr` | Change in NAV, Cash Report, Time Period Benchmark Comparison | `period, period_from, period_to, frequency, opening_nav, closing_nav, twr_stated, fallback, source, frag: chain, notes` |
| `wash-sales` | Wash Sales, Trades | `symbols_flagged, loss_symbols, symbols[]{symbol,loss,flagged,share}, totals, notes` |
| `weights` | Open Positions | `snapshots[]{date,nav,classes,symbols,plain_rows,option_units,futures_overlay,closure,notes}, dated_snapshots, notes` |

## Quick index

| Target | Statements |
|---|---|
| [income](#income) | Monthly |
| [dividends](#dividends) | Monthly |
| [interest](#interest) | Daily+Monthly |
| [idle-cash](#idle-cash) | Monthly |
| [borrow-fees](#borrow-fees) | Monthly |
| [financing-legs](#financing-legs) | Monthly |
| [stock-loan](#stock-loan) | Annual |
| [economics](#economics) | Monthly |
| [allocation](#allocation) | Daily+Monthly |
| [weights](#weights) | Daily |
| [leverage](#leverage) | Any frequency (one point per file) |
| [fx-exposure](#fx-exposure) | Monthly |
| [cash-books](#cash-books) | Monthly |
| [symbol-pnl](#symbol-pnl) | Monthly |
| [nav-series](#nav-series) | Any frequency |
| [twr](#twr) | Any frequency (one point per file) |
| [xirr](#xirr) | Any frequency (one point per file) |
| [flow-timing](#flow-timing) | Monthly |
| [risk-series](#risk-series) | Daily+Monthly |
| [risk-ratios](#risk-ratios) | Daily+Monthly |
| [tail-risk](#tail-risk) | Daily+Monthly |
| [attribution](#attribution) | Any frequency |
| [capital-base](#capital-base) | Monthly |
| [realized-stlt](#realized-stlt) | Annual |
| [subaccount-ledger](#subaccount-ledger) | Any frequency (one point per file) |
| [subset-ledger](#subset-ledger) | Monthly |
| [subset-calendar](#subset-calendar) | Daily |
| [trades](#trades) | Monthly |
| [wash-sales](#wash-sales) | Monthly |
| [roll-yield](#roll-yield) | Monthly |
| [basis-recon](#basis-recon) | Monthly |
| [family-stated](#family-stated) | Monthly |
| [family-detected](#family-detected) | Any frequency |
| [ticker-map](#ticker-map) | Monthly |
| [quality](#quality) | Monthly |
| [perf-summary](#perf-summary) | Analysis export |
| [account-rollup](#account-rollup) | Analysis export |
| [return-series](#return-series) | Analysis export |
| [growth-series](#growth-series) | Analysis export |
| [risk-measures](#risk-measures) | Analysis export |
| [allocation-series](#allocation-series) | Analysis export |
| [holdings](#holdings) | Analysis export |
| [concentration](#concentration) | Analysis export |
| [window-performance](#window-performance) | Analysis export |
| [perf-attribution](#perf-attribution) | Analysis export |
| [contribution](#contribution) | Analysis export |
| [trade-summary](#trade-summary) | Analysis export |

## Merge keys

Every record that can differ per account or period carries its merge key **in-record**, so consumers can overlay sessions (or later uploads of the same scope) deterministically. The date key always ships; `account` is prepended only when the session spans accounts.

| target | record list | in-record keys |
|---|---|---|
| weights | `snapshots[]` | `date`, + `account` when spanning |
| leverage | `snapshots[]` | `period_end`, + `account` when spanning |
| cash-books | `books[]` | `as_of`, + `account` when spanning |
| nav-series, twr, attribution | `records[]` | `period_from`/`period_to`, + `account` when spanning |
| perf-summary, return-series, growth-series, window-performance | `records[]` | `period_from`/`period_to`, + `account` when spanning |
| holdings, concentration | `records[]` | `as_of`, + `account` when spanning |
| perf-attribution | `contributions[]`, `effects[]` | period keys as printed per entry, + `account` when spanning |
| contribution, trade-summary, risk-measures | `records[]` | + `account` when spanning (period named once at fragment level) |
| account-rollup | rows | member account already first key |
| allocation-series | months merged session-wide | no single-account key; not stamped |

## Portfolio analysis

Targets that read the portfolio-analysis export family (`meta.files[*].format` = `"ibkr-portfolio-csv"`). Feeding an activity statement to these renders the empty shape; feeding an analysis export leaves the statement targets in their empty shapes except for the three projected sections listed under [Input families](#input-families-statements-and-analysis-exports) and for `nav-series` and `twr`, which read the analysis series sections.

The export also prints sections that are deliberately **not parsed**: `Fee Summary` (a period fee roll-up whose per-account totals already arrive through [account-rollup](#account-rollup)'s fee columns; parsing the roll-up again would double-count), `Corporate Actions` (an event list with no period total of its own), `Notes` (disclosure prose, never machine-parsed), the ESG and theme score tables (vendor-proprietary scores with no standard names to map onto), and `Projected Income` (forward-looking estimates; this library reports printed, realized numbers only). None of these enter any fragment.

### perf-summary

The file-wide rollup of the `Key Statistics` section: opening and closing NAV, the file's stated return columns, and the period Change-in-NAV dollar block. The dollar components render under the generic component keys `nav-series` ships (`MTM` → `Mark-to-Market`, `Fees & Commissions` → `Commissions`, `ChangeInNAV` → `Change in NAV`), so one reader consumes both families' change-in-NAV blocks. The `Introduction.PerformanceMeasure` word (a TWR-class word, e.g. `TWR`) echoes once per fragment as `measure`, lowercased; `frequency` derives from the `Analysis Period` the file itself states. Return columns print at the statement's own scale and echo as `_pct`, no rescaling; the date columns beside them (`202612`, `202610 - 202612`) normalize to `YYYY-MM` / `YYYY-MM - YYYY-MM` period keys. `identity_exact` pins that the components sum to the stated `Change in NAV`; a non-numeric money cell renders `null`, drops that record's identity pin, and is counted in a note; it never enters arithmetic.

**Exports:** Analysis CSV; the vector feeds `pa_meta_m1.csv` and `pa_stats_m1.csv`, one `records` entry per file's `Key Statistics` row.

Example output:

```json
{
  "measure": "twr",
  "frequency": "annual",
  "records": [
    {
      "period_from": "2026-01-01",
      "period_to": "2026-12-31",
      "opening_nav": 1000000,
      "closing_nav": 1219200,
      "return_cumulative_pct": 17.5,
      "return_1m_pct": 2.5,
      "return_3m_pct": 7.25,
      "best_return_pct": 4.1,
      "worst_return_pct": -1.2,
      "return_1m_period": "2026-12",
      "return_3m_period": "2026-10 - 2026-12",
      "best_return_period": "2026-07",
      "worst_return_period": "2026-03",
      "components": {
        "Mark-to-Market": 125000,
        "Deposits & Withdrawals": 75000,
        "Dividends": 18000,
        "Interest": 4500,
        "Commissions": -3200,
        "Other": -100,
        "Change in NAV": 219200
      },
      "identity_exact": true
    },
    {
      "period_from": "2025-01-01",
      "...": "..."
    }
  ],
  "notes": [
    "non-numeric money cells rendered null: 1"
  ]
}
```

The second record above is the poisoned file: its `Mark-to-Market` cell printed `N/A`, so it renders `"Mark-to-Market": null`, carries no `identity_exact` key, and the count appears in `notes`.

### account-rollup

The per-account rollup of the `Breakdown of Accounts` section, one record per account row. Dollar columns echo the export **verbatim** (the export prints withdrawals and fees negative, and signs are never flipped) and `flows_net = deposits + withdrawals` is derived beside them. The entity named by the `Introduction` (the family's statement subject) renders once per fragment as `entity`; these records are the account-scoped view itself, so they carry no session `account` stamp. The vendor prints per-account `Beginning NAV` as `0` when the analysis window predates the account, which makes that account's `Return` percent absurd: the absurd value is echoed and the zero-opening rows counted in a note, never repaired; repairing is arithmetic on a missing base. `Total` subtotal rows never enter `records`, and the label never enters the meta account set either. Non-numeric money cells render `null` and are counted.

**Exports:** Analysis CSV; the vector feeds `pa_meta_m1.csv` and `pa_roll_m1.csv` (the second adds the zero-opening, closed-account and `Total`-row classes).

Example output:

```json
{
  "entity": "Acme Capital LLC",
  "records": [
    {
      "account": "AAA0000001",
      "opening_nav": 600000,
      "closing_nav": 700000,
      "return_pct": 12.5,
      "deposits": 100000,
      "withdrawals": 0,
      "dividends": 9000,
      "interest": 2000,
      "fees": -1500,
      "flows_net": 100000
    },
    {
      "account": "AAA0000002",
      "opening_nav": 0,
      "closing_nav": 150000,
      "return_pct": 1234567.89,
      "...": "..."
    }
  ],
  "notes": [
    "records with zero Beginning NAV: 1",
    "Total subtotal rows excluded: 1"
  ]
}
```

### return-series

Monthly portfolio and benchmark returns from the `Time Period Benchmark Comparison` section, one record per printed month row. The month label (`Jan 2026`) names the period (`period_from`/`period_to` are that month's calendar first and last day) and `return_pct` is the `Consolidated` column at the statement's own percent scale. Benchmark columns arrive as (name, return) pairs beside the portfolio number; the portfolio return is never blended into `benchmarks`. Benchmark name columns are stable per column in real exports; when a column's name drifts row-to-row the drifted rows are counted in a note and each row keeps its stated name; names are never coerced to one spelling.

**Exports:** Analysis CSV; the vector feeds `pa_series_m1.csv` (6 months, 3 benchmarks, one benchmark renaming mid-series).

Example output:

```json
{
  "frequency": "monthly",
  "records": [
    {
      "period_from": "2026-01-01",
      "period_to": "2026-01-31",
      "return_pct": 1.5,
      "benchmarks": [
        { "name": "ACME INDEX", "return_pct": 1.1 },
        { "name": "ACME BLENDED 60/40", "return_pct": 0.8 },
        { "name": "ACME GROWTH", "return_pct": 2.2 }
      ]
    },
    {
      "period_from": "2026-02-01",
      "period_to": "2026-02-28",
      "...": "..."
    }
  ],
  "notes": [
    "rows whose benchmark names differ from the column's first name: 3"
  ]
}
```

### benchmark-series

Daily benchmark and account percents from the `Cumulative Benchmark Comparison` section: benchmark columns print the CUMULATIVE return since file start, so `bench_return_pct` is the printed level's day difference (the first row prints its stated value); decimal throughout. The account side is never taken from that section's account column (sentinel-dominated in real exports): `account_return_pct` is the stated daily TWR percent from `Time Period Performance Statistics` on the same date, and where the account column prints a level it must chain from its prior printed level at that percent within the cell's own printed rounding — a disagreement nulls the account field with a counted note, as does a missing percent for a dated row; sentinel or blank account cells are expected and silent. An unparseable benchmark cell is an anomaly: null plus a counted note.

**Exports:** Analysis CSV (daily cadence); the vector feeds `pa_daily_m1.csv` (6 days, `SPX`, clean cross-validation — zero notes).

Example output:

```json
{
  "frequency": "daily",
  "records": [
    {
      "date": "2026-01-19",
      "benchmark": "SPX",
      "cum_return_pct": 0,
      "bench_return_pct": 0,
      "account_return_pct": 0.02
    },
    {
      "date": "2026-01-20",
      "benchmark": "SPX",
      "cum_return_pct": 0.8,
      "bench_return_pct": 0.8,
      "account_return_pct": 0.5
    },
    "..."
  ],
  "notes": []
}
```

### growth-series

Monthly index-level series from the `Cumulative Benchmark Comparison` section, one record per month row. That section prints cumulative-to-date **percent** per column (verified against the monthly section by recompute: chaining the monthly percents reproduces it), and this target renders levels on a base of 100 (the VAMI form, `level = 100 + cumulative_percent`) so the portfolio (`vami`) and every benchmark arrive as comparable index levels, never renormalized. Benchmark name columns behave exactly as in [return-series](#return-series): row-stated names, drift counted in a note.

**Exports:** Analysis CSV; the vector feeds the Cumulative section of `pa_series_m1.csv`.

Example output:

```json
{
  "frequency": "monthly",
  "records": [
    {
      "period_from": "2026-01-01",
      "period_to": "2026-01-31",
      "vami": 101.5,
      "benchmarks": [
        { "name": "ACME INDEX", "level": 101.1 },
        { "name": "ACME BLENDED 60/40", "level": 100.8 },
        { "name": "ACME GROWTH", "level": 102.2 }
      ]
    },
    {
      "period_from": "2026-02-01",
      "period_to": "2026-02-28",
      "vami": 101.1955,
      "...": "..."
    }
  ],
  "notes": [
    "rows whose benchmark names differ from the column's first name: 3"
  ]
}
```

### risk-measures

Risk statistics from the `Risk Measures Benchmark Comparison` section, one record per printed row, the account value beside its benchmark values. The section prints **two tables** under one title: the measure table (account pair included) and a relative table whose measures exist only against a benchmark: those records carry `"basis": "benchmark_relative"` and no account value. Each record's `measure` is the fixed output key for the printed label, and every benchmark entry carries the same key.

Two labels need an exact scale move, both confirmed by recompute against the export's own monthly returns: the vendor prints `Ending VAMI` on a **base of 1000** (`1030.43364572` for a +3.043364572% window) and it re-emerges as `vami_end` on the library's base 100, matching [growth-series](#growth-series); `Max Drawdown` prints as percent and enters the shipped ratio key `max_drawdown` (0.0175, same form as the statement-side drawdown). `Standard Deviation` printed exactly the monthly (not annualized) standard deviation, so it ships as `stdev_pct` rather than borrowing the annualized volatility key. `Sharpe Ratio` and `Sortino Ratio` could not be reproduced from the file's own return series at any annualization (the printed values even contradict its sign) so they echo verbatim under `sharpe_ratio`/`sortino_ratio` with a note, claiming no convention the file does not show.

Two printed forms are not plain numbers and keep their shape: `Positive Periods`/`Negative Periods` print `N (P)` and split into an `n_*` count plus the stated percent (count and percent keys side by side, account and benchmark alike); `Peak-To-Valley`/`Recovery` print `YYYYMMDD - YYYYMMDD` windows and normalize to `"YYYY-MM-DD - YYYY-MM-DD"` strings under `peak_to_valley_range`/`recovery_range`: an unrecovered window prints `N/A` and renders `null`, counted in a note. Unknown future labels echo under a lower-case slug and are named in a note, never dropped.

**Exports:** Analysis CSV; the vector feeds `pa_risk_m1.csv` (all 18 shipped labels plus one unknown label, one `N/A` recovery window).

Example output:

```json
{
  "records": [
    { "measure": "vami_end", "vami_end": 103.043364572, "benchmarks": ["..."] },
    { "measure": "max_drawdown", "max_drawdown": 0.0175, "benchmarks": ["..."] },
    {
      "measure": "positive_periods_pct",
      "n_positive_periods": 4,
      "positive_periods_pct": 66.666666667,
      "benchmarks": [
        { "name": "ACME INDEX", "n_positive_periods": 5, "positive_periods_pct": 83.333333333 },
        "..."
      ]
    },
    { "measure": "recovery_range", "recovery_range": null, "benchmarks": ["..."] },
    { "measure": "skewness", "skewness": 0.12, "benchmarks": ["..."] },
    {
      "measure": "correlation",
      "basis": "benchmark_relative",
      "benchmarks": [
        { "name": "ACME INDEX", "correlation": 0.95 },
        "..."
      ]
    }
  ],
  "notes": [
    "sharpe_ratio and sortino_ratio are echoed verbatim: they are not reproducible from the export's own return series at any annualization, so no annualization is claimed",
    "unmapped risk labels echoed under slugs: skewness",
    "rows with unparseable value cells: 1"
  ]
}
```

### allocation-series

Monthly bucket mix and bucket returns merged from the four `Allocation/Performance by Asset Class|Financial Instrument` sections: one record per class and month, `class` being `asset_class` or `instrument`. Bucket columns are data-driven from each section's header, and the two classes keep disjoint bucket sets. The Allocation sections print each bucket's **NAV amount** (the amounts sum to the row `NAV`, verified against real exports); the row `NAV` is read internally to derive `weights_pct` = `bucket_amount / row_nav × 100`, exact decimal, but is not emitted: the NAV history the row carries belongs to `nav-series`. Bucket amounts and returns echo the export. A month printed only in one of the paired sections still renders one record with the other side's keys null, so readers always see the same shape.

**Exports:** Analysis CSV; the vector feeds `pa_mix_m1.csv` (two classes, five months, disjoint buckets, one performance-only month, one `Total` footer row, one `N/A` cell).

Example output:

```json
{
  "frequency": "monthly",
  "records": [
    {
      "period_from": "2026-01-01",
      "period_to": "2026-01-31",
      "class": "asset_class",
      "nav": 1000000,
      "weights_pct": { "Equities": 60, "Fixed Income": 30, "Cash": 10 },
      "returns_pct": { "Equities": 1.2, "Fixed Income": -0.4, "Cash": 0.1 }
    },
    {
      "period_from": "2025-12-01",
      "period_to": "2025-12-31",
      "class": "instrument",
      "nav": null,
      "weights_pct": { "Stocks": null, "ETFs": null, "Treasury Bills": null },
      "returns_pct": { "Stocks": 0.5, "ETFs": 0.3, "Treasury Bills": 0.01 }
    },
    { "period_from": "2026-02-01", "period_to": "2026-02-28", "...": "..." }
  ],
  "notes": [
    "weights_pct is derived: bucket amount over the row NAV (the export prints bucket amounts, not percents)",
    "Total subtotal rows skipped: 1",
    "non-numeric cells rendered null: 1"
  ]
}
```

### holdings

Position snapshot from the `Open Position Summary` section, one record per position row, each stamped with the section's own `as_of` (the `As Of` meta date, normalized ISO). The export prints `Value` in the **position's own currency** (non-base rows equal `Quantity × ClosePrice`; base rows print `FXRateToBase` exactly 1.0), so `market_value` is derived: `Value × FXRateToBase`, exact decimal, the base-currency mark. Derivative rows print a vendor base valuation that already folds contract multipliers, and their rate (1.0) leaves it untouched. `quantity`, `close_price`, `cost_basis` and `unrealized_pnl` echo the printed cells (blanks render null, one bad cell per row is counted in a note); `cost_basis`/`unrealized_pnl` stay in the row currency by design; mixing them across currencies is a conversion decision, not this target's. Instrument subtotal rows print `Total` in the Date column and are excluded and counted.

**Exports:** Analysis CSV; the vector feeds `pa_hold_m1.csv` (USD, GBP and JPY rows, a futures row, an options row with blank quantity and `N/A` price, one `Total` subtotal row).

Example output:

```json
{
  "records": [
    {
      "as_of": "2026-03-31",
      "symbol": "ACME",
      "description": "Acme Stock A",
      "instrument": "Stocks",
      "sector": "Technology",
      "currency": "USD",
      "quantity": 100,
      "close_price": 250,
      "market_value": 25000,
      "cost_basis": 20000,
      "unrealized_pnl": 5000,
      "fx_rate_to_base": 1
    },
    {
      "as_of": "2026-03-31",
      "symbol": "ACME GB",
      "currency": "GBP",
      "quantity": 1000,
      "market_value": 12700,
      "fx_rate_to_base": 1.27,
      "...": "..."
    }
  ],
  "notes": [
    "market_value is derived: Value x FXRateToBase (the export prints Value in the position's own currency)",
    "Total subtotal rows excluded: 1",
    "rows with non-numeric cells: 1"
  ]
}
```

### concentration

Dimension exposure from the `Concentration` section, one record per row, every record stamped with the section's `As Of` date. The section prints an `Exposure` table (long/short/gross/net **amounts and percents**, split into `Parsed`/`Unparsed`) plus one weight table per dimension (`Asset Class`, `Sector`, `Region`, `Country`, `Financial Instrument` allocations; long and short weights, no amounts). All tables share one stable record shape: the eight `*_amount` / `*_pct` keys. The SubSection label maps through the fixed slug table (`Exposure`→`exposure`, `Asset Class Allocation`→`asset_class`, …); weight rows carry their two printed percents and **null** amounts; absent numbers are never rendered as zeros. `Total` subtotal rows (one per weight table) are excluded and counted; unknown future subsection labels slug through with a note, never dropped.

**Exports:** Analysis CSV; the vector feeds `pa_conc_m1.csv` (Exposure table, asset-class and sector weight tables, one `Total` row, one `N/A` weight, one unmapped subsection).

Example output:

```json
{
  "records": [
    {
      "dimension": "exposure",
      "name": "Parsed",
      "as_of": "2026-03-31",
      "long_amount": 900000,
      "long_pct": 90,
      "short_amount": -100000,
      "short_pct": -10,
      "gross_amount": 1000000,
      "gross_pct": 100,
      "net_amount": 800000,
      "net_pct": 80
    },
    {
      "dimension": "asset_class",
      "name": "Equities",
      "as_of": "2026-03-31",
      "long_amount": null,
      "long_pct": 55,
      "short_amount": null,
      "short_pct": 0,
      "gross_amount": null,
      "gross_pct": null,
      "net_amount": null,
      "net_pct": null
    }
  ],
  "notes": [
    "Total subtotal rows excluded: 1",
    "unmapped subsections echoed under slugs: clean_energy_themes",
    "rows with non-numeric cells: 1"
  ]
}
```

### window-performance

Region and sector window gains expanded long from the `Allocation and Performance by Region` and `... by Sector` sections: one record per (dimension, name, window) with `{dimension, name, window, pnl, return_pct}`. The Performance table's header is a repeating `<window> MTM` / `<window> %` pair pattern (a dollar period gain and its percent) and the pattern is **parsed**, not hardcoded per window, so a vendor window the library has never seen still expands (`1Year` slugs to `1y`, `3Year` to `3y`, anything else lower-cases). Each section also prints an Allocation table whose pairs are `<window> NAV` / `<window> %` (allocation levels and shares, not period gains) so those rows are skipped with a counted note rather than being squeezed into `pnl`, which would misprint a level as a gain. `Total` rows are excluded and counted.

**Exports:** Analysis CSV; the vector feeds `pa_window_m1.csv` (region section with both tables, sector section with the performance table only, one `Total` row, one `N/A` window pair).

Example output:

```json
{
  "records": [
    { "dimension": "region", "name": "Europe", "window": "mtd", "pnl": 2000, "return_pct": 0.33 },
    { "dimension": "region", "name": "Europe", "window": "qtd", "pnl": 5000, "return_pct": 0.84 },
    { "dimension": "region", "name": "Europe", "window": "3y", "pnl": null, "return_pct": null },
    { "dimension": "sector", "name": "Financials", "window": "mtd", "pnl": 1500, "return_pct": 0.5 },
    { "dimension": "region", "name": "Asia", "window": "1y", "pnl": -8000, "return_pct": -2.5 }
  ],
  "notes": [
    "Total subtotal rows excluded: 1",
    "allocation-table rows skipped (NAV/share levels, not period gains): 4",
    "rows with non-numeric cells: 1"
  ]
}
```

### perf-attribution

Brinson attribution against a named benchmark, from the `Performance Attribution vs. <benchmark>` sections. The benchmark label is embedded in the section title: the section is matched by the `Performance Attribution vs. ` **prefix** and the label ships as record data (`benchmark`), never as an object key, so vectors stay name-stable for any benchmark. The section prints two SubSection table shapes, selected by the `SubSection` cell: `Contribution To Return` (`AccountContributionToReturn` / `BM_ContributionToReturn` / `ContributionToReturnDifference`) expands to `{benchmark, sector, account_contribution_pct, benchmark_contribution_pct, difference_pct}`, and `Attribution Effect` (`Allocation` [`Interaction`] `Selection` `Total`) expands to `{benchmark, sector, allocation_effect_pct, [interaction_effect_pct,] selection_effect_pct, total_effect_pct}`; the interaction key appears **only** for benchmarks whose export prints that column. Columns are resolved by header name, the percent-point cells echo verbatim under `_pct` keys, and `Total` sector rows are excluded and counted. When several benchmarks are attributed in one file every record carries its own `benchmark` and the fragment-level `benchmark` shows the first label (noted).

**Exports:** Analysis CSV; the vector feeds `pa_attrib_m1.csv` (both SubSections vs one benchmark, `Total` rows, an `N/A` effect cell, and a second benchmark whose effects add the `Interaction` column).

Example output:

```json
{
  "benchmark": "ACME INDEX",
  "contributions": [
    { "benchmark": "ACME INDEX", "sector": "Financials", "account_contribution_pct": 1.2, "benchmark_contribution_pct": 0.8, "difference_pct": 0.4 }
  ],
  "effects": [
    { "benchmark": "ACME INDEX", "sector": "Financials", "allocation_effect_pct": 0.3, "selection_effect_pct": 0.9, "total_effect_pct": 1.2 },
    { "benchmark": "ACME INDEX", "sector": "Energy", "allocation_effect_pct": -0.2, "selection_effect_pct": null, "total_effect_pct": null },
    { "benchmark": "ACME BLENDED 60/40", "sector": "Financials", "allocation_effect_pct": 0.2, "interaction_effect_pct": 0.1, "selection_effect_pct": 0.9, "total_effect_pct": 1.2 }
  ],
  "notes": [
    "attribution sections vs 2 benchmarks; every record carries its benchmark",
    "Total subtotal rows excluded: 2",
    "rows with non-numeric cells: 1"
  ]
}
```

### contribution

Per-security contribution roll-ups from the `Performance by Symbol` and `Performance by Long Short` sections: one record per security: `{symbol, description, instrument, sector, [side,] avg_weight_pct, return_pct, contribution_pct, unrealized_pnl, realized_pnl, still_open}`. The Long/Short table leads with a `Long/Short` column that becomes `side`; symbol rows carry no side key at all. `Open` prints `Yes`/`No` and maps to the boolean `still_open`; anything else the vendor prints there (blank, `-`) renders `null`. The vendor guard-cells the Return column (`< -1,234.56` / `> 100.0` markers that bound a value instead of stating it) and those render `null` and are counted, never truncated into a number. `Total` and `Total <group>` subtotal rows (which print group P&L sums that would double any sum of securities) are excluded and counted.

**Exports:** Analysis CSV; the vector feeds `pa_contrib_m1.csv` (both tables, a `< -12.00` guard-cell, blank P&L cells, a `-` Open cell, `Total` and `Total <group>` rows).

Example output:

```json
{
  "records": [
    { "symbol": "ACME", "description": "Acme Manufacturing Corp", "instrument": "Stocks", "sector": "Financials", "avg_weight_pct": 2.5, "return_pct": 4, "contribution_pct": 0.1, "unrealized_pnl": 1250, "realized_pnl": 300, "still_open": true },
    { "symbol": "ACMF", "description": "Acme Futures Position", "instrument": "Futures", "sector": "Energy", "avg_weight_pct": 0.5, "return_pct": null, "contribution_pct": -0.06, "unrealized_pnl": null, "realized_pnl": null, "still_open": null },
    { "symbol": "ACMS", "description": "Acme Short Basket", "instrument": "Futures", "sector": "Energy", "side": "Short", "avg_weight_pct": 0.4, "return_pct": -1, "contribution_pct": -0.004, "unrealized_pnl": -90, "realized_pnl": 0, "still_open": false }
  ],
  "notes": [
    "Total subtotal rows excluded: 4",
    "rows with non-numeric cells: 1"
  ]
}
```

### trade-summary

The period buy/sell roll-up of the `Trade Summary` section: one record per (instrument, currency, symbol), keys `{instrument, currency, symbol, description, sector, bought: {quantity, avg_price, proceeds, proceeds_base}, sold: {…}}`. This is **not** [trades](#trades): `trades` reads per-event rows with dates from activity statements, while this section prints one aggregated row per security for the whole analysis window; there are no dates to emit. The eight numeric columns split into the two nested sides by their `Bought` / `Sold` suffixes, and `… in Base` is the export's own base-currency proceeds column: it **echoes the printed cell, never a recomputed conversion** (the export's FX rate is not part of this section). Proceeds signs echo as printed (buys negative, sells positive); a zero side stays printed as zeros. Non-numeric cells (the export's `N/A` average price on a sold-only futures row) render null and are counted.

**Exports:** Analysis CSV; the vector feeds `pa_tsum_m1.csv` (both-side stock row, GBP row with differing base proceeds, sold-only futures with `N/A` price, JPY row).

Example output:

```json
{
  "records": [
    {
      "instrument": "Stocks", "currency": "USD", "symbol": "ACME",
      "description": "Acme Manufacturing Corp", "sector": "Financials",
      "bought": { "quantity": 1000, "avg_price": 25, "proceeds": -25000, "proceeds_base": -25000 },
      "sold": { "quantity": 400, "avg_price": 26.5, "proceeds": 10600, "proceeds_base": 10600 }
    },
    {
      "instrument": "Futures", "currency": "USD", "symbol": "ACMF",
      "description": "Acme Crude Futures", "sector": "Energy",
      "bought": { "quantity": 0, "avg_price": 0, "proceeds": 0, "proceeds_base": 0 },
      "sold": { "quantity": -3, "avg_price": null, "proceeds": 56000, "proceeds_base": 56000 }
    }
  ],
  "notes": [
    "rows with non-numeric cells: 1"
  ]
}
```

## Income and financing

### income

Builds an income statement by posting, per account-year, from IB's posted USD rows: dividends, withholding tax, interest split by description (credit, debit, borrow fees, stock loan, insured deposit), trade commissions, and borrow-fee row counts. The accrual records (Change in Dividend Accruals, Interest Accruals) are reported beside the postings and labeled, never merged; yield-on-cost is deliberately not computed. Stock-loan interest and fee are collected wherever they post (by description, not by section) and yield-on-cost is absent because dividends flow over the period while Cost Basis is one snapshot date.

**Statements:** Monthly; Vector feeds the single monthly file income_m1.csv; postings roll up to account-year books.

IB's summary rows printed inside detail sections (`Total`, `Total in USD`, `Total Interest in USD`, `Starting/Ending … in USD` — marker in the label column, every attribution cell empty, exact-equality vocabulary) never enter sums in `income`, `dividends` or `financing-legs`; a section that prints only summary rows yields a counted note instead of a silent zero. `interest` drops them by its own grammar: a footer row carries no parseable `Date`.

Example output:

```json
{
  "account_years": [
    {
      "account": "UXXXXXXX",
      "year": "2026",
      "dividends": 60,
      "credit_interest": 12,
      "debit_interest": -30,
      "borrow_fees": -4,
      "stock_loan": 14,
      "insured_deposit": 7,
      "borrow_fee_rows": 1,
      "withholding_tax": -4,
      "commissions": -5
    },
    {
      "account": "UYYYYYYY",
      "year": "2025",
      "dividends": 11,
      "...": "..."
    }
  ],
  "accruals": {
    "dividend_gross": 100,
    "dividend_withholding": -10,
    "dividend_net": 90,
    "interest_accrued_paid": -1,
    "interest_accrued_received": 2
  }
}
```

### dividends

Dividend calendar and income run-rate: accruals keyed by Pay Date — the calendar is the accrual view and labels itself (`accrual (pay date)`); posted Dividends joined back by pay month, postings matching no accrual counted only (`unmatched_by_pay_month`), accrual months with no posted cash surfaced as `accrual_only_net`. Run-rate is net by pay month over trailing 12 months ÷ 12; forward is the same quarter last year, not the mean; IB's Gross Rate is quoted, never recomputed.

**Statements:** Monthly; Vector from dividends_m1.csv; pay-month buckets and the trailing-12m window are monthly frequency by construction.

Example output:

```json
{
  "calendar_view": "accrual (pay date)",
  "net_by_pay_month": [
    {
      "month": "2025-03",
      "net": 400
    },
    {
      "month": "2025-04",
      "net": 400
    },
    "..."
  ],
  "trailing_12m": {
    "months": 2,
    "net": 3060,
    "run_rate_monthly": 255
  },
  "forward_same_quarter_prior_year": {
    "quarter": "Q2 2025",
    "net": 400
  },
  "withholding_tax": {
    "present": true,
    "amount": -540
  }
}
```

### interest

Splits interest paid vs received in USD from `Interest` rows, classified by amount sign (never by label; linked-account memos flip sign), converted at statement-date rates taken only from the fed files' Base Currency Exchange Rate tables. Rows are deduplicated across files by (currency, date, description, amount) because dailies and monthlies overlap, and the split is reconciled against the USD net anchor with the residual reported, not absorbed.

**Statements:** Daily+Monthly; Vector feeds interest_d1.csv + interest_m1.csv; rows dedupe across the daily/monthly overlap (1 duplicate dropped).

Example output:

```json
{
  "rows": 8,
  "rate_dates": 1,
  "buckets": [
    {
      "bucket": "credit",
      "currency_group": "base",
      "rows": 3,
      "received_usd": 170,
      "paid_usd": -200
    },
    {
      "bucket": "credit",
      "currency_group": "forex",
      "rows": 1,
      "received_usd": 30.6,
      "paid_usd": 0
    },
    "..."
  ],
  "received_usd": 200.6,
  "paid_usd": -253.75,
  "net": -53.15,
  "nav_interest_component": 61.9,
  "residual": -115.05
}
```

### idle-cash

Answers what uninvested cash actually earns, kept in three honest views never averaged together: the sweep program's own posted rate per bank, the realized view (monthly Credit Interest postings divided by average Cash Report balance, annualized), and the accrual view (Interest Accruals accrued over cash; the accrual block's balance is a running ledger sum, and the cash balance is its denominator). Cash segments (securities / futures / Paxos) are reported separately because they earn different rates.

**Statements:** Monthly; Vector feeds monthly idle_cash_m1.csv + idle_cash_m2.csv; realized view is monthly postings over month-average cash.

Example output:

```json
{
  "sweep_posted_rate": {
    "rows": 2,
    "banks": [
      "BARBUS",
      "BEASUS"
    ],
    "min": 0.0338,
    "median": 0.03865,
    "max": 0.0435
  },
  "latest_segments": {
    "cash_total": 1200000,
    "securities": 1200000,
    "futures": 0,
    "digital_asset_cash": 0
  },
  "months": [
    {
      "month": "2026-03",
      "credit_interest": 4000,
      "avg_cash": 1200000,
      "annualized_yield": 0.039247,
      "cash_basis": "month-end approx"
    }
  ],
  "accrual_view": [
    {
      "month": "2026-03",
      "accrued": 4000,
      "annualized_yield": 0.040556,
      "days": 30
    }
  ]
}
```

### borrow-fees

Fee economics for a short book from Borrow Fee Details: per-symbol fee/share-day and fee/%-of-value-day, kept as its own line because the statement's per-symbol P&L is gross of borrow cost. Block totals are tied against their detail sums and annual Interest postings as control totals; the two sources are never added together. `fee_per_share_day` and `fee_pct_of_value_day` are blended ratios over the window (total fee over share-days / value-days), not per-day rates; the export's printed `Fee Rate (%)` column is a percent form and is never parsed.

**Statements:** Monthly; Vector = borrow_m1/borrow_m2 monthlies + borrow_a1 annual (partial extract controlled by Interest postings); fee detail lives at monthly and annual frequencies.

Example output:

```json
{
  "blocks": 3,
  "block_control": {
    "checked": 3,
    "exact_ties": 3,
    "mismatched": 0,
    "worst_rel_diff": 0
  },
  "total": {
    "fee": 23.7,
    "symbol_days": 6,
    "symbols": 4
  },
  "symbols": [
    {
      "symbol": "SHORT1",
      "days": 3,
      "peak_shares": 1200,
      "fee": 22.2,
      "fee_per_share_day": 0.006938,
      "fee_pct_of_value_day": 0.000347
    },
    "..."
  ]
}
```

### financing-legs

Buckets `Interest` rows by attributed account and description keyword (stock loan, credit, debit, other) over base-currency rows, showing that financing is stated on the funded leg: description decides the bucket, not sign. Members carrying no interest rows at all are flagged: a zero-funded sub trading on family margin books no funding cost, overstating its raw dollar ledger. The corrective charge a family debit rate would imply (average negative balance x family rate) is not computed: interest rows carry amounts, not rates.

**Statements:** Monthly; Vector feeds the two monthly files fin_m1.csv + fin_m2.csv.

Example output:

```json
{
  "legs": [
    {
      "account": "UXXXXXXX",
      "buckets": [
        {
          "bucket": "stock_loan",
          "rows": 1,
          "amount_usd": 120
        },
        {
          "bucket": "credit",
          "rows": 1,
          "amount_usd": 500
        },
        {
          "bucket": "debit",
          "rows": 2,
          "amount_usd": -650
        },
        {
          "bucket": "other",
          "rows": 1,
          "amount_usd": -30
        }
      ],
      "non_usd_rows": 1
    }
  ],
  "members_without_interest": [
    "UZZZZZZZ"
  ]
}
```

### stock-loan

Extracts the stock-lending ledger: per symbol and currency, Interest Paid to Customer + SYEP Fee Earned summed only under the labeled total_lending_income, plus loan collateral windows and a held-day-weighted annualized yield on collateral. The annual Interest section's stock-loan bucket is compared as a control total only, never added to the detail rows. No annual file in this corpus carries a loan termination record (a closed loan shows only through its fee windows) and no monthly lending series is built, because the Interest rows' text buckets carry no symbol.

**Statements:** Annual; Module doc: annual files only; the fixture's Period is January 1 - December 31, 2026 (annual content).

Example output:

```json
{
  "present": true,
  "symbols": [
    {
      "symbol": "XYZ",
      "currency": "USD",
      "interest_paid_to_customer": 328.77,
      "fee_earned": 41.1,
      "total_lending_income": 369.87,
      "annualized_yield_on_collateral": 0.045001
    }
  ],
  "loan_windows": [
    {
      "symbol": "XYZ",
      "start": "2026-04-01",
      "value_date": "2026-05-01",
      "collateral": 100000,
      "fee_rate_pct": "0.50",
      "interest": 328.77,
      "fee": 41.1
    }
  ],
  "control": [
    {
      "currency": "USD",
      "detail_cash_total": 369.87,
      "interest_postings_total": 369.87,
      "residual": 0
    }
  ]
}
```

### economics

Extracts the decision-table activity keys per account-year: one record per (leg, year), the leg keyed as in [capital-base](#capital-base). `avg_nav` is the mean of the file `Ending Value` NAVs in the group (month-average; min/max disclosed). `turnover_pct` = min(gross buys, gross sells) / avg_nav x 100 on PERCENT scale (the SEC-prospectus convention; gross is |Quantity x Trade Price| on base-ccy Trades rows). `cost_ratio` = (|commissions| + |borrow fees|) / avg_nav. `income_yield` = gross_div / avg_nav with gross_div = Dividends − Withholding Tax, so `tax_efficiency` = 1 − |wwt| / gross_div reads on the gross basis. `effective_borrow_rate` = |debit interest| / mean negative Cash Report balance, null without a negative day; it reads over the statement year because the Cash Report carries month-average balances, not daily ones. `win_rate`/`payoff_ratio`/`expectancy` run on the file-level ledger series (realized + carry). Sign classification, never description wording; foreign-currency rows are counted in `non_usd_rows` and dropped, never mixed.

**Statements:** Monthly; one record per account-year rolled across the monthlies.

Example output:

```json
{
  "records": [
    {
      "account": "AAA0000001",
      "year": "2026",
      "months": 2,
      "avg_nav": 1035000,
      "nav_min": 1010000,
      "nav_max": 1060000,
      "turnover_pct": 4.202899,
      "cost_ratio": 0.000243,
      "income_yield": 0.00058,
      "tax_efficiency": 0.833333,
      "effective_borrow_rate": 0.022,
      "win_rate": 0.5,
      "payoff_ratio": 1.10083,
      "expectancy": 79,
      "non_usd_rows": 1
    }
  ],
  "notes": ["..."]
}
```

## Positions and allocation

### allocation

Reads the Net Asset Value table 1 as the allocation itself: Asset Class rows with Current Long/Short/Total and the Total row as denominator: zero derivation. Adds currency shares converted at the same file's Base Currency Exchange Rate and reports the latest snapshot per account ranked. `weight` renders `null` where NAV is zero or negative: a weight against a non-positive book is meaningless and is never clamped to a number.

**Statements:** Daily+Monthly; Vector built from alloc_m1.csv (monthly) + weight_d1/weight_d2 (dailies); the rate table for currency shares ships in the daily template, gaps noted outside dailies.

Example output:

```json
{
  "snapshots": [
    {
      "account": "UXXXXXXX",
      "period_end": "2026-10-15",
      "nav": 753631,
      "classes": [
        {
          "class": "Cash",
          "long": 663482,
          "short": -20335,
          "total": 643147,
          "weight": 0.853398
        },
        {
          "class": "Stock",
          "long": 113180,
          "short": 0,
          "total": 113180,
          "weight": 0.15018
        },
        "..."
      ],
      "currency_shares": [
        {
          "currency": "EUR",
          "value_usd": 55000,
          "weight": 0.07298
        },
        "..."
      ]
    },
    "..."
  ],
  "latest_by_account": [
    {
      "account": "UYYYYYYY",
      "period_end": "2026-09-09",
      "nav": 1000500,
      "top_classes": [
        {
          "class": "Cash",
          "weight": 0.750125
        },
        "..."
      ]
    }
  ]
}
```

### weights

Position weights, one snapshot per NAV report date. A Flex daily pull prints one `Net Asset Value` class stack per `Report Date` and each date becomes its own snapshot, ascending: its `nav` and `classes` come from that date's table-1 rows. Class stacks that print no report date (the whole activity-CSV family, and single-date Flex pulls) keep one snapshot at the file's period end. The position stack is one per file, as of the latest date: `symbols`, `option_units`, `plain_rows`, the `futures_overlay` and the NAV closure check populate on that record only; history records carry empty stacks and a null `closure` — unevaluable without positions, never a fake pass. Option legs group into (root, expiry) units reporting net/gross premium weight. Futures stay an overlay sum, never a slice. The class stack reads NAV table 1 directly and skips indented sub-rows: they are components of their parent, and keeping them would double the stack. Option unit weights are premium notional on both net and gross; capped risk is a separate ledger. Snapshots show overnight positions only; an intraday round trip appears nowhere.

**Statements:** Daily; Built as a calendar from daily snapshots; fixtures weight_d1/weight_d2 are single-day files (Sep 8 / Sep 9, 2026).

Example output:

```json
{
  "dated_snapshots": 2,
  "snapshots": [
    {
      "date": "2026-09-08",
      "nav": 985500,
      "classes": [
        {
          "class": "Cash",
          "current": 770000,
          "weight": 0.781329
        },
        {
          "class": "Stock",
          "current": 235500,
          "weight": 0.238965
        },
        {
          "class": "Options",
          "current": -20000,
          "weight": -0.020294
        }
      ],
      "symbols": [
        {
          "symbol": "EURX",
          "category": "Stock",
          "value_usd": 5500,
          "weight": 0.005581
        },
        "..."
      ],
      "futures_overlay": {
        "value_usd": -420000,
        "weight": -0.42618
      },
      "closure": {
        "pass": true,
        "gap": 0
      }
    }
  ]
}
```

### leverage

Computes gross (sum of absolute Value) and net exposure over NAV per snapshot file, converting positions at the same file's Base Currency Exchange Rate and including cash legs in both numerators as a labeled choice (gross = |positions| + cash, net = positions + cash). Futures `Value` is full notional and option `Value` is premium notional, as the export prints them; capped-risk sizing is a separate idea and never mixed in. Verifies Value == Close Price x Mult x Quantity per row; snapshots see overnight positions only and no margin data exists in statements.

**Statements:** Any frequency (one point per file); Per snapshot file with the same file's NAV as denominator; the vector pins a monthly (lev_m1.csv) and a daily (weight_d1.csv) side by side.

Example output:

```json
{
  "snapshots": [
    {
      "period_end": "2026-03-31",
      "nav": 1000000,
      "position_rows": 5,
      "position_sum": 720500,
      "position_abs": 840500,
      "cash_total": 279500,
      "cash_in_numerator": true,
      "gross_over_nav": 1.12,
      "net_over_nav": 1,
      "check_pos_plus_cash_minus_nav": 0
    },
    {
      "period_end": "2026-09-08",
      "nav": 985500,
      "gross_over_nav": 0.776763,
      "net_over_nav": -0.207509,
      "...": "..."
    }
  ]
}
```

### fx-exposure

Shows how much of the account is not base currency: per snapshot, signed net and gross (sum of absolute) exposure from Forex Balances (already USD, never re-converted) plus non-base positions and per-currency cash at the statement's own rate, over that snapshot's NAV. Shorts are signed, so net shows the offset and gross the size.

**Statements:** Monthly; Vector feeds the monthly file fx_exposure_m1.csv; rate rows must live in the same file; no rate = counted out, never interpolated.

Example output:

```json
{
  "snapshots": 1,
  "months": [
    {
      "month": "2026-03",
      "days": 1,
      "net_over_nav_avg": 0.165,
      "gross_over_nav_avg": 0.255,
      "gross_over_nav_max": 0.255,
      "top_currencies": [
        {
          "currency": "GBP",
          "net_over_nav_avg": 0.12
        },
        {
          "currency": "HKD",
          "net_over_nav_avg": 0.09
        },
        {
          "currency": "JPY",
          "net_over_nav_avg": -0.045
        }
      ]
    }
  ],
  "other_fx_translations": 250
}
```

### cash-books

The cash ledgers exactly as the statement prints them, one record per file: `cash_base_ccy` is the base currency's own block (on an FX book, the borrowed-or-lent base balance; null when the file discloses no base), `cash_all_ccy` is all-currency cash converted to base — specifically the `Ending Cash` line of the `Base Currency Summary` ledger (CSV) / `BASE_SUMMARY` block (Flex), which carries the NAV cash class; the block marker rides every row of the block, so the exact `Ending Cash` label is what keeps a printed `Ending Settled Cash` twin, Com/Sec subline or collateral row out — and `forex_balances_usd` is the already-USD market value of currency positions (legs only; a printed `Total` subtotal is counted once). Zero derived values: ratios are the consumer's one division.

**Statements:** Monthly; one record per file; no NAV needed.

Example output:

```json
{
  "books": [
    {
      "as_of": "2026-01-31",
      "base_currency": null,
      "cash_base_ccy": null,
      "cash_all_ccy": 37.5,
      "forex_balances_usd": 50,
      "notes": ["cash_base_ccy: base currency not disclosed"]
    },
    {
      "as_of": "2026-01-31",
      "base_currency": "USD",
      "cash_base_ccy": 100,
      "cash_all_ccy": 37.5,
      "forex_balances_usd": 50,
      "notes": []
    }
  ]
}
```

### symbol-pnl

Per-symbol all-in P&L on the latest snapshot view: Realized Total from the newest Realized & Unrealized Performance Summary plus the change in Unrealized Total against the prior period-end snapshot, plus dividends, minus borrow fee. Only the all_in column is additive-safe, since delta_unrealized spans opens/closes and price drift. A symbol absent from the latest summary contributes nothing, and option roots are not rolled up into their underlying; there is no x-ray view.

**Statements:** Monthly; Vector runs on two month-end snapshots (symbol_pnl_m1a/m1b, Sep and Oct); the delta needs consecutive period-end summaries.

Example output:

```json
{
  "snapshots": 2,
  "symbols": [
    {
      "symbol": "FOO",
      "realized": 4000,
      "delta_unrealized": 700,
      "dividends": 900,
      "borrow_fee": 0,
      "all_in": 5600
    },
    "..."
  ],
  "total": {
    "symbol": "TOTAL",
    "realized": 4000,
    "delta_unrealized": -2276,
    "dividends": 900,
    "borrow_fee": -36,
    "all_in": 2588
  }
}
```

## Performance and returns

### nav-series

The NAV chain: one target, both families. From activity statements it is one record per statement block of the `Change in Combined NAV` EAV: starting/ending value, each change component, all-in P&L (Ending - Start - Deposits & Withdrawals) and the block's self-reconciliation. An absent component is reported null and counted as 0 in the identity, so it is never mistaken for a printed zero.

From a portfolio-analysis export it is one POINT record per period (daily exports: one per business day), harvested from the `NAV` column the `Allocation by …` sections print, deduped across the paired sections. `flows_net` sums same-day `Deposits & Withdrawals` `Amount` rows; `identity_exact` checks the chain `closing_t = closing_{t-1} × (1 + r_t/100) + flows_t`, where `r_t` is the file's own printed portfolio return for that period (`return-series`' scope column) and the head is seeded by `Key Statistics BeginningNAV`, never by a derived value. It renders `null` when the chain is unevaluable (no printed return or anchor for the period); residuals are counted in a note, never adjusted. A file that prints no `NAV` column simply yields no points.

**Statements:** Any frequency; one record per fed file, daily or period record: the vector holds a daily record (Sep 8) and a month-range record fed from daily_sample.csv + monthly_sample.csv. Flex XML files feed the same chain: the header arrives under the raw `ChangeInNAV` tag, and when the stated period text does not parse the record falls back to the statement's `Period From`/`Period To` dates (equal endpoints make a daily record, as in a daily Activity Flex).

**Portfolio exports:** any frequency; points and blocks never mix inside one file (portfolio files yield only points). The vector `portfolio_daily.json` pins the daily point head (`identity_exact: true` at the seeded head); `portfolio_stream.json` pins the monthly rollup head. When a session spans accounts, points carry `account` like every stamped target.

Example output (portfolio daily export; one point per business day):

```json
{
  "records": [
    {
      "period_from": "2026-01-19",
      "period_to": "2026-01-19",
      "frequency": "daily",
      "closing_nav": 1000200,
      "flows_net": 0,
      "identity_exact": true
    },
    {
      "period_from": "2026-01-22",
      "period_to": "2026-01-22",
      "frequency": "daily",
      "closing_nav": 1057203.360392,
      "flows_net": 50000,
      "identity_exact": true
    },
    { "…": "remaining 4 points, same shape" }
  ],
  "notes": [
    "NAV chain residuals against printed returns: 0"
  ]
}
```

Example output:

```json
{
  "records": [
    {
      "period": "September 8, 2026",
      "period_from": "2026-09-08",
      "period_to": "2026-09-08",
      "frequency": "daily",
      "opening_nav": 6540000,
      "closing_nav": 6552100,
      "period_pnl": 12100,
      "components": {
        "Mark-to-Market": 12100,
        "Interest": 100,
        "Dividends": 0,
        "Commissions": -50,
        "Withholding Tax": null,
        "Deposits & Withdrawals": 0
      },
      "identity_exact": true
    },
    "..."
  ]
}
```

### twr

IB's own time-weighted return per statement period, read from NAV table 2's Time Weighted Rate of Return column where present (`table2`) and from the NAV chain (End - Start - Deposits & Withdrawals) / Start as fallback (`nav_chain`). A unit emits a record when it states any rate or any NAV anchor; with table 1 absent the `Change in Combined NAV` EAV values echo into `opening_nav`/`closing_nav`. Flex `ChangeInNAV` prints the same rate as a percent-scale attribute (`table2`, rescaled). Portfolio-analysis files state the same fact in `Time Period Benchmark Comparison` rows at percent scale: monthly rows pass through (`stated_series`), daily rows chain within the month (`stated_chain`); the account column is `Consolidated` where printed, else the account named in `Introduction`. Those records echo the `Allocation by …` NAV column as anchors (last print before the month, last print within it), seeded from the `Key Statistics` `BeginningNAV` for the file's first month. Periods chain multiplicatively into cumulative and annualized figures; the TWR column is never averaged.

**Statements:** Any frequency (one point per file); Every file can carry two Net Asset Value tables; expected records mix a day period with monthly periods, chained multiplicatively. Portfolio-analysis files add one record per account-month (ISO-month `period` echo).

Example output:

```json
{
  "records": [
    {
      "period": "September 8, 2026",
      "frequency": "daily",
      "opening_nav": 6540000,
      "closing_nav": 6552100,
      "twr_stated": 0.0019,
      "fallback": 0.00185,
      "source": "table2"
    },
    "..."
  ],
  "chain": {
    "periods": 3,
    "from": "2026-09-01",
    "to": "2026-10-31",
    "years": 0.164271,
    "cumulative_return": -0.015293,
    "return_annualized": -0.089549
  }
}
```

Fed a portfolio-analysis rollup instead, the same fragment carries the consolidated months (fixture `pa_full_m1.csv`):

```json
{
  "records": [
    {
      "period": "2026-01",
      "period_from": "2026-01-01",
      "period_to": "2026-01-31",
      "frequency": "monthly",
      "opening_nav": 500000,
      "closing_nav": 1000000,
      "twr_stated": 0.015,
      "fallback": null,
      "source": "stated_series"
    },
    "..."
  ],
  "chain": {
    "periods": 6,
    "from": "2026-01-01",
    "to": "2026-06-30",
    "years": 0.492813,
    "cumulative_return": 0.030434,
    "return_annualized": 0.062722
  }
}
```

### xirr

Money-weighted return per statement period, which IB does not publish: solves prior x (1+r) + sum of flow_i x (1+r)^e_i = current by bisection over dated Deposits & Withdrawals rows (or the net D&W key as one midpoint flow), annualized to (1+r)^(365/D)-1, alongside period P&L over start, end, and days-weighted denominators. Dividends and interest are not flows.

**Statements:** Any frequency (one point per file); Solves one record per file's period; fixtures span monthly and annual frequency (monthly_sample.csv, xirr_annual.csv).

**Knob:** `?rf=` (annual decimal, |rf| ≤ 0.5) adds per-record `excess_return_annualized` = xirr_annualized − rf plus a root `"rf"` echo; without the knob neither appears.

Example output:

```json
{
  "records": [
    {
      "period": "September 1, 2026 - September 30, 2026",
      "opening_nav": 6400000,
      "closing_nav": 6552100,
      "flows_net": -50000,
      "flow_source": "net_key",
      "flows": [
        {
          "date": "2026-09-16",
          "amount": -50000
        },
        "..."
      ],
      "pnl": 202100,
      "xirr_period": 0.031697,
      "xirr_annualized": 0.481445,
      "twr_approx": 0.031578,
      "return_on_opening_capital": 0.030845,
      "return_on_average_capital": 0.031698
    },
    "..."
  ]
}
```

### flow-timing

Measures whether the owner's own deposits and withdrawals helped or hurt: the behavior gap XIRR − chained TWR over the period-level NAV curve built from each file's Change in NAV block, plus an event study classifying every non-zero-flow period as bought/sold strength or weakness against surrounding NAV drift. NAV is priced at period end (the Change in NAV block is one number per period) and the dated rows ship in `dated_flows` as listed events, never re-priced within the period.

**Statements:** Monthly; Vector feeds four monthly files flow_m1.csv–flow_m4.csv; the EAV NAV block gives one number per period (month).

Example output:

```json
{
  "window": {
    "from": "2025-12-01",
    "to": "2026-03-31",
    "periods": 4
  },
  "twr": {
    "cumulative_return": -0.0408,
    "return_annualized": -0.119081
  },
  "mwr_xirr_annualized": 0.504705,
  "behavior_gap_annualized": 0.623786,
  "flow_periods": 2,
  "events": [
    {
      "period_from": "2026-01-01",
      "flow_usd": 300000,
      "prior_drift": 0.09,
      "class": "bought_strength"
    },
    "..."
  ],
  "dated_flows": [
    {
      "date": "2026-01-05",
      "amount_usd": 300000
    },
    "..."
  ]
}
```

### risk-series

Equity curve per frequency with annualized volatility and drawdown: one de-flowed point per statement file (equity = Ending Value - Deposits & Withdrawals). Frequencies never mix; volatility is sample stdev of simple returns x sqrt(252) on dailies, mean-calendar-spacing otherwise; drawdown tracks peak, trough and first recovery.

**Statements:** Daily+Monthly; Daily frequency for the sqrt(252) volatility (risk_d1-d4); the monthly records give a calendar-spaced curve (2 points fall below the stdev floor -> null).

Example output:

```json
{
  "series": [
    {
      "frequency": "daily",
      "points": 4,
      "from": "2026-01-05",
      "to": "2026-01-08",
      "equity": [
        {
          "date": "2026-01-05",
          "equity": 1000000
        },
        {
          "date": "2026-01-06",
          "equity": 900000
        },
        "..."
      ],
      "volatility_annualized": 1.329507,
      "max_drawdown": -0.1,
      "peak_date": "2026-01-05",
      "trough_date": "2026-01-06",
      "recovery_date": null
    },
    "..."
  ]
}
```

### risk-ratios

Risk-adjusted return ratios on the same shared curve as `risk-series`, one record per frequency: geometric `return_annualized` by `freq` (252 daily, mean calendar spacing otherwise); Sharpe and Sortino against a caller-declared `rf` (default 0, spec `risk-ratios?rf=0.03`, echoed as `"rf":0.03` only when given); `omega`; `calmar`/`sterling`/`burke`/`k_ratio` from drawdown episodes (peak→trough→recovery; an open episode contributes its trough depth); `ulcer_index`/`ulcer_performance_ratio`/`time_under_water`; `sharpe_std_error` (iid assumption); `excess_return_cum`/`excess_return_annualized` against `rf` over the real span. Sample sd is the `risk-series` engine ÷(n−1), reused verbatim. A measure below its point-count floor renders null: never a confident number from a thin sample.

**Statements:** Daily+Monthly; dailies carry the dense curve (32 points over risk_d1-d4 + curve_d01-d28 clear every floor); a 2-point range record clears only the excess-return floor.

Example output (daily record, 32 points, no rf):

```json
{
  "series": [
    {
      "frequency": "daily",
      "points": 32,
      "from": "2026-01-05",
      "to": "2026-02-05",
      "return_annualized": 0.486786,
      "volatility_annualized": 0.362937,
      "sharpe_annualized": 1.34124,
      "sortino_annualized": 1.652114,
      "omega": 1.338156,
      "calmar": 3.313286,
      "sterling": 3.620225,
      "burke": 3.958001,
      "k_ratio": 0.79423,
      "ulcer_index": 0.327675,
      "ulcer_performance_ratio": 1.485576,
      "time_under_water": 0.612903,
      "sharpe_std_error": 2.902954,
      "excess_return_cum": 0.05,
      "excess_return_annualized": 0.486786
    },
    "..."
  ]
}
```

### tail-risk

Historical VaR/CVaR levels per frequency on the shared curve, on excess returns `x_i = r_i − rf/freq`. Quantiles are type-7 linear interpolation; `z(α)` is the Acklam rational approximation with two Halley refinements (exact to ~1e-12; tabulated: z(0.05) = −1.644854, z(0.01) = −2.326348). Levels default to {0.95, 0.99}; the `alpha` knob adds one (`0.5 < α < 0.999`). `horizon` (integer days) scales the magnitude ratios and amounts by √h, iid assumption, noted; `tail_ratio`, `skew` and `excess_kurtosis` are shape measures and stay unscaled. Amounts are ratio × final de-flowed equity, statement base currency (no suffix: `_usd` is reserved for rate-converted money). Floors: VaR/CVaR historical and amounts n≥20, normal VaR n≥2, Cornish–Fisher VaR n≥30, skew n≥3, kurtosis n≥4: a confident number from a thin sample is banned; below-floor measures render null.

**Statements:** Daily+Monthly; the dense 32-point day curve clears every floor (risk_d1-d4 + curve_d01-d28); a 1-point range record pins the all-null regime.

Example output (daily record, defaults):

```json
{
  "frequency": "daily",
  "points": 32,
  "from": "2026-01-05",
  "to": "2026-02-05",
  "skew": -2.599402,
  "excess_kurtosis": 14.076041,
  "tail_ratio": 4.146939,
  "levels": [
    {
      "alpha": 0.95,
      "var_hist_ratio": 0.005038,
      "cvar_hist_ratio": 0.052525,
      "var_norm_ratio": 0.035768,
      "var_cf_ratio": 0.043265,
      "var_amount": 5289.706106,
      "cvar_amount": 55151.515152
    },
    "..."
  ]
}
```

### attribution

Maps the Change in Combined NAV EAV keys of each statement block into buckets (income, fees, tax, fx, flows, mtm) and reports the residual of IB's own ledger identity (Ending minus Starting minus bucketed keys), structurally 0 in well-formed blocks. A bucket renders `null` when none of its EAV keys appears in the block, an absent block, not a zero.

**Statements:** Any frequency; one record per fed file, daily or period record: vector feeds daily_sample (frequency "daily") + monthly_sample (frequency "monthly"). Flex XML files resolve the same way as nav-series (raw `ChangeInNAV` header, `Period From`/`Period To` fallback).

Example output:

```json
{
  "records": [
    {
      "period": "September 8, 2026",
      "frequency": "daily",
      "buckets": {
        "income": 75,
        "fees": -50,
        "tax": null,
        "fx": -25,
        "flows": 0,
        "mtm": 12100
      },
      "residual": 0
    },
    {
      "period": "September 1, 2026 - September 30, 2026",
      "frequency": "monthly",
      "buckets": {
        "income": 6400,
        "fees": -3000,
        "tax": -200,
        "fx": -300,
        "flows": -50000,
        "mtm": 199200
      },
      "residual": 0
    },
    "..."
  ]
}
```

### capital-base

Expresses the per-leg dollar ledger (trades realized + commission, dividends, interest, borrow fees) as percent levels against declared capital K: notional (100k/500k/2M), family-nav (time-average of file Ending Values), or vol-target. K is constant, never compounded; Sharpe, Recovery and PF are identical across bases: the level is the convention, the ratios are the fact. Levels annualize additively (cum x periods per year), never CAGR; compounding a constant-K level would invent reinvestment the dollar ledger never did. A margin-consumed base is not offered: no export in this statement family carries any margin field.

**Statements:** Monthly; Vector uses cap_m1..cap_m3 monthlies; the family-nav base K needs multiple monthly Ending Values (min/max disclosed).

**Knob:** `?vol_target=` (0 < v ≤ 1, default 0.15) replaces the risk budget of the vol-target base; the root `vol_target` echoes the value used. Notional and family-nav bases, and the base-free ratios, do not move.

Example output:

```json
{
  "legs": [
    {
      "account": "UXXXXXXX",
      "ratios": {
        "sharpe_annualized": -1.448286,
        "max_drawdown_usd": -2010,
        "recovery": -0.154229,
        "profit_factor": 0.845771
      },
      "bases": [
        {
          "kind": "notional",
          "k": 100000,
          "return_annualized": -0.377425,
          "volatility_annualized": 0.260601,
          "cum_ratio": -0.0031
        },
        {
          "kind": "family-nav",
          "k": 1000000,
          "return_annualized": -0.037742,
          "volatility_annualized": 0.02606,
          "cum_ratio": -0.00031,
          "nav_min": 900000,
          "nav_max": 1100000
        },
        "..."
      ]
    }
  ],
  "vol_target": 0.15
}
```

### realized-stlt

Short-term vs long-term realized (and unrealized), IB's shipped answer: the `Realized & Unrealized Performance Summary` S/T and L/T columns summed per file's account-year, embedded Total row excluded. The holding-period convention is IB's own; lot granularity is not in the file, so it must never be rebuilt from Trades dates.

**Statements:** Annual; Sums per file's account-year; the fixture's Period is the full year Jan 1 - Dec 31, 2026 (annual content).

Example output:

```json
{
  "account_years": [
    {
      "account": "UXXXXXXX",
      "year": "2026",
      "st_profit": 12100,
      "st_loss": -3000,
      "lt_profit": 40200,
      "lt_loss": -50,
      "realized_total": 49250,
      "unreal_st_profit": 500,
      "unreal_st_loss": -100,
      "unreal_lt_profit": 10,
      "unreal_lt_loss": -5,
      "symbol_rows": 2
    }
  ]
}
```

### subaccount-ledger

Dollars per attributed account, before any convention: per leg per file period, sums Account-tagged USD rows (Trades Realized P/L + Comm/Fee, Dividends, Interest, Borrow Fee), dropping non-USD rows; files sharing a (leg, period) key overwrite. Adds the capital-free metrics (dollar MaxDD, Sharpe, Recovery, PF): realized + carry only, since open marks carry no Account, and dividend accruals stay out. Sharpe uses the population sd of the period series, annualized by the median spacing between periods. Deposits & Withdrawals never name a member, so a cumulative ledger equals a sub's balance only if its master never funded it.

**Statements:** Any frequency (one point per file); Keys the ledger on the file's own Period: each fixture (ledger_m1-m3, single-day Periods Sep 1/2/3) contributes one point per leg.

Example output:

```json
{
  "legs": [
    {
      "account": "UXXXXXXX",
      "series": [
        {
          "period_from": "2026-09-01",
          "period_to": "2026-09-01",
          "pnl": 1100
        },
        {
          "period_from": "2026-09-02",
          "period_to": "2026-09-02",
          "pnl": -2010
        },
        {
          "period_from": "2026-09-03",
          "period_to": "2026-09-03",
          "pnl": 600
        }
      ],
      "metrics": {
        "pnl": -310,
        "max_drawdown_usd": -2010,
        "sharpe_annualized": -1.448286,
        "recovery": -0.154229,
        "profit_factor": 0.845771,
        "periods": 3
      },
      "excluded_rows": [
        {
          "reason": "Interest: non-USD",
          "rows": 1
        }
      ]
    },
    {
      "account": "UYYYYYYY",
      "series": [
        {
          "period_from": "2026-09-02",
          "period_to": "2026-09-02",
          "pnl": 495
        }
      ],
      "metrics": {
        "pnl": 495,
        "max_drawdown_usd": 0,
        "sharpe_annualized": null,
        "recovery": null,
        "profit_factor": null,
        "periods": 1
      },
      "excluded_rows": []
    }
  ]
}
```

### subset-ledger

The dollar ledger with the root taking the account's place: per selected root, USD rows for Trades Realized P/L + Comm/Fee, Dividends postings and Borrow Fees, booked by the file's Period, with the K-invariant metric set. No subset NAV exists, so nothing divides by capital: no percent-return, no subset TWR, no percent-drawdown, only levels against a declared K. Dividends enter as postings matched by the ticker in their description; accruals stay out. A root that prints no record was never traded or is misspelled; check the `ticker-map` output.

**Statements:** Monthly; Fixtures sel_m1/sel_m2 are monthly Periods (Jan and Feb 2026); the vector's subset_periods are month ranges.

Example output:

```json
{
  "roots": [
    {
      "root": "ABC",
      "realized": -100,
      "commissions": -5,
      "dividends": 50,
      "borrow_fee": -4,
      "total": -59,
      "metrics": {
        "pnl": -59,
        "max_drawdown_usd": -202,
        "sharpe_annualized": -0.587012,
        "recovery": -0.292079,
        "profit_factor": 0.707921,
        "periods": 2
      }
    },
    {
      "root": "MNE",
      "realized": 800,
      "commissions": -6,
      "dividends": 0,
      "borrow_fee": 0,
      "total": 794,
      "metrics": {
        "pnl": 794,
        "max_drawdown_usd": 0,
        "sharpe_annualized": 13.627142,
        "recovery": null,
        "profit_factor": null,
        "periods": 2
      }
    }
  ],
  "subset_periods": [
    {
      "period_from": "2026-01-01",
      "period_to": "2026-01-31",
      "total": 640
    },
    {
      "period_from": "2026-02-01",
      "period_to": "2026-02-28",
      "total": 95
    }
  ],
  "grand_total": 735,
  "non_usd_rows": 2
}
```

### subset-calendar

The selection day by day and what is still open: a trades-only calendar series (realized + commissions of the roots per booking day, rolled to ISO weeks, K-invariant stats on the daily series) plus a marks snapshot (Value on the last day the roots appear in Open Positions, converted at that file's rate and weighed against its NAV). The calendar level answers "how much settled that day", not P&L. Marks are signed (short legs negative), and option legs carry premium notional, so a `weight` is a weight, not risk.

**Statements:** Daily; The calendar series is the dailies template (no Dividends/Borrow sections), annualized x sqrt(252); fixtures subc_m1-m3 carry single-day Periods Oct 13-15, marks day_used 2026-10-15.

Example output:

```json
{
  "calendar": {
    "days_with_money": 2,
    "total": -104,
    "weeks": [
      {
        "week_of": "2026-10-12",
        "total": -104,
        "days_with_money": 2
      }
    ],
    "metrics": {
      "pnl": -104,
      "max_drawdown_usd": -202,
      "sharpe_annualized": -5.503163,
      "recovery": -0.514851,
      "profit_factor": 0.485149,
      "days": 2
    }
  },
  "marks": {
    "day_used": "2026-10-15",
    "roots": [
      {
        "root": "XYZ",
        "legs": 1,
        "mark_usd": 2500,
        "weight": 0.0025
      }
    ],
    "total": 2500,
    "nav": 1000000
  },
  "non_usd_rows": 1
}
```

## Trading structure

### trades

Execution structure from the repeating Trades blocks (read via column aliases so no asset-category variant is dropped): fills deduplicated across overlapping files, FIFO-matched into trades for hold-duration percentiles and hour histograms, with Realized P/L summed over close rows only. A close with no open lot is left-censored: hold unknown, P&L still counted. Fill stamps keep the file's printed zone (undeclared; IB convention US Eastern) and are never re-stamped; the session split is option vs other only: futures-vs-stocks would need instrument metadata the Trades section does not carry.

**Statements:** Monthly; Fixture trades_m1.csv (September monthly); dedups rows across overlapping files and reads daily and annual block variants (annuals drop the Account column).

Example output:

```json
{
  "blocks": 4,
  "fills": 12,
  "marker_close_rows": 1,
  "closes_matched": 4,
  "closes_censored": 1,
  "hold_seconds": {
    "p25": 1800,
    "p50": 14400,
    "p75": 54300,
    "p90": 974400,
    "same_day_share": 0.5
  },
  "realized_pnl": {
    "close_rows": 4,
    "total": -1185,
    "identity_ok": 4,
    "identity_bad": 0,
    "open_rows_with_pnl": 1
  }
}
```

### wash-sales

Probable wash-sale disallowed-loss flags: close rows with negative Realized P/L are matched against same-symbol buys within plus/minus 30 calendar days (greedy in date order), flagged as |loss| x matched / closed per symbol. The total is an upper bound on probable disallowed loss, never "your wash sales"; authoritative amounts live on the 1099/1042-S. Buys counted are open-code fills only (assignment and expiry markers are bookkeeping rows) and retirement-account and cross-account legs are out of scope.

**Statements:** Monthly; Fixture wash_m1.csv (Period Jan 1 - Jun 30 2026); matching needs dated Trades rows within a 30-day window of each loss close.

Example output:

```json
{
  "symbols_flagged": 2,
  "loss_symbols": 3,
  "symbols": [
    {
      "symbol": "WSA",
      "loss": 1200,
      "flagged": 1200,
      "share": 1
    },
    "..."
  ],
  "totals": {
    "loss": 2700,
    "flagged_upper_bound": 1600
  }
}
```

### roll-yield

What staying in futures costs: rolls are inferred (no roll label exists) by pairing a close in contract M with the earliest opposite open in the next month of the same root within 5 days at equal-or-greater quantity. Reports roll cost = plus/minus delta-price x multiplier x matched quantity, the basis gap annualized by contract separation, and cost as a share of that file's NAV. A close with no qualifying next-month open stays out of the roll series (counted in `unmatched_closes`); resize remainders stay regular opens/closes, not rolls.

**Statements:** Monthly; Single fixture roll_m1.csv (Period June 1-30, 2026); roll pairing happens within the file's fills (Jun 10 and Jun 15 flat dates).

Example output:

```json
{
  "rolls": [
    {
      "flat_date": "2026-06-10",
      "closing_fill": "CLU6",
      "next_contract": "CLV6",
      "close_price": 70,
      "open_price": 69,
      "quantity": 2,
      "multiplier": 1000,
      "roll_cost": 2000,
      "gap_ratio": -0.014286,
      "gap_annualized": -0.171429,
      "cost_over_nav": 0.01
    },
    {
      "flat_date": "2026-06-15",
      "closing_fill": "MESU6",
      "next_contract": "MESV6",
      "close_price": 4800,
      "open_price": 4850,
      "quantity": 5,
      "multiplier": 5,
      "roll_cost": 1250,
      "gap_ratio": 0.010417,
      "gap_annualized": 0.125,
      "cost_over_nav": 0.00625
    }
  ],
  "unmatched_closes": 1,
  "total_roll_cost": 3250
}
```

### basis-recon

Compares the in-window quantity-weighted average buy fill against IB's own WAC cost price (Open Positions Cost Price) per symbol and reports the relative difference. Deltas are labeled "vs statement average basis", never ground truth, since a fills-only reconstruction is left-censored by pre-window opens, transfers and corporate actions.

**Statements:** Monthly; Vector built from basis_m1.csv; statement cost price is the symbol's latest Open Positions snapshot by period end.

Example output:

```json
{
  "compared": 2,
  "symbols": [
    {
      "symbol": "BBB",
      "statement_cost_price": 12,
      "in_window_avg_fill": 10,
      "rel_diff_vs_statement": 0.166667
    },
    {
      "symbol": "AAA",
      "statement_cost_price": 11,
      "in_window_avg_fill": 11,
      "rel_diff_vs_statement": 0
    }
  ]
}
```

## Family and corpus metadata

### family-stated

Reports the family exactly as the statements state it: the stated Account, Account Type, Account Capabilities and Accounts Included members, plus row counts of `Account`-tagged activity sections per named account and where family-only blocks (Net Asset Value, Change in Combined NAV, the TWR cell) appear. No derivation; it is the ground map of which numbers carry an Account column and which exist only at family level. Row counts sum every fed file: overlapping dailies/monthly periods double-count rows by design, because this target reports what the statements printed, not a dedup.

**Statements:** Monthly; Vector feeds the two consolidated monthlies family_m1.csv + family_m2.csv; row counts sum every fed file.

Example output:

```json
{
  "families": [
    {
      "account": "UXXXXXXX",
      "marker": "(Custom Consolidated)",
      "account_type": "Institution Client",
      "capabilities": "Portfolio Margin",
      "members": [
        "UZZZZZZZ"
      ],
      "files": 1,
      "nav_files": 1,
      "combined_nav_files": 1,
      "twr_rate_rows": 1,
      "tagged_rows": [
        {
          "section": "Trades",
          "rows": 2
        },
        "..."
      ],
      "member_named_rows": 1
    },
    "..."
  ],
  "sections_scanned": 13,
  "margin_like_sections": []
}
```

### family-detected

Answers "is this a family statement" with five string-level signals per file, no interpretation: combined marker, Accounts Included leg count, Master Name/Account Type hierarchy, the raw Header-row Change in Combined NAV vs Change in NAV twin, and an Account column on activity sections, plus member_rows and a classified combine_reason. The parser aliases NAV data rows into the combined block, so only the raw Header-row tag distinguishes a true twin from nav-only.

**Statements:** Any frequency; Signals are per fed file and frequency-free; vector uses family_m1..family_m3, one detection each.

Example output:

```json
{
  "detections": [
    {
      "account": "UXXXXXXX",
      "combined_marker": true,
      "legs": 2,
      "master_name": true,
      "account_type": "Institution Client",
      "nav_twin": "twin",
      "account_column_sections": 3,
      "member_rows": 1,
      "combine_reason": "securities_digital_asset_accounts"
    },
    {
      "account": "UYYYYYYY",
      "combined_marker": false,
      "legs": 1,
      "nav_twin": "no-nav-tag",
      "member_rows": 0
    },
    "..."
  ],
  "corpus": {
    "files_scanned": 3,
    "combined_marker_files": 1,
    "nav_twin_files": 1,
    "member_rows_total": 1
  }
}
```

### ticker-map

Reports which statement sections a ticker selection can see (Symbol column vs TICKER(USCUSIP...) description prefix, with per-section row and coverage counts) and which money sections (financing, withholding, deposits, all NAV/TWR) carry no ticker at all. Ships the Financial Instrument Information vocabulary size, since a typed selection matching zero entries is indistinguishable from a typo.

**Statements:** Monthly; Single monthly fixture ticker_m1.csv; a dailies template carries no Dividends or Borrow Fee Details, so a daily map is trades-only by construction.

Example output:

```json
{
  "sections": {
    "Trades": {
      "carrier": "symbol_column",
      "rows": 3,
      "with_ticker": 3
    },
    "Dividends": {
      "carrier": "description_prefix",
      "rows": 2,
      "with_ticker": 1
    },
    "Borrow Fee Details": {
      "carrier": "symbol_column",
      "rows": 2,
      "with_ticker": 1
    },
    "Deposits & Withdrawals": {
      "carrier": "none",
      "rows": 1,
      "with_ticker": 0
    }
  },
  "vocabulary_symbols": 3
}
```

### quality

Data-quality notes as first-class output: runs the corpus's own documented identities per file (NAV P&L identity, position Value = Close x Mult x Qty, Unrealized P/L = Value - Cost Basis, close-row Realized identity as a rate) and reports pass/fail counts beside the figures they discipline. A figure without its check is a clean-looking lie.

**Statements:** Monthly; Single fixture quality_m1.csv (Period March 1-31, 2026); checks run per fed file.

Example output:

```json
{
  "checks": [
    {
      "check": "nav_pnl_identity",
      "passed": 1,
      "failed": 0
    },
    {
      "check": "position_value_identity",
      "passed": 3,
      "failed": 1
    },
    {
      "check": "unrealized_identity",
      "passed": 3,
      "failed": 1
    },
    {
      "check": "close_identity_rate",
      "passed": 1,
      "failed": 1
    }
  ],
  "shares": {
    "sign_mismatches": 0,
    "open_rows_with_realized": {
      "rows": 2,
      "marker_like": 1,
      "share": 0.5
    }
  },
  "borrow_detail_rows_by_file": [
    {
      "file_seq": 1,
      "rows": 2
    }
  ]
}
```

Every target is pinned by its vector and runs in every binding suite; see [Test vectors](vectors.md). Selection mechanics: [C ABI](architecture.md#streaming-session).