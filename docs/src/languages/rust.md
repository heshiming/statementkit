# Rust

```sh
cargo add statementkit
```

Full API reference: [docs.rs/statementkit](https://docs.rs/statementkit).

## Decimals

```rust
use statementkit::Dec;

let d = Dec::parse("12.25")?;   // money path: exact decimal
assert_eq!(d.to_text(), "12.25");
```

`Dec` is the exact decimal money type.

## Streaming session

```rust
use statementkit::{Session, target_names};

println!("{:?}", target_names());       // available statement targets

let mut s = Session::open_selected(&["income", "trades"], &["ABC"])?;

let data = std::fs::read("statement.csv")?; // the library opens no files
s.feed(&data);                              // caller-fed bytes
s.end_file();                               // next feed is the next file

let text: String = s.report_text();     // compact JSON, unquoted numbers
let value = s.report();                 // structured Value
```

`Session::open(&names)` skips the ticker selection; the selected form
carries a `filter` fragment in the report. Per-file summaries are
available via `s.files()`. The crate is pure: no I/O, no FFI types,
no network.
