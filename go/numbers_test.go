package fortranio

import (
	"errors"
	"math"
	"testing"
)

func TestNumbersEdges(t *testing.T) {
	free := []struct {
		in   string
		want float64
	}{
		{"1.5", 1.5}, {".5", .5}, {"5.", 5}, {"1E3", 1000}, {" 1D3", 1000}, {"1.5Q2", 150},
		{"1.5+3", 1500}, {"1.5-3", 1.5e-3}, {"-inf", math.Inf(-1)}, {"Infinity", math.Inf(1)},
		{"1e999", math.Inf(1)}, {"1e-999", 0}, {"\t7\t", 7},
	}
	for _, c := range free {
		got, err := ParseRealFree(c.in)
		if err != nil || got != c.want {
			t.Errorf("%q: %v %v", c.in, got, err)
		}
	}
	if v, err := ParseRealFree("nan(abc)"); err != nil || !math.IsNaN(v) {
		t.Errorf("nan: %v %v", v, err)
	}
	for _, in := range []string{"", "   ", "1.5x", "abc", "infx", "nanx", ".", "1e", "1e5x", "1..2"} {
		if _, err := ParseRealFree(in); KindOf(err) != BadNumber {
			t.Errorf("%q: want BadNumber, got %v", in, err)
		}
	}
	var e *Error
	_, err := ParseRealFree("12x4")
	if !errors.As(err, &e) || e.Position != 2 {
		t.Errorf("position: %v", err)
	}
	if v, err := ParseRealFreeF32("0.1"); err != nil || v != float32(0.1) {
		t.Errorf("f32: %v %v", v, err)
	}
	if _, err := ParseRealFreeF32(""); err == nil {
		t.Error("f32 empty")
	}

	// Field forms.
	if v, err := ParseRealField("  12345", 7, 2, 0, BlankNull); err != nil || v != 123.45 {
		t.Errorf("F7.2: %v %v", v, err)
	}
	if v, err := ParseRealField("   ", 3, 2, 0, BlankNull); err != nil || v != 0 {
		t.Errorf("blank: %v %v", v, err)
	}
	if v, err := ParseRealField("12345", 0, 2, 0, BlankNull); err != nil || v != 0 {
		t.Errorf("zero width: %v %v", v, err)
	}
	if v, err := ParseRealField("1 5", 3, 0, 0, BlankZero); err != nil || v != 105 {
		t.Errorf("blank zero: %v %v", v, err)
	}
	if v, err := ParseRealField("12345", 5, 0, 2, BlankNull); err != nil || v != 123.45 {
		t.Errorf("scale: %v %v", v, err)
	}
	if v, err := ParseRealFieldF32("1.5", 3, 1, 0, BlankNull); err != nil || v != 1.5 {
		t.Errorf("f32 field: %v %v", v, err)
	}
	if _, err := ParseRealField("1", -1, 0, 0, BlankNull); KindOf(err) != BadArgument {
		t.Errorf("neg w: %v", err)
	}
	if _, err := ParseRealField("1", 1, -1, 0, BlankNull); KindOf(err) != BadArgument {
		t.Errorf("neg d: %v", err)
	}
	if _, err := ParseRealFieldF32("1", -1, 0, 0, BlankNull); KindOf(err) != BadArgument {
		t.Errorf("f32 neg w: %v", err)
	}

	// Integers.
	ints := []struct {
		in   string
		w    int
		want int64
	}{
		{"  42", 4, 42}, {"-7", 2, -7}, {"", 0, 0}, {"   ", 3, 0}, {"9223372036854775807", 19, math.MaxInt64},
		{"-9223372036854775808", 20, math.MinInt64}, {"123", 2, 12}, {"+5", 2, 5},
	}
	for _, c := range ints {
		if got, err := ParseIntField(c.in, c.w, BlankNull); err != nil || got != c.want {
			t.Errorf("%q: %v %v", c.in, got, err)
		}
	}
	if v, err := ParseIntField("1 2", 3, BlankZero); err != nil || v != 102 {
		t.Errorf("int blank zero: %v %v", v, err)
	}
	for _, c := range []struct {
		in   string
		kind ErrorKind
	}{
		{"9223372036854775808", Overflow}, {"-9223372036854775809", Overflow},
		{"99999999999999999999", Overflow}, {"-", BadNumber}, {"1a", BadNumber}, {"1.5", BadNumber},
	} {
		if _, err := ParseIntField(c.in, 30, BlankNull); KindOf(err) != c.kind {
			t.Errorf("%q: want %v got %v", c.in, c.kind, err)
		}
	}
	if _, err := ParseIntField("1", -1, BlankNull); KindOf(err) != BadArgument {
		t.Errorf("neg w: %v", err)
	}

	// Radix.
	if v, err := ParseRadixField("FF", 2, 16, BlankNull); err != nil || v != 255 {
		t.Errorf("hex: %v %v", v, err)
	}
	if v, err := ParseRadixField("101", 3, 2, BlankNull); err != nil || v != 5 {
		t.Errorf("bin: %v %v", v, err)
	}
	if v, err := ParseRadixField("-1", 2, 8, BlankNull); err != nil || v != math.MaxUint64 {
		t.Errorf("neg oct: %v %v", v, err)
	}
	for _, c := range []struct {
		in    string
		radix uint32
		kind  ErrorKind
	}{{"2", 2, BadNumber}, {"8", 8, BadNumber}, {"G", 16, BadNumber}, {"1", 10, BadArgument},
		{"10000000000000000", 16, Overflow}} {
		if _, err := ParseRadixField(c.in, 20, c.radix, BlankNull); KindOf(err) != c.kind {
			t.Errorf("%q/%d: want %v got %v", c.in, c.radix, c.kind, err)
		}
	}

	// Logical.
	for in, want := range map[string]bool{"T": true, " .true.": true, "f": false, ".FALSE.": false} {
		if got, err := ParseLogicalField(in, 10); err != nil || got != want {
			t.Errorf("%q: %v %v", in, got, err)
		}
	}
	for _, in := range []string{"", "  ", ".", "x"} {
		if _, err := ParseLogicalField(in, 10); KindOf(err) != BadLogical {
			t.Errorf("%q: %v", in, err)
		}
	}
	if _, err := ParseLogicalField("T", -1); KindOf(err) != BadArgument {
		t.Error("neg w")
	}

	// Digits.
	fixed := []struct {
		x    float64
		d    int
		want string
	}{{0.25, 1, "0.2"}, {-2.5, 0, "2"}, {1234.5678, 2, "1234.57"}, {0, 0, "0"}, {0, 3, "0.000"},
		{0.35, 1, "0.3"}, {5e-324, 2, "0.00"}, {math.NaN(), 2, ""}, {math.Inf(1), 0, ""}}
	for _, c := range fixed {
		if got, err := DigitsFixed(c.x, c.d); err != nil || got != c.want {
			t.Errorf("DigitsFixed(%v,%d)=%q %v", c.x, c.d, got, err)
		}
	}
	if _, err := DigitsFixed(1, -1); KindOf(err) != BadArgument {
		t.Error("neg d")
	}
	exps := []struct {
		x    float64
		n    int
		want string
		k    int
	}{{12345, 3, "123", 4}, {9.99, 2, "10", 1}, {0.125, 2, "12", -1}, {0, 3, "000", 0},
		{1, 0, "", 0}, {math.Inf(-1), 3, "", 0}, {1, 1, "1", 0}, {1e300, 3, "100", 300}, {5e-324, 2, "49", -324}}
	for _, c := range exps {
		if got, k, err := DigitsExp(c.x, c.n); err != nil || got != c.want || k != c.k {
			t.Errorf("DigitsExp(%v,%d)=%q,%d %v", c.x, c.n, got, k, err)
		}
	}
	if _, _, err := DigitsExp(1, -1); KindOf(err) != BadArgument {
		t.Error("neg n")
	}
}
