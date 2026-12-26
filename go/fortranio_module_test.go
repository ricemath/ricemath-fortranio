package fortranio

import (
	"os"
	"strings"
	"testing"
)

func TestModuleFile(t *testing.T) {
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	s := string(data)
	if !strings.Contains(s, "module github.com/ricemath/ricemath-fortranio/go\n") {
		t.Errorf("module path wrong: %q", s)
	}
	if !strings.Contains(s, "\ngo 1.24\n") {
		t.Errorf("go version wrong: %q", s)
	}
}
