package fortranio

import (
	"math"
	"os"
	"strings"
	"testing"
)

func readData(t *testing.T, name string) string {
	t.Helper()
	b, err := os.ReadFile(dataDir + name)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func TestCompareFormsOfGfortran(t *testing.T) {
	tight := DefaultOptions()
	tight.RelTol, tight.NaNEqual = 1e-14, true
	n := 0
	for _, line := range strings.Split(strings.TrimRight(readData(t, "compare.out"), "\n"), "\n") {
		f := strings.Split(line, "|")
		if len(f) != 5 {
			t.Fatalf("bad record %q", line)
		}
		for k := 1; k < 4; k++ {
			r := CompareText(f[0], f[k], tight)
			if !r.Equal || r.Compared != 1 {
				t.Fatalf("%s vs %s: %s", f[0], f[k], r.ToText())
			}
		}
		pd := DefaultOptions()
		pd.PrintedDigits, pd.NaNEqual = true, true
		if r := CompareText(f[0], f[4], pd); !r.Equal {
			t.Fatalf("%s vs %s: %s", f[0], f[4], r.ToText())
		}
		n++
	}
	if n != 16 {
		t.Fatalf("records %d", n)
	}
}

func TestCompareTablesAndRules(t *testing.T) {
	a, b := readData(t, "compare/table_a.txt"), readData(t, "compare/table_b.txt")
	opts := DefaultOptions()
	opts.AbsTol = 1e-9
	opts.Rules, _ = ParseRules("ignore line Date:*")
	r := CompareText(a, b, opts)
	if r.Equal || r.Outside != 1 {
		t.Fatal(r.ToText())
	}
	d := r.Differences[0]
	if d.Place.LineA != 5 || d.Place.ColumnA != 18 || d.Place.Index != 3 || d.A != "3.75000" || d.B != "3.76000" {
		t.Fatalf("%+v", d)
	}
	want := "DIFFERENT\nnumbers compared: 6; equal bits: 5; within tolerance: 0; outside tolerance: 1\n" +
		"text differences: 0; lines only in A: 0; lines only in B: 0\n"
	if !strings.HasPrefix(r.ToText(), want) || !strings.Contains(r.ToJSON(), "\"outside\":1") {
		t.Fatal(r.ToText())
	}
	rules, err := ParseRules(readData(t, "compare/rules.txt"))
	if err != nil {
		t.Fatal(err)
	}
	opts = DefaultOptions()
	opts.AbsTol, opts.Rules = 1e-4, rules
	r = CompareText(a, b, opts)
	if r.TextDifferences != 0 || r.Outside != 1 {
		t.Fatal(r.ToText())
	}
	if ok := CompareText(a, strings.ReplaceAll(b, "3.76", "3.75"), opts); !ok.Equal {
		t.Fatal(ok.ToText())
	}
	plain := DefaultOptions()
	plain.AbsTol = 1e-4
	if CompareText(a, strings.ReplaceAll(b, "3.76", "3.75"), plain).Equal {
		t.Fatal("the date line must differ without the rule")
	}
}

func TestCompareRangesColumnsHeadings(t *testing.T) {
	rules, err := ParseRules("# comment\nignore from BEGIN* to END\nafter Part B abs 0.5\ncolumn 2 abs 0.1\n")
	if err != nil {
		t.Fatal(err)
	}
	o := DefaultOptions()
	o.Rules = rules
	a := "BEGIN time 1\nx 99\nEND\nPart A\n1 1.0 2.0\nPart B\n1 1.0 2.0\n"
	b := "BEGIN time 2\ny 98\nEND\nPart A\n1 1.0 2.0\nPart B\n1 1.4 2.4\n"
	r := CompareText(a, b, o)
	if r.Outside != 1 || r.Differences[0].Place.LineA != 7 || r.Differences[0].Place.Index != 2 || r.WithinTolerance != 1 {
		t.Fatal(r.ToText())
	}
}

func TestCompareRulesErrors(t *testing.T) {
	for _, bad := range []string{"nothing", "ignore", "ignore line", "ignore from x", "column x", "column 0",
		"column 1 abs", "column 1 abs -1", "after abs 1", "column 1 foo 2"} {
		if _, err := ParseRules(bad); err == nil {
			t.Errorf("%q must fail", bad)
		}
	}
	if r, err := ParseRules(""); err != nil || len(r.IgnoreLines)+len(r.Columns) != 0 {
		t.Fatal("empty rules")
	}
}

func TestCompareFortranForms(t *testing.T) {
	o := DefaultOptions()
	eq := func(a, b string, o Options) bool { return CompareText(a, b, o).Equal }
	if r := CompareText("3*1.5 ***\n", "1.5 1.5 1.5 ****\n", o); !r.Equal || r.Compared != 4 {
		t.Fatal(r.ToText())
	}
	nan := o
	nan.NaNEqual = true
	exact := o
	exact.ExactBlanks = true
	switch {
	case eq("***\n", "1.0\n", o), !eq("Inf -Infinity\n", "inf -inf\n", o), eq("Inf\n", "-Inf\n", o),
		eq("NaN\n", "NaN\n", o), !eq("NaN\n", "nan\n", nan), !eq("-0.0\n", "0.0\n", o),
		eq("x1\n", "x2\n", o), !eq("T 1.0\n", "T   1.0\n", o), eq("a  b 1\n", "a b 1\n", exact),
		!eq("a  b 1\n", "a b 1\n", o), eq("ab 1\n", "a b 1\n", o):
		t.Fatal("a Fortran form was compared wrongly")
	}
	if r := CompareText("-0.0\n", "0.0\n", o); r.WithinTolerance != 1 {
		t.Fatal(r.ToText())
	}
	CompareText("99999999999*1.0\n", "1.0\n", o) // must not allocate by the count
}

func TestCompareTolerances(t *testing.T) {
	abs, rel, pd := DefaultOptions(), DefaultOptions(), DefaultOptions()
	abs.AbsTol, rel.RelTol, pd.PrintedDigits = 0.1, 1e-3, true
	cases := []struct {
		a, b string
		o    Options
		want bool
	}{
		{"1.00\n", "1.05\n", abs, true}, {"1.00\n", "1.20\n", abs, false},
		{"1000.0\n", "1000.9\n", rel, true}, {"1000.0\n", "1002.0\n", rel, false},
		{"0.33\n", "0.3333\n", pd, true}, {"0.33\n", "0.34\n", pd, true}, {"0.33\n", "0.35\n", pd, false},
		{"1.5E+03\n", "1.4E+03\n", pd, true}, {"1.5E+03\n", "1.3E+03\n", pd, false},
		{"0.33\n", "0.3333\n", DefaultOptions(), false},
	}
	for i, c := range cases {
		if got := CompareText(c.a, c.b, c.o).Equal; got != c.want {
			t.Errorf("case %d: got %v", i, got)
		}
	}
	o := DefaultOptions()
	o.AbsTol = 1
	r := CompareText("1.0 100.0\n2.0 3.0\n", "1.5 100.5\n2.0 3.0\n", o)
	if !r.Equal || math.Abs(r.MaxAbs.Value-0.5) > 1e-12 || r.MaxRel.Place.LineA != 1 || r.MaxRel.Place.Index != 1 ||
		r.WithinTolerance != 2 || r.EqualBits != 2 {
		t.Fatal(r.ToText())
	}
}

func TestCompareExtraLines(t *testing.T) {
	o := DefaultOptions()
	r := CompareText("h 1\nx 1 2\nextra 5\ny 3\nz 4\n", "h 1\nx 1 2\ny 3\nz 4\n", o)
	if r.OnlyA != 1 || r.OnlyB != 0 || r.Outside != 0 || r.Differences[0].Kind != DiffOnlyA || r.Differences[0].Place.LineA != 3 {
		t.Fatal(r.ToText())
	}
	r = CompareText("a 1\nb 2\nc 3\n", "b 2\nc 4\n", o)
	if r.OnlyA != 1 || r.OnlyB != 0 || r.Outside != 1 {
		t.Fatal(r.ToText())
	}
	small := DefaultOptions()
	small.WorkLimit = 1
	r = CompareText("a 1\nq 1\nz\nc 3\n", "r\nc 3\n", small)
	if !r.HasNote() || r.Equal || !strings.Contains(r.ToJSON(), "too large") {
		t.Fatal(r.ToText())
	}
	if !CompareText("", "", o).Equal || CompareText("", "1\n", o).OnlyB != 1 {
		t.Fatal("empty inputs")
	}
}

func TestCompareArrays(t *testing.T) {
	a := []float64{1, 2, 3, 4, 5, 6}
	b := append([]float64(nil), a...)
	b[4] = math.Float64frombits(math.Float64bits(5) + 3)
	r, err := CompareArrays(a, b, []int{2, 3}, DefaultOptions())
	if err != nil || r.Equal || len(r.Differences) != 1 || r.Differences[0].Place.Subscripts[0] != 1 ||
		r.Differences[0].Place.Subscripts[1] != 3 || *r.Differences[0].Ulps != 3 || r.MaxUlps != 3 {
		t.Fatalf("%v %+v", err, r)
	}
	o := DefaultOptions()
	o.RelTol = 1e-12
	if r, _ := CompareArrays(a, b, []int{2, 3}, o); !r.Equal || r.WithinTolerance != 1 || r.EqualBits != 5 {
		t.Fatal(r.ToText())
	}
	f, err := CompareArraysF32([]float32{1, float32(math.Copysign(0, -1))}, []float32{math.Float32frombits(math.Float32bits(1) + 1), 0},
		[]int{2}, DefaultOptions())
	if err != nil || len(f.Differences) != 1 || *f.Differences[0].Ulps != 1 || f.WithinTolerance != 1 {
		t.Fatalf("%v %+v", err, f)
	}
	if r, err := CompareArrays([]float64{math.NaN()}, []float64{math.NaN()}, []int{1}, DefaultOptions()); err != nil || r.Equal {
		t.Fatal("NaN must differ")
	}
}

func TestCompareArraysInvalid(t *testing.T) {
	a := []float64{1, 2, 3, 4, 5, 6}
	for _, shape := range [][]int{{2, 2}, {math.MaxInt, 2}, {}, {-1, -6}} {
		if _, err := CompareArrays(a, a, shape, DefaultOptions()); err == nil {
			t.Errorf("shape %v must fail", shape)
		}
	}
	if _, err := CompareArrays(a, a, []int{math.MaxInt, 2}, DefaultOptions()); KindOf(err) != Limit {
		t.Fatal("want Limit")
	}
	if _, err := CompareArraysF32([]float32{1}, []float32{1, 2}, []int{1}, DefaultOptions()); KindOf(err) != Mismatch {
		t.Fatal("want Mismatch")
	}
	if _, err := ParseRules("column 0"); KindOf(err) != Mismatch {
		t.Fatal("want Mismatch")
	}
}
