// Package statementkit is a cgo binding over statementkit's C ABI.
//
// Build: cargo build --release -p statementkit-c. In-repo, the static
// library links from ../../target/release via ${SRCDIR}-relative flags.
// From the public module the library is absent (build artifacts are not
// in the module zip), so export CGO_LDFLAGS=-L<dir containing
// libstatementkit_c.a> when building. The header ships in include/,
// kept byte-identical to the ABI header by a gate in
// scripts/bindings-test.sh.
package statementkit

/*
#cgo CFLAGS: -I${SRCDIR}/include
#cgo LDFLAGS: -L${SRCDIR}/../../target/release -Wl,-Bstatic -lstatementkit_c -Wl,-Bdynamic -lm -ldl -lpthread
#include "statementkit.h"
#include <stdlib.h>
*/
import "C"

import "errors"

var (
	ErrEmpty     = errors.New("statementkit: empty input")
	ErrInvalid   = errors.New("statementkit: invalid number")
	ErrPanic     = errors.New("statementkit: panic caught at the FFI boundary")
	ErrNullInput = errors.New("statementkit: null input")
)

// Version is the library version, e.g. "0.1.0".
func Version() string {
	return C.GoString(C.sk_version())
}
