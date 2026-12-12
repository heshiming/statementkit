# Java

Maven Central:

```xml
<dependency>
  <groupId>io.github.heshiming</groupId>
  <artifactId>statementkit</artifactId>
  <version>0.7.2</version>
</dependency>
```

Panama FFM, JDK 22+. No JNI, no codegen. The jar embeds
`libstatementkit_c` for linux-x86_64, linux-aarch64 and
windows-x86_64 and extracts the right one at class-load.

## Streaming session

One streaming session reads every supported input: Interactive
Brokers activity-statement CSV and Flex XML exports and the
portfolio-analysis export CSV. `feed` takes
file bytes and each file's format is detected from its first bytes,
so the reader is the same for all of them; only the bytes differ.

```java
try (var s = new StatementKit.Session(new String[] {"income", "trades"},
                                      new String[] {"ABC"})) {
    s.feed(Files.readAllBytes(Path.of("statement.csv")));
    s.endFile();
    String text = s.report(); // compact JSON; numeric literals unquoted
}
```

The ticker array may be omitted for no selection; the selected form's
report carries a `filter` fragment.

A Flex XML export (the synthetic fixture in `tests/fixtures/`) feeds
the same session through the same calls:

```java
try (var s = new StatementKit.Session(new String[] {"trades"},
                                      new String[0])) {
    s.feed(Files.readAllBytes(Path.of("tests/fixtures/flex_sample.xml")));
    s.endFile();
    String text = s.report();
}
```

## Selected extractors

One session over three targets, fed the synthetic monthly fixtures
from `tests/fixtures/` (your app feeds its own statement bytes):

```java
try (var s = new StatementKit.Session(
        new String[] { "income", "dividends", "trades" },
        new String[0])) {  // empty ticker array: no selection
    for (String name :
            new String[] { "income_m1", "dividends_m1", "trades_m1" }) {
        s.feed(Files.readAllBytes(Path.of("tests/fixtures/" + name + ".csv")));
        s.endFile();
    }
    String text = s.report(); // one pass, three fragments
}
```

The report carries one fragment per target. Excerpts below; `...`
marks elided tails, account numbers are relabeled per the
[Extractors](../extractors.md) convention, which also gives field
meanings.

**income**: posted income per account-year, accruals beside it,
never merged:

```json
{
  "account_years": [
    { "account": "UXXXXXXX", "year": "2026", "dividends": 1667, "...": "..." },
    "..."
  ],
  "accruals": { "dividend_gross": 4500, "dividend_withholding": -550, "dividend_net": 3950, "...": "..." }
}
```

**dividends**: dividend calendar keyed by pay date, with a
trailing-12-month run rate:

```json
{
  "calendar_view": "accrual (pay date)",
  "net_by_pay_month": [
    { "month": "2025-03", "net": 400 },
    { "month": "2025-04", "net": 400 },
    { "month": "2026-03", "net": 1620 },
    { "month": "2026-06", "net": 1530 }
  ],
  "trailing_12m": { "months": 2, "net": 3150, "run_rate_monthly": 262.5 },
  "...": "..."
}
```

**trades**: fills deduplicated and FIFO-matched; hold percentiles
and realized P/L over close rows only:

```json
{
  "blocks": 5,
  "fills": 14,
  "transfers": 1,
  "marker_close_rows": 1,
  "closes_matched": 5,
  "closes_censored": 1,
  "hold_seconds": { "p25": 14400, "p50": 54300, "p75": 86400, "p90": 974400, "same_day_share": 0.4 },
  "...": "...",
  "realized_pnl": { "close_rows": 4, "total": -1185, "identity_ok": 4, "identity_bad": 0, "open_rows_with_pnl": 1 }
}
```

## Portfolio-analysis CSV

The same calls parse the portfolio-analysis export: feed its bytes and
the fragments are keyed by target name, with the detection surfaced as
`meta.files[*].format = "ibkr-portfolio-csv"`. One file covers a whole
analysis window, so these targets are as-of snapshots, stamped series
and period roll-ups rather than per-event rows; statement targets fed
an analysis file simply render their empty shapes, except
`nav-series`, which carries the export's NAV point series, and `twr`,
which consolidates the export's own stated period returns. The binding suites
run the shared `portfolio_stream.json` envelope over the full-section
synthetic specimen, so a binding that reads the export differently
from Rust fails CI.
Portfolio exports print at two frequencies, told apart by
`meta.files[*].frequency`: monthly files carry one series row per
period, daily files one per business day; the shared
`portfolio_daily.json` envelope pins the daily record shapes.
## Library discovery

`$STATEMENTKIT_LIB` (path to the `.so`/`.dll`) overrides; else the
jar-embedded native; else `libstatementkit_c` on `java.library.path`
(absolute path required).
