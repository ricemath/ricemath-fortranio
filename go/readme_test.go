package fortranio

import (
	"os"
	"strings"
	"testing"
)

// TestUserPageSections checks that go/README.md holds each section, and that
// each public function of the package has a heading on the page.
func TestUserPageSections(t *testing.T) {
	data, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	page := string(data)
	for _, h := range []string{
		"## What it does", "## Install", "## Example", "## Errors",
		"## Functions", "## Not ported", "## Release notes",
	} {
		if !strings.Contains(page, "\n"+h+"\n") {
			t.Errorf("missing section %q", h)
		}
	}
	if !strings.Contains(page, "github.com/ricemath/ricemath-fortranio/go") || !strings.Contains(page, "go 1.24") {
		t.Error("install section lacks the module path or the Go version")
	}
	names, err := goFunctions(".")
	if err != nil {
		t.Fatal(err)
	}
	for name := range names {
		if !strings.Contains(page, "`"+name+"(") {
			t.Errorf("function %s is not on the page", name)
		}
	}
}
