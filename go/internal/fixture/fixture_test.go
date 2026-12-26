package fixture

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func write(t *testing.T, name, text string) string {
	t.Helper()
	p := filepath.Join(t.TempDir(), name)
	if err := os.WriteFile(p, []byte(text), 0o600); err != nil {
		t.Fatal(err)
	}
	return p
}

func TestMismatchNamed(t *testing.T) {
	p := write(t, "numread.out", "FREE|1.5|3FF8000000000001\n")
	err := Each(p, 2, func(l Line) error {
		f := l.Fields(0)
		return Check(l, "3FF8000000000000", f[2])
	})
	if err == nil || !strings.Contains(err.Error(), "numread.out:1") {
		t.Fatalf("want an error naming numread.out:1, got %v", err)
	}
}

func TestBadFixtureError(t *testing.T) {
	missing := filepath.Join(t.TempDir(), "gone.out")
	if _, err := Read(missing, 1); err == nil || !strings.Contains(err.Error(), "gone.out") {
		t.Errorf("missing file: got %v", err)
	}
	bad := write(t, "bad.out", "FREE|1|2\nno bar here\n")
	if _, err := Read(bad, 1); err == nil || !strings.Contains(err.Error(), "bad.out:2") {
		t.Errorf("malformed file: got %v", err)
	}
	empty := write(t, "empty.out", "")
	if _, err := Read(empty, 1); err == nil || !strings.Contains(err.Error(), "empty.out") {
		t.Errorf("empty file: got %v", err)
	}
}

func TestReadGood(t *testing.T) {
	p := write(t, "ok.out", "A|b|c\nD|e|f\n")
	n := 0
	if err := Each(p, 2, func(l Line) error { n++; return nil }); err != nil || n != 2 {
		t.Fatalf("n=%d err=%v", n, err)
	}
}
