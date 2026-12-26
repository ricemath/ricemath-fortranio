package fortranio

import (
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

const generator = "../tools/gen_go_tables.py"

func TestGeneratedTablesCurrent(t *testing.T) {
	out, err := exec.Command("python3", "-I", generator, "--stdout").Output()
	if err != nil {
		t.Fatalf("generator failed: %v", err)
	}
	have, err := os.ReadFile("spec_tables.go")
	if err != nil {
		t.Fatal(err)
	}
	if string(out) != string(have) {
		t.Fatal("go/spec_tables.go differs from the generator output; run tools/gen_go_tables.py --write")
	}
	if len(SpecHeadings["number.md"]) == 0 {
		t.Error("table has no headings for number.md")
	}
}

func TestTableDriftFails(t *testing.T) {
	have, err := os.ReadFile("spec_tables.go")
	if err != nil {
		t.Fatal(err)
	}
	copyPath := filepath.Join(t.TempDir(), "spec_tables.go")
	run := func() error {
		return exec.Command("python3", "-I", generator, "--check", copyPath).Run()
	}
	if err := os.WriteFile(copyPath, have, 0o600); err != nil {
		t.Fatal(err)
	}
	if err := run(); err != nil {
		t.Fatalf("check fails on an equal table: %v", err)
	}
	drift := strings.Replace(string(have), "# number", "# numbers", 1)
	if drift == string(have) {
		t.Fatal("test could not change the table")
	}
	if err := os.WriteFile(copyPath, []byte(drift), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := run(); err == nil {
		t.Fatal("check passes on a changed table")
	}
}
