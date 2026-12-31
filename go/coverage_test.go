package fortranio

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"testing"
)

// notPorted names each Rust public function that has no Go function, with the
// reason. It is empty: compare, unformatted files and capture are ported, so a
// missing function fails the test.
var notPorted = map[string]string{}

var rustPubFn = regexp.MustCompile(`(?m)^pub (?:const )?fn ([a-z0-9_]+)`)

// rustFunctions lists the top-level public functions of the Rust crate.
func rustFunctions(root string) ([]string, error) {
	var names []string
	err := filepath.WalkDir(root, func(p string, d os.DirEntry, err error) error {
		// Generated forms follow the plain function in language port tasks.
		if err == nil && d.IsDir() && d.Name() == "generated" {
			return filepath.SkipDir
		}
		if err != nil || d.IsDir() || !strings.HasSuffix(p, ".rs") {
			return err
		}
		data, err := os.ReadFile(p)
		if err != nil {
			return err
		}
		for _, m := range rustPubFn.FindAllStringSubmatch(string(data), -1) {
			names = append(names, m[1])
		}
		return nil
	})
	sort.Strings(names)
	return names, err
}

// goFunctions lists the exported package-level functions of the Go package.
func goFunctions(dir string) (map[string]bool, error) {
	fset := token.NewFileSet()
	pkgs, err := parser.ParseDir(fset, dir, func(fi os.FileInfo) bool {
		return !strings.HasSuffix(fi.Name(), "_test.go")
	}, 0)
	if err != nil {
		return nil, err
	}
	out := map[string]bool{}
	for _, pkg := range pkgs {
		for _, f := range pkg.Files {
			for _, decl := range f.Decls {
				if fn, ok := decl.(*ast.FuncDecl); ok && fn.Recv == nil && fn.Name.IsExported() {
					out[fn.Name.Name] = true
				}
			}
		}
	}
	return out, nil
}

func goName(rust string) string {
	var b strings.Builder
	for _, part := range strings.Split(rust, "_") {
		if part != "" {
			b.WriteString(strings.ToUpper(part[:1]) + part[1:])
		}
	}
	return b.String()
}

// missing returns the Rust functions that have neither a Go function nor a reason.
func missing(rust []string, have map[string]bool, reasons map[string]string) []string {
	var out []string
	for _, r := range rust {
		if have[goName(r)] {
			continue
		}
		if reasons[r] == "" {
			out = append(out, r)
		}
	}
	return out
}

func TestRustPublicFunctionsCovered(t *testing.T) {
	rust, err := rustFunctions("../src")
	if err != nil {
		t.Fatal(err)
	}
	if len(rust) < 20 {
		t.Fatalf("found only %d Rust public functions", len(rust))
	}
	have, err := goFunctions(".")
	if err != nil {
		t.Fatal(err)
	}
	if m := missing(rust, have, notPorted); len(m) > 0 {
		t.Errorf("Go has no function and the list gives no reason for: %v", m)
	}
	known := map[string]bool{}
	for _, r := range rust {
		known[r] = true
		if have[goName(r)] && notPorted[r] != "" {
			t.Errorf("%s is ported but the list still gives a reason", r)
		}
	}
	for name := range notPorted {
		if !known[name] {
			t.Errorf("list names %s, which is not a Rust public function", name)
		}
	}
	page, err := os.ReadFile("../docs/pages/functions.md")
	if err == nil {
		for name, reason := range notPorted {
			if strings.Contains(string(page), "`"+name+"`") && !strings.Contains(string(page), reason) {
				t.Logf("page text for %s differs from the reason in this test", name)
			}
		}
	}
}

func TestMissingFunctionFails(t *testing.T) {
	have := map[string]bool{"ParseRealFree": true}
	got := missing([]string{"parse_real_free", "brand_new_fn"}, have, map[string]string{})
	if fmt.Sprint(got) != "[brand_new_fn]" {
		t.Fatalf("want [brand_new_fn], got %v", got)
	}
	if got := missing([]string{"brand_new_fn"}, have, map[string]string{"brand_new_fn": "later"}); len(got) != 0 {
		t.Fatalf("a named reason must pass, got %v", got)
	}
}

func TestRustFunctionReaderSkipsOnlyGeneratedFolders(t *testing.T) {
	root := t.TempDir()
	for _, dir := range []string{"generated", "format/generated", "handwritten"} {
		if err := os.MkdirAll(filepath.Join(root, dir), 0o700); err != nil {
			t.Fatal(err)
		}
	}
	for path, code := range map[string]string{
		"generated/forms.rs":        "pub fn alpha_ratio() {}",
		"format/generated/forms.rs": "pub fn alpha_f32() {}",
		"handwritten/forms.rs":      "pub fn handwritten_ratio() {}",
	} {
		if err := os.WriteFile(filepath.Join(root, path), []byte(code), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	names, err := rustFunctions(root)
	if err != nil {
		t.Fatal(err)
	}
	if fmt.Sprint(names) != "[handwritten_ratio]" {
		t.Fatalf("reader must retain handwritten forms: %v", names)
	}
}

// TestRowFunctionsEachRequired removes each function of compare, unformatted
// and capture from the Go set in turn: the check must then name that function.
func TestRowFunctionsEachRequired(t *testing.T) {
	rust, err := rustFunctions("../src")
	if err != nil {
		t.Fatal(err)
	}
	have, err := goFunctions(".")
	if err != nil {
		t.Fatal(err)
	}
	row := []string{"compare_text", "compare_arrays", "compare_arrays_f32", "detect_layout", "parse_layout",
		"encode_header", "encode_call", "replay", "reduce", "extract"}
	for _, name := range row {
		if !have[goName(name)] {
			t.Errorf("Go has no %s", goName(name))
			continue
		}
		without := map[string]bool{}
		for k := range have {
			if k != goName(name) {
				without[k] = true
			}
		}
		if got := missing(rust, without, notPorted); len(got) != 1 || got[0] != name {
			t.Errorf("removing %s: the check names %v", name, got)
		}
	}
}
