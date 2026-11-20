// Package statementkit is a cgo binding over statementkit's C ABI.
//
// Build: cargo build --release -p statementkit-c (the static library is
// linked from ../../target/release via ${SRCDIR}-relative flags).
package statementkit

/*
#cgo CFLAGS: -I${SRCDIR}/../../crates/statementkit-c/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libstatementkit_c.a -lm -ldl -lpthread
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
