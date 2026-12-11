# Welcome to statementkit

**statementkit** parses brokerage statement content into actionable
knowledge and numbers. A library for upper applications: a pure Rust
core, a stable C ABI, and thin bindings for other languages on top.

All parsing and derivation logic lives in the Rust core and nowhere else.
A binding that re-implements logic, or behaves differently from another
binding, is a bug; every binding runs the same shared test vectors.

- Version 0.7.1: the stated period return (`twr`) now arrives from all
  three encodings. Added: Flex `ChangeInNAV/@twr` as a stated rate,
  portfolio-analysis series rows (monthly rows stated, daily rows
  chained per calendar month), and records from daily curve files and
  EAV-only units that print a NAV anchor; `source` gains
  `stated_series` and `stated_chain`. Additive — existing activity
  output byte-identical, same 47 targets, output shapes and ABI
  unchanged.
- Supported inputs: **Interactive Brokers activity-statement CSV** exports,
  **Flex XML** exports, and **portfolio-analysis export CSVs**
  (performance and risk reports). The parsing entry point is the same for
  all three (one streaming session, one `feed`), and each file's format is
  detected from its first bytes (`meta.files[*].format`).
- Published: crates.io (Rust), PyPI (Python), npm (Node, raw WASM),
  Maven Central (Java, natives embedded in the jar), and a
  remotely-fetchable Go module (cgo; `go get
  github.com/heshiming/statementkit/bindings/go`).
- No network I/O, no credentials, no telemetry; checkable in a network
  namespace.
- Every fixture and example is synthetic. The library has never seen a
  real statement and ships none.

## Layout

```text
crates/statementkit      core: pure functions, no I/O, no FFI types
crates/statementkit-c    C ABI: status codes, out-params, panic-proofed
  include/statementkit.h hand-kept header; discriminants contractual
bindings/python          ctypes shim over the C ABI
bindings/node            raw-WASM npm package, TypeScript types included
bindings/java            Panama FFM, JDK 22+, no JNI
bindings/go              cgo over the static lib
tests/vectors/           shared ground-truth vectors every binding runs
tests/fixtures/          synthetic mock statement CSVs and Flex XML
```

- [Quick start](quickstart.md) installs the library in every language
  and points at your first session.
- Start with [Architecture](architecture.md) to see where logic lives.
- [Extractors](extractors.md) covers the 47 pluggable targets: what each
  one is for, which report and sections it reads, the fields it makes
  available, and an example output.
- [API references](references.md) links the per-ecosystem reference
  docs; this site covers concepts and guides, not signatures.
