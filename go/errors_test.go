package fortranio

import (
	"errors"
	"fmt"
	"testing"
)

func TestErrorKindAndArgName(t *testing.T) {
	_, err := ParseRadixField("1", 1, 7, BlankNull)
	var e *Error
	if !errors.As(err, &e) {
		t.Fatalf("no *Error: %v", err)
	}
	if e.Kind != BadArgument || e.Arg != "radix" {
		t.Errorf("got %v %q", e.Kind, e.Arg)
	}
	_, err = ParseIntField("12x", 3, BlankNull)
	if KindOf(err) != BadNumber {
		t.Errorf("kind %v", KindOf(err))
	}
	if KindOf(nil) != 0 || KindOf(errors.New("x")) != 0 {
		t.Error("KindOf of a foreign error must be 0")
	}
	if ErrorKind(99).String() != "ErrorKind(99)" || Overflow.String() != "Overflow" {
		t.Error("kind names")
	}
}

func TestErrorsIsAs(t *testing.T) {
	_, err := ParseIntField("99999999999999999999", 20, BlankNull)
	wrapped := fmt.Errorf("context: %w", err)
	if !errors.Is(wrapped, ErrKind(Overflow)) {
		t.Error("Is by kind failed")
	}
	if errors.Is(wrapped, ErrKind(BadNumber)) {
		t.Error("Is matched the wrong kind")
	}
	if !errors.Is(wrapped, &Error{Kind: Overflow, Arg: "text"}) {
		t.Error("Is by kind and arg failed")
	}
	if errors.Is(wrapped, &Error{Kind: Overflow, Arg: "other"}) {
		t.Error("Is matched the wrong arg")
	}
	if errors.Is(wrapped, errors.New("x")) {
		t.Error("Is matched a foreign error")
	}
	var e *Error
	if !errors.As(wrapped, &e) || e.Kind != Overflow {
		t.Error("As failed")
	}
	if e.Error() == "" {
		t.Error("empty message")
	}
}
