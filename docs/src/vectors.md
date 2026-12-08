# Test vectors

Every binding runs the same ground-truth vectors. Behavioral
difference between bindings is a bug, and the shared vectors are the
drill that catches it.

## Layout

```text
tests/vectors/     ground-truth inputs and expected outputs
tests/fixtures/    synthetic mock statement CSVs and Flex XML (per target shape)
```

`tests/vectors/` holds `dec.tsv` for the decimal parser, `stream.json`
and `stream_filter.json` for the session lifecycle, `report_meta.json`
for the pull `meta` block, `record_account.json` for the per-record
`account` stamp of a spanning session, `flex_stream.json` for
**Flex XML** ingest, `portfolio_stream.json` for the
**portfolio-analysis export** envelope (all twelve analysis targets
over one full-section specimen), and per-topic JSON vectors (`income.json`,
`risk_series.json`, `twr.json`, `wash_sales.json`, …) for every
derivation. Fixtures are named by shape, not by any real account.

Vectors and fixtures live only in the root `tests/` tree. Binding
tests reference the root files by relative path and never hold copies;
a fixture copy inside a binding is a bug.

Vector files are UTF-8 and expected fragments are byte-exact
agreement with the report text, which carries notes verbatim
(`—`, `−`). Readers must therefore specify `encoding="utf-8"`
explicitly: a locale decode (Windows cp1252) silently garbles the
fragments and the vectors fail on that platform alone. `.gitattributes`
keeps fixtures and vectors byte-exact at checkout on every OS.

## The drill

```sh
cargo test --workspace        # core + FFI tests
scripts/c-smoke.sh            # C consumer linked against the static lib
scripts/bindings-test.sh      # python + go + node + java vs shared vectors
```

`scripts/bindings-test.sh` builds all targets and runs every binding
suite in CI (`ci.yml`) on every push and pull request.

## Adding a rule

A new parsing rule is not accepted without documented grounding in
real statement-export characteristics and synthetic test vectors in the
same change. Vectors are additive; changing an expected value is a
behavioral change and gets reviewed as one.
