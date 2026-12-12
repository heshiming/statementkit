# C

Baseline consumer of the C ABI. Header:
`crates/statementkit-c/include/statementkit.h`.

## Build the library

```sh
cargo build --release -p statementkit-c
# -> target/release/libstatementkit_c.a and .so
```

## Streaming session

One streaming session reads every supported input: Interactive
Brokers activity-statement CSV and Flex XML exports and the
portfolio-analysis export CSV. Read a statement
file, feed its bytes, take the report; the format is detected from
each file's first bytes, so the calls are identical for all of them.

```c
#include "statementkit.h"
#include <stdio.h>
#include <stdlib.h>

FILE *f = fopen("statement.csv", "rb");
if (f == NULL) { perror("statement.csv"); return 1; }
fseek(f, 0, SEEK_END);
long size = ftell(f);
rewind(f);
unsigned char *data = malloc(size);
if (fread(data, 1, size, f) != (size_t)size) { return 1; }
fclose(f);

SkSession *s = NULL;
char err[256];
const char *names[] = { "income", "trades" };
const char *tickers[] = { "ABC" };
if (sk_session_open(&s, names, 2, tickers, 1, err, sizeof err) != SK_OK) {
    fprintf(stderr, "%s\n", err);   /* unknown target: SK_INVALID */
    return 1;
}
sk_session_feed(s, data, size);              /* feed byte chunks of one file */
sk_session_end_file(s);                           /* next feed starts the next file */

size_t len;
sk_session_report_len(s, &len);
char *buf = malloc(len + 1);
sk_session_report(s, buf, len + 1);          /* compact JSON, NUL-terminated */
puts(buf);
free(buf);                      /* the buffer is yours; the library
                                   owns nothing you keep here */
sk_session_close(s);
free(data);
```

(Link flags as in `scripts/c-smoke.sh`:
`-I crates/statementkit-c/include target/release/libstatementkit_c.a
-lm -ldl -lpthread`.)

A Flex XML export (`tests/fixtures/flex_sample.xml`, the synthetic
fixture every binding runs against) goes through the same calls:
`fopen` the XML file, feed its bytes, take the report.

## Selected extractors

One session over three targets, fed the synthetic monthly fixtures
from `tests/fixtures/` (your app feeds its own statement bytes). With
`n_tickers = 0` there is no ticker selection:

```c
const char *names[] = { "income", "dividends", "trades" };
const char *files[] = { "income_m1.csv", "dividends_m1.csv", "trades_m1.csv" };
SkSession *s = NULL;
char err[256];
if (sk_session_open(&s, names, 3, NULL, 0, err, sizeof err) != SK_OK) {
    fprintf(stderr, "%s\n", err);
    return 1;
}
for (int i = 0; i < 3; i++) {
    char path[128];
    snprintf(path, sizeof path, "tests/fixtures/%s", files[i]);
    size_t size;
    unsigned char *data = read_all(path, &size);   /* fopen/fread as above */
    sk_session_feed(s, data, size);
    sk_session_end_file(s);                                  /* next feed = next file */
    free(data);
}
size_t len;
sk_session_report_len(s, &len);
char *buf = malloc(len + 1);
sk_session_report(s, buf, len + 1);   /* compact JSON, one fragment per target */
puts(buf);
free(buf);
sk_session_close(s);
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

Rules that matter in C: full list in
[C ABI](../architecture.md#c-abi): nothing the
library returns is to be freed by the caller, out-params are valid only
on `SK_OK`, and a Rust panic arrives as `SK_PANIC`, never as an unwind.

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
## Reference consumer

`scripts/c-smoke.sh` links `crates/statementkit-c/tests/smoke.c`
against the static library, runs it, and is part of CI. It is the
minimal known-good link line.
