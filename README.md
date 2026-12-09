<div align="center">

<img src="assets/logo.svg" width="250" alt="statementkit">

Parse brokerage statement content into actionable knowledge and numbers.

[![license](assets/badge-license.svg)](LICENSE)&nbsp;
[![docs](assets/badge-docs.svg)](https://heshiming.github.io/statementkit/)&nbsp;
[![release](assets/badge-release.svg)](https://github.com/heshiming/statementkit/releases)

`rust` · `c` · `python` · `node` · `java` · `go`

</div>

Feed it statement bytes, get a structured report. Supported inputs are
Interactive Brokers **activity-statement CSV** exports, **Flex XML**
exports, and **portfolio-analysis export CSVs** (performance and risk
reports); all three enter the same streaming session and each file's
format is detected from its first bytes. One pure Rust core does all
parsing behind a stable C ABI — every language binding is a thin shell
that re-implements nothing.

```
statement bytes ──▶ Session(["income", "trades"]) ──▶ compact JSON report
```

## Install

| language | install |
|---|---|
| `python` | `pip install statementkit` |
| `node` | `npm install statementkit` |
| `rust` | `cargo add statementkit` |
| `java` | `io.github.heshiming:statementkit:0.5.1` · JDK 22+, natives embedded |
| `go` | `go get github.com/heshiming/statementkit/bindings/go` · build the static lib first (see docs) |
| `c` | link `libstatementkit_c.a` against `include/statementkit.h` |

The API is `0.x`: expect additive changes.

## Example

Statements (CSV or Flex XML — same call):

```python
from statementkit import Session

with Session(["income", "trades"]) as s:
    s.feed(open("statement.csv", "rb").read())
    s.end_file()
    print(s.report())   # compact JSON, numeric literals unquoted
```

Portfolio-analysis export CSVs (holdings, return/growth series, risk
measures, attribution) go through the same session:

```python
with Session(["holdings", "return-series", "risk-measures"]) as s:
    s.feed(open("analysis.csv", "rb").read())
    s.end_file()
    print(s.report())   # format stamped ibkr-portfolio-csv in meta
```

The same session exists in C, Rust, Node, Go and Java — see the
[language guides](https://heshiming.github.io/statementkit/languages/rust.html).
47 named extractor targets — from `income` and `trades` on statements to
`holdings` and `risk-measures` on analysis exports, plus measure
targets parameterized by caller-declared knobs
(`"risk-ratios?rf=0.03"`) — are catalogued with real example output and
a fields-by-report map in the
[extractor reference](https://heshiming.github.io/statementkit/extractors.html).

## Guarantees

- **Exact decimals** — money is `Dec`; a binary float never carries a money value.
- **No network, ever** — no I/O, no credentials, no telemetry; checkable in a network namespace.
- **Panic-proof FFI** — `catch_unwind` at every entry point; `SK_PANIC` as the last-resort status.
- **One behavior across bindings** — every suite runs the same shared vectors in `tests/vectors/`; a difference between bindings is a bug by definition.

## Layout

```
crates/statementkit            pure Rust core: all parsing, no I/O, no FFI types
crates/statementkit-c          C ABI: status codes, out-params, panic-proofed
bindings/{python,node,java,go} thin shells over the C ABI or a native bridge
tests/vectors/                 shared ground-truth vectors every binding runs
docs/                          mdBook site; src is the source of truth
```

## Develop

```sh
cargo test --workspace        # core unit + integration + FFI tests
scripts/c-smoke.sh            # build static lib, compile and run the C smoke
scripts/bindings-test.sh      # python + go + node + java suites vs shared vectors
```

## License

Apache-2.0. See [LICENSE](LICENSE).

Independent tool. Not affiliated with or endorsed by Interactive Brokers
LLC.
