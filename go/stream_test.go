package fortranio

import (
	"bytes"
	"errors"
	"strings"
	"testing"
)

func TestStreamFunctions(t *testing.T) {
	v, err := ReadRealFree(strings.NewReader(" 1.5-3 "), 100)
	if err != nil || v != 1.5e-3 {
		t.Errorf("got %v %v", v, err)
	}
	v, err = ReadRealFree(bytes.NewBufferString("2"), 1)
	if err != nil || v != 2 {
		t.Errorf("got %v %v", v, err)
	}
	if _, err = ReadRealFree(strings.NewReader("123456"), 3); !errors.Is(err, ErrKind(Limit)) {
		t.Errorf("limit: %v", err)
	}
	if _, err = ReadRealFree(strings.NewReader(""), 3); !errors.Is(err, ErrKind(BadNumber)) {
		t.Errorf("empty: %v", err)
	}
	var buf bytes.Buffer
	if err = WriteDigitsFixed(&buf, 1234.5678, 2); err != nil || buf.String() != "1234.57" {
		t.Errorf("got %q %v", buf.String(), err)
	}
	if err = WriteDigitsFixed(&buf, 1, -1); !errors.Is(err, ErrKind(BadArgument)) {
		t.Errorf("negative d: %v", err)
	}
	f, _ := ParseFormat("(I3)")
	buf.Reset()
	if err = WriteFormattedTo(&buf, f, []Value{IntValue(9)}); err != nil || buf.String() != "  9\n" {
		t.Errorf("WriteFormattedTo: %q %v", buf.String(), err)
	}
	vals, err := ReadFormattedFrom(strings.NewReader("  9\n"), f, []Kind{Int8Kind})
	if err != nil || len(vals) != 1 || vals[0].Int != 9 {
		t.Errorf("ReadFormattedFrom: %v %v", vals, err)
	}
	buf.Reset()
	if err = WriteListTo(&buf, []Value{LogicalValue(true)}, 0); err != nil || buf.String() != " T\n" {
		t.Errorf("WriteListTo: %q %v", buf.String(), err)
	}
	out := make([]Value, 1)
	if _, err = ReadListFrom(strings.NewReader("T"), []Kind{LogicalKind}, out, ListOptions{}); err != nil || !out[0].Logical {
		t.Errorf("ReadListFrom: %v %v", out, err)
	}
}
