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
}
