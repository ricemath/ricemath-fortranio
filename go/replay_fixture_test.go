package fortranio

import (
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fortranio/go/internal/fixture"
)

// Tolerance: none. The Rust crate and the other bindings (perl/t/replay.t,
// excel-xll/tests/replay.rs) compare the IEEE bit pattern as hex text, or the
// exact text, so the Go port does the same.

const dataDir = "../tests/data/"

func bits64(v float64, err error) string {
	switch {
	case err != nil:
		return "ERR"
	case math.IsNaN(v):
		return "NAN"
	}
	return fmt.Sprintf("%016X", math.Float64bits(v))
}

func blanksOf(s string) Blanks {
	if s == "Z" {
		return BlankZero
	}
	return BlankNull
}

func atoi(t *testing.T, s string) int {
	t.Helper()
	n, err := strconv.Atoi(s)
	if err != nil {
		t.Fatalf("bad number %q", s)
	}
	return n
}

func hex64(s string) float64 {
	u, _ := strconv.ParseUint(s, 16, 64)
	return math.Float64frombits(u)
}

func replayNumber(t *testing.T, l fixture.Line) error {
	p := l.Fields(0)
	want := p[len(p)-1]
	var got string
	switch p[0] {
	case "FREE":
		got = bits64(ParseRealFree(p[1]))
	case "FREE4":
		v, err := ParseRealFreeF32(p[1])
		got = "ERR"
		if err == nil {
			got = fmt.Sprintf("%08X", math.Float32bits(v))
		}
	case "FIELD":
		got = bits64(ParseRealField(p[5], atoi(t, p[3]), atoi(t, p[4]), atoi(t, p[2]), blanksOf(p[1])))
	case "INT":
		v, err := ParseIntField(p[3], atoi(t, p[2]), blanksOf(p[1]))
		got = "ERR"
		if err == nil {
			got = strconv.FormatInt(v, 10)
		}
	case "RADIX":
		v, err := ParseRadixField(p[3], atoi(t, p[2]), uint32(atoi(t, p[1])), BlankNull)
		got = "ERR"
		if err == nil {
			got = fmt.Sprintf("%016X", v)
		}
	case "LOGICAL":
		v, err := ParseLogicalField(p[2], atoi(t, p[1]))
		got = "ERR"
		if err == nil {
			got = map[bool]string{true: "T", false: "F"}[v]
		}
	case "FIXED":
		s, err := DigitsFixed(hex64(p[1]), atoi(t, p[2]))
		if err != nil {
			return fixture.Check(l, "ERR", "OK")
		}
		got, want = s, strings.TrimSuffix(p[3], ".")
	case "EXP":
		digits, exp, err := DigitsExp(hex64(p[1]), atoi(t, p[2]))
		if err != nil {
			return fixture.Check(l, "ERR", "OK")
		}
		mant, e, _ := strings.Cut(p[3], "E")
		got = fmt.Sprintf("%sE%d", digits, exp)
		want = fmt.Sprintf("%sE%d", strings.ReplaceAll(mant, ".", ""), atoi(t, e))
	default:
		return fmt.Errorf("fixture %s: unknown line kind %q", l.Name(), p[0])
	}
	return fixture.Check(l, got, want)
}

type writeCase struct {
	line fixture.Line
	fmt  string
	spec string
	want []string // nil: an error is expected
}

func writeValues(t *testing.T, spec string) []Value {
	var vals []Value
	if spec == "NONE" {
		return vals
	}
	for _, item := range strings.Split(spec, ";") {
		k, x, _ := strings.Cut(item, ":")
		switch k {
		case "I4":
			vals = append(vals, Int4Value(int32(atoi(t, x))))
		case "I8":
			n, _ := strconv.ParseInt(x, 10, 64)
			vals = append(vals, IntValue(n))
		case "R4":
			u, _ := strconv.ParseUint(x, 16, 32)
			vals = append(vals, Real4Value(math.Float32frombits(uint32(u))))
		case "R8":
			vals = append(vals, Real8Value(hex64(x)))
		case "L":
			vals = append(vals, LogicalValue(x == "T"))
		case "A":
			vals = append(vals, TextValue(x))
		default:
			t.Fatalf("unknown value kind %q", item)
		}
	}
	return vals
}

func TestReplayAllFixtures(t *testing.T) {
	count := 0
	err := fixture.Each(dataDir+"numread.out", 2, func(l fixture.Line) error {
		count++
		return replayNumber(t, l)
	})
	if err != nil {
		t.Fatal(err)
	}
	if count < 1000 {
		t.Errorf("only %d number lines replayed", count)
	}

	lines, err := fixture.Read(dataDir+"fmtwrite.out", 2)
	if err != nil {
		t.Fatal(err)
	}
	var cases []*writeCase
	for _, l := range lines {
		p := l.Fields(4)
		switch p[2] {
		case "ERR":
			cases = append(cases, &writeCase{line: l, fmt: p[0], spec: p[1]})
		case "1":
			cases = append(cases, &writeCase{line: l, fmt: p[0], spec: p[1], want: []string{p[3]}})
		default:
			c := cases[len(cases)-1]
			c.want = append(c.want, p[3])
		}
	}
	for _, c := range cases {
		f, err := ParseFormat("(" + c.fmt + ")")
		var got []string
		if err == nil {
			got, err = WriteFormatted(f, writeValues(t, c.spec))
		}
		if c.want == nil {
			if err == nil {
				t.Errorf("fixture %s: want an error, got %q", c.line.Name(), got)
			}
			continue
		}
		if err != nil {
			t.Errorf("fixture %s: %s | %s: %v", c.line.Name(), c.fmt, c.spec, err)
			continue
		}
		if e := fixture.Check(c.line, strings.Join(got, "\n"), strings.Join(c.want, "\n")); e != nil {
			t.Error(e)
		}
	}
	if len(cases) < 1000 {
		t.Errorf("only %d write cases replayed", len(cases))
	}
}
