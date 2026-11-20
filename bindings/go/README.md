# Go binding — implemented (cgo)

`statementkit.go` links the static library through cgo with `${SRCDIR}`-
relative flags, so a plain `go test ./...` works right after
`cargo build --release -p statementkit-c`:

```go
statementkit.Version() // "0.2.0"
```

Streaming session over named targets (ticker selection optional):

```go
data, err := os.ReadFile("statement.csv") // the library opens no files
if err != nil { panic(err) }
s, err := statementkit.NewSession([]string{"income", "trades"}, []string{"ABC"})
if err != nil { panic(err) } // unknown target: error carries the ABI message
defer s.Close()
s.Feed(data)
s.EndFile()
text, err := s.Report() // compact JSON; decode with json.Number for exact text
```

Sentinels: `ErrEmpty`, `ErrInvalid`, `ErrPanic`, `ErrNullInput`
(unreachable — the Go shells never pass NULL).

Test: `go test ./...` (shared vectors from `tests/vectors/`).

Distribution note: consumers need CGO and the static lib present at the
relative path, or a packaging step bundling `libstatementkit_c.a`; the
module path is local until the public repo URL exists.
