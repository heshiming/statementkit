# Architecture

```text
            Rust core            C ABI                 bindings
        ┌───────────────┐   ┌──────────────┐   ┌─────────────────────┐
        │ statementkit  │──▶│ statementkit-c│──▶│ python   (ctypes)   │
        │ pure functions│   │ repr(C) status│   │ node     (raw WASM) │
        │ no I/O        │   │ out-params    │   │ java     (FFM)      │
        │ no FFI types  │   │ catch_unwind  │   │ go       (cgo)      │
        └───────────────┘   └──────────────┘   │ C      (header)     │
                                               └─────────────────────┘
```

## The core (`crates/statementkit`)

Pure functions only: no I/O, no FFI types, no thread state. Everything
that decides what a number or a statement row *means* lives here and
nowhere else. Streaming entry points take caller-fed byte chunks; the
crate never opens a file itself.

## C ABI

The `crates/statementkit-c` crate is the single stable boundary every
binding rides on, so its rules are the library's rules. `#[repr(C)]`
status enums are the only error channel, results arrive through
out-parameters, and `catch_unwind` at every entry point surfaces a
Rust panic as `SK_PANIC`, never as an unwind into C. The header
`crates/statementkit-c/include/statementkit.h` is a hand-maintained
mirror of the Rust crate.

### Status codes

Every entry point returns a status. `SK_OK` (0) means success; any
other value means the out-parameter must not be read.

| Code | Value | Meaning |
|------|-------|---------|
| `SK_NULL_INPUT` | 1 | a pointer argument was NULL |
| `SK_EMPTY` | 2 | input empty after trimming (reserved; no current entry point returns it) |
| `SK_INVALID` | 3 | input not a finite bare number; unknown target name; out-buffer too small |
| `SK_PANIC` | 4 | a Rust panic was caught at the boundary |

The discriminant values are contractual: they are an ABI break if
changed. Bindings map these codes onto idiomatic errors (Python
exceptions, Java exceptions, Go sentinel errors).

### Ownership and nulls

- Nothing returned by the library is to be freed by the caller.
  Version strings and report buffers are library-owned.
- Input and out-params may not be NULL; a NULL is `SK_NULL_INPUT`,
  not a crash.
- The session handle is opaque; destroy it only with sk_session_close
  (a NULL argument is a no-op `SK_OK`).

### Streaming session

A session parses caller-fed bytes for a selection of named targets;
the library opens no files itself.

```text
sk_session_open ─▶ sk_session_feed* ─▶ sk_session_end_file ─▶ (more files…) ─▶ report ─▶ sk_session_close
```

- **Open.** sk_session_open takes target names, and optionally a ticker
  selection; with tickers, the report carries a `filter` fragment. On
  success `*out` is a live session; on failure `*out` is NULL and, if
  `err != NULL`, the message is written into `err` (NUL-terminated,
  truncated to fit). An unknown target name is `SK_INVALID`. Target names
  may carry scalar knobs (`"risk-ratios?rf=0.03"`); a bad spec, an unknown
  knob, or an out-of-limit value is also `SK_INVALID`.
- **Feed.** sk_session_feed takes a byte chunk of the current file; an
  incomplete trailing line carries over to the next chunk.
- **End file.** sk_session_end_file closes the current file; the next feed
  starts the next file.
- **Report.** Compact JSON with unquoted numeric literals, carrying
  the file count, one fragment per target, and the pull `meta` block
  (per-unit accounts, period bounds and generation time): in two calls: sk_session_report_len for the byte length, then sk_session_report into a
  buffer of at least `len + 1` bytes (result is NUL-terminated). Too
  small a capacity is `SK_INVALID` with the buffer untouched.
ffer of at least `len + 1` bytes (result is NUL-terminated). Too
  small a capacity is `SK_INVALID` with the buffer untouched.
- **Destroy.** sk_session_close releases the session.

### Ingest formats and the decoder seam

The first content byte of a file selects the decoder and stays sticky
until the file ends: `<` (after BOM and whitespace) means **Flex XML**,
anything else means CSV. Both decoders meet at one seam (the same
`section | row-type | cells…` row protocol the CSV files already
carry), so the session's section bookkeeping, counters, meta and
targets are format-blind past that point.

```text
feed bytes ─▶ feeder (CSV lines │ XML byte FSM)
                 │  flexmap: frozen element/attribute vocabulary
                 ▼
        section | row type | cells…   (one row protocol)
                 ▼
        session sections ─▶ targets ─▶ report
```

In the XML leg the FSM is resumable (any chunk split yields the same
report); malformed elements count into `bad_rows`; one
`FlexStatement` block is one file unit: its statement attributes
become the `Statement` meta rows, including a synthesized `Period`.
Wide XML sections (cash report, accruals, NAV) unfold to the long
CSV-twin shape; every element and attribute name resolves through the
frozen tables in `flexmap.rs`, with a visible Title-Cased fallback for
vocabulary the vendor adds later.

In bindings this lifecycle becomes idiomatic objects (Python
`Session` as a context manager, Java `Session` as `AutoCloseable`, Go
`s.Close()`), always with the same semantics.

## The bindings (`bindings/*`)

Thin shells. A binding marshals data across the boundary and maps
status codes onto idiomatic errors for its language. It never
re-implements parsing or derivation. Behavioral difference between two
bindings is a bug, and the shared vectors in `tests/vectors/` are the
drill that catches it; see [Test vectors](vectors.md).

| Binding | Mechanism | Why |
|---------|-----------|-----|
| C       | header + static/shared lib | the baseline every other layer rides on |
| Python  | ctypes | zero dependencies; native lib bundled in wheels |
| Node    | raw WASM | zero npm deps, zero native toolchain for users |
| Java    | Panama FFM (JDK 22+) | no JNI, no codegen; natives embedded in the jar |
| Go      | cgo over the static lib | plain `go test ./...` from the repo |

