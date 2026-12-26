package fortranio

import (
	"bytes"
	"slices"
	"strings"
	"testing"
)

func TestListDirected(t *testing.T) {
	// ReadList with repeat count and slash terminator.
	out := []Value{Real8Value(-99), Real8Value(-99), Real8Value(-99)}
	set, err := ReadList("2*4,/", []Kind{Real8Kind, Real8Kind, Real8Kind}, out)
	if err != nil || !slices.Equal(set, []bool{true, true, false}) || out[1].Real8 != 4 || out[2].Real8 != -99 {
		t.Errorf("repeat/slash: set=%v out=%v err=%v", set, out, err)
	}

	// Null values, complex, logical, quoted text.
	out2 := make([]Value, 4)
	set2, err := ReadList(", (1.5, -2.5), .true., 'a''b'", []Kind{Int8Kind, Complex8Kind, LogicalKind, TextKind(5)}, out2)
	if err != nil || !slices.Equal(set2, []bool{false, true, true, true}) {
		t.Fatalf("mixed read: %v %v", set2, err)
	}
	if out2[1].Complex8 != complex(1.5, -2.5) || !out2[2].Logical || out2[3].Text != "a'b  " {
		t.Errorf("mixed values: %+v", out2)
	}

	// DecimalComma option.
	out3 := make([]Value, 2)
	if _, err := ReadListWith("1,5; 2,5", []Kind{Real8Kind, Real8Kind}, out3, ListOptions{DecimalComma: true}); err != nil || out3[0].Real8 != 1.5 || out3[1].Real8 != 2.5 {
		t.Errorf("decimal comma: %v %v", out3, err)
	}

	// ReadList errors.
	if _, err := ReadList("", []Kind{Int8Kind}, make([]Value, 1)); KindOf(err) != EndOfInput {
		t.Errorf("empty: %v", err)
	}
	if _, err := ReadList("1", []Kind{Int8Kind}, nil); KindOf(err) != Mismatch {
		t.Errorf("len mismatch: %v", err)
	}
	if _, err := ReadList("0*1", []Kind{Int8Kind}, make([]Value, 1)); KindOf(err) != Mismatch {
		t.Errorf("zero repeat: %v", err)
	}
	if _, err := ReadList("999999999999", []Kind{Int4Kind}, make([]Value, 1)); KindOf(err) != Overflow {
		t.Errorf("int4 overflow: %v", err)
	}
	if _, err := ReadList("nope", []Kind{LogicalKind}, make([]Value, 1)); KindOf(err) != BadLogical {
		t.Errorf("bad logical: %v", err)
	}
	if _, err := ReadList("1", []Kind{TextKind(-1)}, make([]Value, 1)); KindOf(err) != BadArgument {
		t.Errorf("neg text: %v", err)
	}

	// WriteList matching gfortran 15 examples from docs/pages/functions.md.
	if r, err := WriteList([]Value{Real8Value(1.5)}, 0); err != nil || !slices.Equal(r, []string{"   1.5000000000000000     "}) {
		t.Errorf("write Real8: %q %v", r, err)
	}
	if r, err := WriteList([]Value{Real4Value(0.1)}, 0); err != nil || !slices.Equal(r, []string{"  0.100000001    "}) {
		t.Errorf("write Real4: %q %v", r, err)
	}
	if r, err := WriteList([]Value{Int4Value(1), LogicalValue(true)}, 0); err != nil || !slices.Equal(r, []string{"           1 T"}) {
		t.Errorf("write Int4+Logical: %q %v", r, err)
	}
	if r, err := WriteList([]Value{TextValue("ab"), TextValue("cd")}, 0); err != nil || !slices.Equal(r, []string{" abcd"}) {
		t.Errorf("write Text: %q %v", r, err)
	}
	if r, err := WriteList([]Value{Int4Value(1), Int4Value(2)}, 15); err != nil || len(r) != 2 {
		t.Errorf("line wrap: %q %v", r, err)
	}
	if _, err := WriteList(nil, -1); KindOf(err) != BadArgument {
		t.Errorf("neg lineLength: %v", err)
	}

	// Stream helpers.
	var buf bytes.Buffer
	if err := WriteListTo(&buf, []Value{Int4Value(7)}, 0); err != nil || buf.String() != "           7\n" {
		t.Errorf("WriteListTo: %q %v", buf.String(), err)
	}
	out4 := make([]Value, 1)
	if _, err := ReadListFrom(strings.NewReader("7"), []Kind{Int4Kind}, out4, ListOptions{}); err != nil || out4[0].Int4 != 7 {
		t.Errorf("ReadListFrom: %v %v", out4, err)
	}
}
