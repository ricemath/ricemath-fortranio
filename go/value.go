package fortranio

import "strings"

// ValueKind identifies the Fortran type of a Value or Kind.
type ValueKind int

// The supported Fortran value kinds.
const (
	KindInt8 ValueKind = iota + 1
	KindInt4
	KindReal4
	KindReal8
	KindComplex4
	KindComplex8
	KindLogical
	KindText
)

// Kind describes the type of a value to read. Length is used for KindText.
type Kind struct {
	Type   ValueKind
	Length int
}

// Common Kind values for non-text types.
var (
	Int8Kind     = Kind{Type: KindInt8}
	Int4Kind     = Kind{Type: KindInt4}
	Real4Kind    = Kind{Type: KindReal4}
	Real8Kind    = Kind{Type: KindReal8}
	Complex4Kind = Kind{Type: KindComplex4}
	Complex8Kind = Kind{Type: KindComplex8}
	LogicalKind  = Kind{Type: KindLogical}
)

// TextKind returns a Kind for fixed-length character text.
func TextKind(length int) Kind { return Kind{Type: KindText, Length: length} }

// Value holds a Fortran value read from or written to text.
type Value struct {
	Type     ValueKind
	Int      int64
	Int4     int32
	Real4    float32
	Real8    float64
	Complex4 complex64
	Complex8 complex128
	Logical  bool
	Text     string
}

// Constructors for Value.
func IntValue(v int64) Value                 { return Value{Type: KindInt8, Int: v} }
func Int4Value(v int32) Value                { return Value{Type: KindInt4, Int4: v} }
func Real4Value(v float32) Value             { return Value{Type: KindReal4, Real4: v} }
func Real8Value(v float64) Value             { return Value{Type: KindReal8, Real8: v} }
func Complex4Value(re, im float32) Value     { return Value{Type: KindComplex4, Complex4: complex(re, im)} }
func Complex8Value(re, im float64) Value     { return Value{Type: KindComplex8, Complex8: complex(re, im)} }
func LogicalValue(v bool) Value              { return Value{Type: KindLogical, Logical: v} }
func TextValue(s string) Value               { return Value{Type: KindText, Text: s} }

// Trim removes trailing ASCII spaces, as Fortran TRIM does.
func Trim(text string) string { return strings.TrimRight(text, " ") }
