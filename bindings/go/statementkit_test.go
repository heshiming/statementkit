// Version sanity test; the shared stream vectors run in stream_test.go.
package statementkit

import (
	"strings"
	"testing"
)

func TestVersion(t *testing.T) {
	v := Version()
	if len(v) < 5 || strings.Count(v, ".") != 2 {
		t.Fatalf("Version() = %q", v)
	}
}
