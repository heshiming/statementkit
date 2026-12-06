# PLAN-flex-xml — FLEX XML into the same Session, under the CSV vocabulary

Adds an incremental Flex XML decoder behind `Session::feed` so one session
API ingests both vertical-layout activity CSVs and FLEX Query XML. Output
contract: section titles and row field names are the CSV-family names the
targets already consume; fields with no CSV counterpart take general
finance vocabulary (FIX/OFX/ISO-20022/securities-lending/us-gaap), never
vendor-branded names. No new targets, no C ABI change, no binding logic
change, no dependency. Each step is one commit carrying code + fixture +
vector + tests + docs; `cargo fmt --all`, `cargo clippy --workspace
--all-targets -D warnings`, `cargo test --workspace`, `scripts/c-smoke.sh`
green at every commit.

## Contract context (verified)

- `Session::feed(&[u8])` (`src/session.rs:343`) drives `Csv::feed` and pipes
  records into `Session::row` (`src/session.rs:397`); the row protocol is
  `[SectionName, RowType, cells…]` with `RowType` in {`Header`,`Data`,
  `Row`} and `Statement` rows as key/value meta. Targets only ever see
  `on_meta/on_section/on_row(RowRef)` (`src/target.rs:40`); `RowRef::cell`
  is a by-name lookup with the `ALIASES` table (`src/target.rs:18`) as the
  shipped precedent for "same column, two export families".
- The C ABI (`crates/statementkit-c`) exposes open/feed/end_file/report over
  raw bytes; all four bindings run vectors generically — `stream.json` /
  `stream_filter.json` carry opaque `targets` arrays and fixture paths and
  the shells feed bytes without inspecting them
  (`bindings/python/test_stream.py`, `bindings/go/stream_test.go`,
  `bindings/node/test/stream.test.js`, Java runs the vectors dir
  generically). Therefore XML fixtures + vectors cross the existing ABI
  with zero binding source changes as long as no new targets or ABI entry
  points appear.
- `dates.rs` already parses compact `YYYYMMDD` (`year`, `month_key`,
  `date_to_days`); `stated_period` parses only stated month-word forms.
  `dec.rs` normalizes cell forms input-side only and rejects non-finite
  tokens; both are format-agnostic and reused as-is.
- Output-key vocabulary is owned by PLAN-field-standardization /
  PLAN-field-rename; this plan renames no output keys — it only defines
  INPUT-side canonical section titles and row header names.
- `FileSummary.sections` fields are positional-join state owned by
  `Session::row`; dispatch of a row is synchronous with its header state,
  so an additively growing field list is safe for by-name lookups.
- Fixtures/vectors are synthetic-only (AGENTS); the reserved invented-id
  pattern of `tests/fixtures` (`AAA`, `AAA0000001`) is reused. No value,
  identifier, count or filename from any real statement appears in this
  plan, the fixtures, or the repo; the name tables below are format
  vocabulary (element/attribute names of the vendor's published export
  schema), derived from in-place structural inspection.

## Format facts (structural; drive the design, pinned by vectors)

- One XML file = one response wrapper around **one or more statement
  blocks** (`FlexStatement` elements, one per account of a consolidated
  family); the count varies by query — the decoder must treat it as N≥1,
  never 1 and never fixed.
- Each statement block carries its own period attributes (`accountId`,
  `fromDate`, `toDate`, `period`, `whenGenerated`) and repeats the
  sections; a section's rows carry `accountId`+`acctAlias` on every row.
- Sections are flat containers of typed row elements; every row's data is
  in attributes; row tags are uniform inside a section. Value forms match
  the CSV family: `YYYYMMDD`, `YYYYMMDD;HHMMSS`, plain decimals — reused
  by `dec`/`dates` after the decoder's date normalization (D6).
- Row attributes are **sparse per row** (the same section's rows carry
  different attribute subsets; some attributes appear only on long
  windows) and **not order-contracted**. The set of sections itself varies
  per saved query — vocabulary is discovered data, never a schema constant.
- Section names differ from the CSV family where the same concept exists
  (`OpenPositions` vs `Open Positions`, `SecuritiesInfo` vs
  `Financial Instrument Information`, `FxPositions` vs `Forex Balances`,
  `MTDYTDPerformanceSummary` vs `Month & Year to Date Performance
  Summary`, `FdicInsuredDepositsByBank` vs `Insured Bank Deposit Sweep
  Program - By Bank`); two sections are wide where the CSV is long
  (`InterestAccruals` vs `Field`/`Value` EAV; `CashReport` per-currency
  wide vs the CSV per-item bucket columns).
- `period` is a period-kind enum word (daily/MTD/quarter style), never a
  date range: it must not be fed to Period parsing.

## Decisions (final; implementation must not re-decide)

### D1 — one Session, one `feed`, one branch, at the top

Format detection happens once per file unit: while undetermined, leading
BOM/whitespace is skipped; a first content byte of `<` selects the XML
decoder, anything else the CSV decoder; the choice is sticky until the
unit closes. `end_file()` resets the choice. `Session` holds
`enum Feeder { Undecided, Csv(Csv), Xml(Xml) }`; `feed`/`end_file` route
through it. `Session::row` and the entire target/report path are
untouched: the XML decoder materializes the same `[title, RowType, cells]`
records (Header synthesis and meta records per D3). No `XmlSession`, no
`feed_xml`, no ABI addition; callers keep feeding raw bytes.

### D2 — `xml.rs`: hand-rolled resumable FSM, stdlib only

Mirror of `csv.rs`'s discipline: resumable byte FSM, peak buffer = the
largest single element, `bad` counter for dropped content, nothing passed
half-parsed. Scope-limited XML subset (what the vendor emits): elements,
quoted attributes, self-closing tags, `<?…?>` and `<!…>` skipped
(declaration/comment/DOCTYPE all ignored; no entity resolution beyond the
five named refs (`amp lt gt quot apos`) and numeric refs (`&#..;
&#x..;`), which decode into the text); text content and CDATA are
**discarded** (statement values live in attributes; discarding text keeps
query-name/description strings out of the pipeline); malformed UTF-8,
unterminated quote/tag, or a mis-nested close poisons the affected element
or record and increments `bad`. Chunk-invariance tests replay a synthetic
XML fixture at sizes 1/7/4096 (same pattern as `stream.rs`).

### D3 — projection rules: XML → the row protocol

- Open of a section container → a synthesized `Header` record once the
  first row element of that section has been seen (its attribute names
  seed the field list, ordered per D5/D8); section title per the D4 map.
- Each row element → a `Data` record with cells aligned to the current
  field list; attributes not in the list grow it additively at the tail
  (D8). An attribute order per row is defined by the field list, not by
  the document.
- Statement block attributes → `Statement`-protocol records
  (`[Statement, Data, Key, Value]`): `accountId`→`Account`,
  `fromDate`→`Period From`, `toDate`→`Period To`, `period`→`Period Kind`,
  `whenGenerated`→`WhenGenerated`, plus `Period` = `"<Period From> -
  <Period To>"` (compact endpoints; `dates::stated_period` extended per
  D6c to accept compact endpoints). `Period Kind` is vocabulary kept out
  of date parsing by rule.
- Unknown section: title-cased element name passes through as its own
  section (D4 fallback) — the session counts it and targets ignore it.

### D4 — section title map (XML element → canonical section)

| XML | Canonical | XML | Canonical |
|---|---|---|---|
| Trades | Trades | PriorPeriodPositions | Prior Period Positions |
| OpenPositions | Open Positions | OptionEAE | Option Exercises Assignments and Expirations |
| CashReport | Cash Report | CashTransactions | Cash Transactions |
| ChangeInNAV | Change in NAV | FxTransactions | FX Transactions |
| InterestAccruals | Interest Accruals | TierInterestDetails | Tiered Interest Details |
| CorporateActions | Corporate Actions | HardToBorrowDetails | Hard-to-Borrow Details |
| ChangeInDividendAccruals | Change in Dividend Accruals | OpenDividendAccruals | Open Dividend Accruals |
| Transfers | Transfers | StmtFunds | Statement of Funds |
| SecuritiesInfo | Financial Instrument Information | UnbundledCommissionDetails | Unbundled Commission Details |
| FxPositions | Forex Balances | EquitySummaryInBase | Equity Summary |
| FdicInsuredDepositsByBank | Insured Bank Deposit Sweep Program - By Bank | ChangeInPositionValues | Change in Position Values |
| MTMPerformanceSummaryInBase | Mark-to-Market Performance Summary | FIFOPerformanceSummaryInBase | FIFO Performance Summary |
| MTDYTDPerformanceSummary | Month & Year to Date Performance Summary | NetStockPositionSummary | Net Stock Position Summary |
| SLBActivities | Securities Lending Activities | SLBCollaterals | Securities Lending Collateral |
| SLBFees | Securities Lending Fees | SLBOpenContracts | Securities Lending Open Contracts |
| PendingExcercises | Pending Exercises | ComplexPositions | Complex Positions |

Remaining template-only or activity-empty sections map mechanically:
drop the camel case, Title Case the words, expand the vendor abbreviation
families above (`SLB`→`Securities Lending`, `Stmt`→stripped, `EAE`
spelled out, `FIFO` kept — an industry term). Fallback for anything
unmapped: Title-Cased words of the element name, verbatim otherwise —
drift stays visible in `files()` instead of silently dropped.

### D5 — field naming: CSV name where the concept exists, else general finance

The canonical header per section/field is, in order:
1. the name existing `RowRef::cell("…")` lookups already use in target
   sources (checked per field at implementation; e.g. `Symbol`,
   `Quantity`, `Proceeds`, `Realized P/L`, `Comm/Fee`, `Trade Price`
   via `ALIASES`, `Buy/Sell`, `Mult`, `Value`, `Close Price`, `Cost
   Basis`, `Unrealized P/L`, `Account`, `Underlying`, `Date/Time`);
2. the CSV section's header for that concept where no target reads it
   yet (e.g. `Listing Exch`, `Security ID`);
3. a general finance name — industry-standard words a reader of any
   broker's statement would use, never vendor tokens or vendor
   misspellings; vendor-specific concepts keep a plain descriptive name.

Locked rows for the highest-traffic fields (same-section table lives in
`src/flexmap.rs`, D10):

| XML attr | Canonical | Basis |
|---|---|---|
| tradeDate (+`time` if present) | Date/Time | CSV column; adapter joins compact date + `, ` + time per D6b |
| tradePrice | Trade Price | cell() + ALIASES |
| netCash | Proceeds | CSV column |
| tradeMoney | Notional Value | CSV column |
| ibCommission | Comm/Fee | CSV column |
| taxes / accruedInt | Taxes / Accrued Interest | general finance |
| mtmPnl / fifoPnlRealized | MTM P/L / Realized P/L | CSV columns |
| cost | Basis Change | distinct until twin proves it equals CSV `Basis`; never alias blindly |
| closePrice / openPrice | Close Price / Open Price | CSV OP column |
| position / positionValue | Position / Value | CSV OP column |
| markPrice | Close Price | CSV OP column |
| costBasisMoney / costBasisPrice / fifoPnlUnrealized | Cost Basis / Cost Price / Unrealized P/L | CSV OP columns |
| side / buySell | Side / Buy/Sell | industry; CSV column |
| ibOrderID / brokerageOrderID / origOrderID | Order ID / Client Order ID / Original Order ID | FIX OrderID/ClOrdID |
| ibExecID / extExecID / exchOrderId | Execution ID / Secondary Execution ID / Exchange Order ID | FIX ExecID/SecondaryExecID |
| orderTime / orderType / orderReference | Order Time / Order Type / Order Ref | FIX / CSV family |
| isAPIOrder | Electronic Order | general; vendor-neutral |
| traderID / positionActionID / rtn | Trader ID / Position Action ID / Reported Trade Number | industry ops terms |
| transactionID / tradeID / origTransactionID | Transaction ID / Trade ID / Original Transaction ID | general |
| openCloseIndicator | Open/Close Indicator | industry |
| notes | Notes | general |
| accountId / acctAlias | Account / Account Alias | CSV column / general |
| conid / underlyingConid | Instrument ID / Underlying Instrument ID | vendor-neutral identifier |
| isin / cusip / figi / securityID(+Type) | ISIN / CUSIP / FIGI / Security ID(+Security ID Type) | ISO/industry identifiers |
| multiplier / fxRateToBase / weight / percentOfNAV | Mult / FX Rate / Weight / Weight % | CSV column / general; `Weight`=base-ccy, `Weight %`=percent of NAV |
| levelOfDetail | Detail Level | general |
| subCategory / issuerCountryCode / listingExchange | Asset Sub-Category / Issuer Country / Listing Exch | CSV FII name for exchange |
| expiry / strike / putCall / reportDate | Expiry / Strike / Put/Call / Report Date | CSV family / industry |
| balanceThreshold / tierBreak / rate / interestType / valueDate | Tier Threshold / Tier Reached / Rate / Interest Type / Value Date | money-market vocabulary |
| brokerExecutionCharge / brokerClearingCharge / thirdPartyExecutionCharge / thirdPartyClearingCharge | Execution Commission / Clearing Commission / Third-Party Execution Commission / Third-Party Clearing Commission | MiFID unbundling |
| regSection31TransactionFee / regFINRATradingActivityFee / regOther / other | Regulatory Transaction Fee / Trading Activity Fee / Other Regulatory Fees / Other | generic regulatory names, no vendor/brand tokens |
| totalCommission | Total Commission | general |
| activityCode / activityDescription / balance / debit / credit / settleDate | Activity Code / Activity Description / Balance / Debit / Credit / Settlement Date | statement-of-funds vocabulary |
| collateralPercentage / collateralAmount / feeRate / marketFeeRate / netLendFeeRate / grossLendFee / netLendFee / carryCharge / ticketCharge | Collateral % / Collateral Amount / Fee Rate / Market Fee Rate / Net Lending Rate / Gross Lending Fee / Net Lending Fee / Carry Charge / Ticket Charge | securities-lending industry |
| borrowFeeRate / borrowFee | Borrow Rate / Borrow Fee | industry |
| realizedPnl / commisionsAndTax / markPrice (OptionEAE) | Realized P/L / Fees and Taxes / Close Price | vendor typo never propagates |
| mtmMTD / mtmYTD / realST* / realLT* / realizedPnl* | Mark-to-Market MTD/YTD, Realized S/T MTD/YTD, Realized L/T MTD/YTD, Realized P/L MTD/YTD | CSV M&YTD columns |
| startingCash/endingCash/commissions/… (wide cash items) | per D6a EAV labels | see unfold |

Unmapped attributes keep their Title-Cased camel words and surface in
`files()` — an audit step (S5) sweeps them to zero on the observed
vocabulary before the release step.

### D6 — value and shape adaptation, in the decoder, table-driven

- **D6a wide→long**: `InterestAccruals` unfolds to the CSV EAV shape
  (`Currency, Field, Value` via the existing aliases) — one row per
  currency × data-bearing attribute, Field label = D5 name. `CashReport`
  unfolds to the CSV's per-item rows: attribute `<item>` → item label
  (D5), period/scope suffix attributes (`*MTD`, `*YTD`, `*Sec`, `*Com`)
  map onto the CSV's bucket columns (`Month to Date`, `Year to Date`,
  `Securities`, `Currency Summary`) with `Futures`/`Paxos` left absent;
  item label and bucket map live in the same frozen `flexmap.rs` table.
- **D6b dates/times**: compact `YYYYMMDD` → `YYYY-MM-DD`;
  `YYYYMMDD;HHMMSS` → `YYYY-MM-DD, HH:MM:SS` (fixture form). Money/percent
  cells pass through untouched for `dec`.
- **D6c dates.rs**: `stated_period` additionally accepts compact endpoints
  (both sides `YYYYMMDD` or ISO), vectors in the step; every other
  function unchanged.

### D7 — statement block = file unit

The decoder auto-commits the current file unit at each statement-block
close, so a consolidated XML yields one `FileSummary` per account
(`files()` is already a slice; CSV one-file-one-summary is unchanged). A
unit commits only if it saw meta or rows; an explicit `end_file()` commits
nothing extra when the last unit was auto-committed (one flag on Session;
CSV `end_file`-pushes-empty behavior is preserved exactly). Targets key
accounts off the row `Account` cells (present on every XML row), which is
the existing row-level pattern — no target reads statement meta for
account identity.

### D8 — fields grow additively within a section

The section's field list starts from the map's canonical prefix (known
names in table order), then appends unseen attribute names as rows arrive;
rows already dispatched are unaffected because dispatch is synchronous
with the row's own list state (`RowRef` positional+name lookup holds per
row). `SectionSummary.fields` ends as the union — deterministic per
document. The frozen-layout instinct from fineness does NOT apply here:
sparse attributes make first-seen order a subset, and any parser that
freezes the column set at first sight loses data.

### D9 — the contract test: CSV/XML twins

`tests/fixtures/` gains `flex_sample.xml` — a synthetic XML **twin** of
`activity_sample.csv` (same synthetic numbers/ids/symbols, both formats
hand-built by the S2 step author) and a twin of one multi-section real
shape (two statement blocks, sparse attributes, one wide→long section, one
template-only section). New vector `tests/vectors/flex_stream.json` pins
the full report from the XML twin; a Rust parity test feeds both twins and
asserts the **projected** reports are byte-identical (projection = keep
only the CSV twin's field names per section; XML-only extras are pinned
separately by a section-summary vector). The parity test is the plan's
definition of "same output field names as CSV". Existing vectors stay
byte-identical across every commit (CSV path is a no-op change).

### D10 — where the vocabulary lives

`src/flexmap.rs`: const tables (section map; per-section attribute→name;
cash-item unfold; date-form rules reference). Provenance comment states
"element/attribute vocabulary of the vendor's published export schema,
audited against in-place structural inspection; no statement values".
Generated once by the structural probe (kept OUTSIDE the repo), reviewed
by hand against D5, then frozen; additions follow D5's ladder.

### D11 — non-goals (this plan)

No new targets over the XML-only sections (statement-of-funds, FIFO,
unbundled commissions, tiered interest, NAV-component series are follow-on
plans that consume the canonical sections). No base-currency meta from
XML (absent from statement attributes; per-row `FX Rate` exists instead —
the `fx` core service's CSV-section source is unchanged). No ABI/header/
binding source changes, no `session_open` variant, no format parameter.
No new dependency. No change to CSV behavior, targets, or output keys.

## Steps (one commit each)

1. **dates compact endpoints** — `stated_period` + vectors; no XML yet.
2. **`xml.rs`** — FSM + unit tests (entities, BOM, CRLF inside markup,
   comments/CDATA skipped, self-closing, malformed → `bad`, chunk
   invariance). Pure decoder, no Session wiring.
3. **Session wiring** — `Feeder` enum, detection + stickiness, statement-
   boundary file units (D7), synthesized Header/Data/meta records
   (D3, minimal projection, raw names); tests: feeds a 2-block synthetic
   XML, `files()` length/counters, chunk invariance, CSV no-regression.
4. **`flexmap.rs` + projection** — apply D4/D5/D6 in the decoder; twins +
   parity test + `flex_stream.json` vector.
5. **Vocabulary sweep** — unmapped-attribute audit to zero over observed
   vocabulary; wide→long cash item table completed; fallback-count test
   asserts zero unmapped names on the twins.
6. **Bindings + docs** — confirm all four binding suites run the new
   vector (fixtures are fed as opaque bytes — expected zero binding
   source changes, proven by `git show --stat`); `docs/src/architecture.md`
   gets the decoder-seam diagram + XML note; README feature line; version
   note only (release is operator's cadence).

## Verification gates

- Per commit: `cargo fmt --all --check`, `cargo clippy --workspace
  --all-targets -D warnings`, `cargo test --workspace`,
  `scripts/c-smoke.sh`; existing vectors byte-identical (parity test).
- Final: all four binding suites (python wheel-smoke included) run the
  full vectors dir; staged-diff sweep for account-shape tokens and long
  digit runs (synthetic fixture ids follow the reserved `AAA…` pattern
  only); grep the diff for any string quoted from live statement content
  — the only vendor strings permitted are schema element/attribute names.
- Live check (outside the repo, operator-run, structure-only): feed the
  real pulls through a scratch `Session` and assert `bad == 0`, every
  statement block yields a `FileSummary`, and the unmapped-name list is
  empty — counts and names only, never values, nothing stored in the repo.
