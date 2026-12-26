package fortranio

import (
	"errors"
	"fmt"
)

// ErrorKind tells what went wrong.
type ErrorKind int

// The kinds of Error.
const (
	BadNumber ErrorKind = iota + 1
	Overflow
	BadLogical
	BadFormat
	Limit
	Mismatch
	NoData
	Unsupported
	EndOfInput
	BadArgument
)

var kindNames = map[ErrorKind]string{
	BadNumber: "BadNumber", Overflow: "Overflow", BadLogical: "BadLogical", BadFormat: "BadFormat",
	Limit: "Limit", Mismatch: "Mismatch", NoData: "NoData", Unsupported: "Unsupported",
	EndOfInput: "EndOfInput", BadArgument: "BadArgument",
}

// String returns the name of the kind.
func (k ErrorKind) String() string {
	if s, ok := kindNames[k]; ok {
		return s
	}
	return fmt.Sprintf("ErrorKind(%d)", int(k))
}

// Error holds the kind, the name of the rejected argument, the byte position
// in the input and a reason.
type Error struct {
	Kind     ErrorKind
	Arg      string
	Position int
	Reason   string
}

// Error returns the message.
func (e *Error) Error() string {
	return fmt.Sprintf("%s (%s) at byte %d: %s", e.Kind, e.Arg, e.Position, e.Reason)
}

// Is matches a target ErrorKind, or a target *Error with the same kind (and
// the same argument name when the target has one).
func (e *Error) Is(target error) bool {
	t, ok := target.(*Error)
	if !ok {
		return false
	}
	return t.Kind == e.Kind && (t.Arg == "" || t.Arg == e.Arg)
}

// KindOf returns the kind of err, or 0 when err holds no *Error.
func KindOf(err error) ErrorKind {
	var e *Error
	if errors.As(err, &e) {
		return e.Kind
	}
	return 0
}

// NewError builds an *Error.
func NewError(kind ErrorKind, arg string, position int, reason string) *Error {
	return &Error{Kind: kind, Arg: arg, Position: position, Reason: reason}
}

// ErrKind returns a value for errors.Is that matches any *Error of the kind.
func ErrKind(kind ErrorKind) error { return &Error{Kind: kind} }
