# **statementkit**

Parse brokerage statement content into actionable knowledge and numbers.
A library for upper applications: a pure Rust core, a stable C ABI, and
thin bindings for other languages on top.

All parsing and derivation logic lives in the Rust core and nowhere else.
A binding that re-implements logic, or behaves differently from another
binding, is a bug; every binding runs the same shared test vectors.

## At a glance

- Version 0.3.3: streaming session over 35 named statement targets
  with standardized output fields, optional ticker selection, and
  caller-declared knobs (`"risk-ratios?rf=0.03"`).
- Supported inputs: **Interactive Brokers activity-statement CSV** exports
  and **FLEX XML** exports. The parsing entry point is the same for both (one streaming
  session, one `feed`), and each file's format is
  detected from its first bytes.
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
tests/fixtures/          synthetic mock statement CSVs and FLEX XML
```

## Status

The API is `0.x`: expect additive changes. The C ABI discriminant
values and the status-code contract are stable; see
[Architecture](architecture.md#c-abi).
Numeric handling is moving to an exact decimal type.

- [Quick start](quickstart.md) installs the library in every language
  and points at your first session.
- Start with [Architecture](architecture.md) to see where logic lives.
- [Extractors](extractors.md) covers the 32 pluggable targets: what each
  one is for, which statement cadence it reads, and an example output.
- [API references](references.md) links the per-ecosystem reference
  docs; this site covers concepts and guides, not signatures.
