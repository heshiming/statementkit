# Go binding — implemented (cgo)

`statementkit.go` links the static library through cgo with `${SRCDIR}`-
relative flags, so a plain `go test ./...` works right after
`cargo build --release -p statementkit-c`:

```go
statementkit.Version() // "0.3.2"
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

Distribution: `go get github.com/heshiming/statementkit/bindings/go`
fetches the module (header included). The static library is not in the
module zip: build it with `cargo build --release -p statementkit-c` and
export `CGO_LDFLAGS=-L<dir containing libstatementkit_c.a>` when
building your app (CGO enabled).
