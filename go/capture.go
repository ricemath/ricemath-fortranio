package fortranio

import (
	"encoding/binary"
	"fmt"
	"io"
	"math"
	"sort"
	"strings"
)

// Limits of the case file format `rmcase 1`.
const (
	MaxName = 256
	MaxArgs = 4096
	chunk   = 65536
)

var callTag = []byte("CALL")

// CaptureKind is the element type of a recorded argument.
type CaptureKind int

// The element types of a case file; the code in the file is the value plus one.
const (
	CapI4 CaptureKind = iota
	CapI8
	CapR4
	CapR8
	CapC8
	CapC16
	CapL4
	CapText
)

// Size returns the element size in bytes, or 0 for text (its size is in the argument).
func (k CaptureKind) Size() int {
	switch k {
	case CapI4, CapR4, CapL4:
		return 4
	case CapI8, CapR8, CapC8:
		return 8
	case CapC16:
		return 16
	}
	return 0
}

// Dir is the direction of an argument.
type Dir int

// The directions.
const (
	DirIn Dir = iota + 1
	DirOut
	DirInOut
)

// DataKind tells which slice of a CaptureData is used.
type DataKind int

// The kinds of CaptureData.
const (
	DataInt DataKind = iota
	DataReal
	DataComplex
	DataLogical
	DataText
)

// CaptureData holds decoded values. Complex values are pairs in Reals.
type CaptureData struct {
	Kind     DataKind
	Ints     []int64
	Reals    []float64
	Logicals []bool
	Texts    [][]byte
}

// CaptureArg is one recorded argument.
type CaptureArg struct {
	Name   string
	Kind   CaptureKind
	Dir    Dir
	ElemLen int
	Lower  []int32
	Shape  []int
	Before []byte
	After  []byte
}

// Call is one recorded call.
type Call struct {
	Name   string
	Number uint32
	Args   []CaptureArg
}

// Count returns the number of elements.
func (a *CaptureArg) Count() int {
	n := 1
	for _, d := range a.Shape {
		n *= d
	}
	return n
}

// BeforeData decodes the values before the call.
func (a *CaptureArg) BeforeData() (CaptureData, error) { return decodeCapture(a.Kind, a.ElemLen, a.Before) }

// AfterData decodes the values after the call.
func (a *CaptureArg) AfterData() (CaptureData, error) { return decodeCapture(a.Kind, a.ElemLen, a.After) }

func capErr(pos int64, reason string) error { return NewError(Mismatch, "case", int(pos), reason) }

func decodeCapture(kind CaptureKind, elemLen int, b []byte) (CaptureData, error) {
	size := kind.Size()
	if size == 0 {
		size = elemLen
	}
	if size <= 0 || len(b)%size != 0 {
		return CaptureData{}, capErr(0, "the byte count does not fit the element size")
	}
	le := binary.LittleEndian
	f4 := func(c []byte) float64 { return float64(math.Float32frombits(le.Uint32(c))) }
	f8 := func(c []byte) float64 { return math.Float64frombits(le.Uint64(c)) }
	var d CaptureData
	for i := 0; i+size <= len(b); i += size {
		c := b[i : i+size]
		switch kind {
		case CapI4:
			d.Kind, d.Ints = DataInt, append(d.Ints, int64(int32(le.Uint32(c))))
		case CapI8:
			d.Kind, d.Ints = DataInt, append(d.Ints, int64(le.Uint64(c)))
		case CapR4:
			d.Kind, d.Reals = DataReal, append(d.Reals, f4(c))
		case CapR8:
			d.Kind, d.Reals = DataReal, append(d.Reals, f8(c))
		case CapC8:
			d.Kind, d.Reals = DataComplex, append(d.Reals, f4(c[:4]), f4(c[4:]))
		case CapC16:
			d.Kind, d.Reals = DataComplex, append(d.Reals, f8(c[:8]), f8(c[8:]))
		case CapL4:
			d.Kind, d.Logicals = DataLogical, append(d.Logicals, le.Uint32(c) != 0)
		default:
			d.Kind, d.Texts = DataText, append(d.Texts, append([]byte(nil), c...))
		}
	}
	switch kind {
	case CapI4, CapI8:
		d.Kind = DataInt
	case CapR4, CapR8:
		d.Kind = DataReal
	case CapC8, CapC16:
		d.Kind = DataComplex
	case CapL4:
		d.Kind = DataLogical
	default:
		d.Kind = DataText
	}
	return d, nil
}

// ToBytes encodes the values as little-endian bytes of the kind.
func (d CaptureData) ToBytes(kind CaptureKind) ([]byte, error) {
	var o []byte
	le := binary.LittleEndian
	switch {
	case d.Kind == DataInt && kind == CapI4:
		for _, x := range d.Ints {
			o = le.AppendUint32(o, uint32(int32(x)))
		}
	case d.Kind == DataInt && kind == CapI8:
		for _, x := range d.Ints {
			o = le.AppendUint64(o, uint64(x))
		}
	case (d.Kind == DataReal && kind == CapR4) || (d.Kind == DataComplex && kind == CapC8):
		for _, x := range d.Reals {
			o = le.AppendUint32(o, math.Float32bits(float32(x)))
		}
	case (d.Kind == DataReal && kind == CapR8) || (d.Kind == DataComplex && kind == CapC16):
		for _, x := range d.Reals {
			o = le.AppendUint64(o, math.Float64bits(x))
		}
	case d.Kind == DataLogical && kind == CapL4:
		for _, x := range d.Logicals {
			v := uint32(0)
			if x {
				v = 1
			}
			o = le.AppendUint32(o, v)
		}
	case d.Kind == DataText && kind == CapText:
		for _, x := range d.Texts {
			o = append(o, x...)
		}
	default:
		return nil, capErr(0, "the data does not fit the kind")
	}
	return o, nil
}

// CaseReader reads the calls of a case file one at a time.
type CaseReader struct {
	src io.Reader
	pos int64
	// Writer is the text of the `writer` header line, if any.
	Writer string
}

// readSome reads at least one byte, or returns 0 at the end or on error.
func (r *CaseReader) readSome(buf []byte) int {
	for {
		n, err := r.src.Read(buf)
		if n > 0 {
			return n
		}
		if err != nil {
			return 0
		}
	}
}

// NewCaseReader reads the header of a case file.
func NewCaseReader(src io.Reader) (*CaseReader, error) {
	r := &CaseReader{src: src}
	first, order := true, false
	for {
		start := r.pos
		var line []byte
		for {
			var b [1]byte
			if r.readSome(b[:]) == 0 {
				return nil, capErr(r.pos, "the file ends inside the header")
			}
			r.pos++
			if b[0] == '\n' {
				break
			}
			if len(line) >= 256 {
				return nil, capErr(start, "a header line is too long")
			}
			line = append(line, b[0])
		}
		text := strings.TrimRight(strings.ToValidUTF8(string(line), "\uFFFD"), "\r")
		switch {
		case first:
			if text != "rmcase 1" {
				return nil, capErr(start, "the first line must be `rmcase 1`")
			}
			first = false
		case text == "data":
			if !order {
				return nil, capErr(r.pos, "the header has no `byte-order` line")
			}
			return r, nil
		case strings.HasPrefix(text, "byte-order "):
			if strings.TrimSpace(strings.TrimPrefix(text, "byte-order ")) != "little" {
				return nil, capErr(start, "only the byte order little is supported")
			}
			order = true
		case strings.HasPrefix(text, "writer "):
			r.Writer = strings.TrimPrefix(text, "writer ")
		}
	}
}

func (r *CaseReader) take(n int, what string) ([]byte, error) {
	var v []byte
	for len(v) < n {
		step := min(n-len(v), chunk)
		old := len(v)
		v = append(v, make([]byte, step)...)
		got := r.readSome(v[old:])
		v = v[:old+got]
		r.pos += int64(got)
		if got == 0 {
			return nil, capErr(r.pos, "the file ends inside "+what)
		}
	}
	return v, nil
}

func (r *CaseReader) u32(what string) (uint32, error) {
	b, err := r.take(4, what)
	if err != nil {
		return 0, err
	}
	return binary.LittleEndian.Uint32(b), nil
}

func (r *CaseReader) name(what string) (string, error) {
	at := r.pos
	n, err := r.u32(what)
	if err != nil {
		return "", err
	}
	if n > MaxName {
		return "", capErr(at, "a name is too long")
	}
	b, err := r.take(int(n), what)
	if err != nil {
		return "", err
	}
	return strings.ToValidUTF8(string(b), "\uFFFD"), nil
}

// NextCall reads the next call. It returns nil, nil at the end of the file.
func (r *CaseReader) NextCall() (*Call, error) {
	at := r.pos
	var tag [4]byte
	n := 0
	for n < 4 {
		g := r.readSome(tag[n:])
		if g == 0 {
			break
		}
		n += g
		r.pos += int64(g)
	}
	if n == 0 {
		return nil, nil
	}
	if n < 4 || string(tag[:]) != "CALL" {
		return nil, capErr(at, "a call must start with the tag CALL")
	}
	name, err := r.name("a routine name")
	if err != nil {
		return nil, err
	}
	number, err := r.u32("a call number")
	if err != nil {
		return nil, err
	}
	atN := r.pos
	nargs, err := r.u32("an argument count")
	if err != nil {
		return nil, err
	}
	if nargs > MaxArgs {
		return nil, capErr(atN, "too many arguments")
	}
	call := &Call{Name: name, Number: number}
	for i := uint32(0); i < nargs; i++ {
		a, err := r.arg()
		if err != nil {
			return nil, err
		}
		call.Args = append(call.Args, a)
	}
	return call, nil
}

func (r *CaseReader) arg() (CaptureArg, error) {
	var a CaptureArg
	var err error
	if a.Name, err = r.name("an argument name"); err != nil {
		return a, err
	}
	at := r.pos
	code, err := r.u32("a kind")
	if err != nil {
		return a, err
	}
	if code < 1 || code > 8 {
		return a, capErr(at, "unknown kind code")
	}
	a.Kind = CaptureKind(code - 1)
	at = r.pos
	d, err := r.u32("a direction")
	if err != nil {
		return a, err
	}
	if d < 1 || d > 3 {
		return a, capErr(at, "unknown direction code")
	}
	a.Dir = Dir(d)
	at = r.pos
	el, err := r.u32("an element size")
	if err != nil {
		return a, err
	}
	a.ElemLen = int(el)
	if el == 0 || el > 1<<24 || (a.Kind.Size() != 0 && a.Kind.Size() != a.ElemLen) {
		return a, capErr(at, "the element size does not fit the kind")
	}
	at = r.pos
	rank, err := r.u32("a rank")
	if err != nil {
		return a, err
	}
	if rank > 3 {
		return a, capErr(at, "the rank is more than 3")
	}
	total := uint64(1)
	for i := uint32(0); i < rank; i++ {
		l, err := r.u32("a lower bound")
		if err != nil {
			return a, err
		}
		e, err := r.u32("an extent")
		if err != nil {
			return a, err
		}
		a.Lower = append(a.Lower, int32(l))
		a.Shape = append(a.Shape, int(e))
		if total > math.MaxUint64/(uint64(e)+1) {
			total = math.MaxUint64
		} else {
			total *= uint64(e)
		}
	}
	expect := total * uint64(a.ElemLen)
	if total != 0 && expect/total != uint64(a.ElemLen) {
		expect = math.MaxUint64
	}
	part := func(allowed bool) ([]byte, error) {
		at := r.pos
		n, err := r.u32("a byte count")
		if err != nil {
			return nil, err
		}
		if n == 0 {
			return nil, nil
		}
		if !allowed || uint64(n) != expect {
			return nil, capErr(at, "the byte count does not fit the shape and the direction")
		}
		return r.take(int(n), "values")
	}
	if a.Before, err = part(a.Dir != DirOut); err != nil {
		return a, err
	}
	if a.After, err = part(a.Dir != DirIn); err != nil {
		return a, err
	}
	return a, nil
}

// EncodeHeader returns the header of a case file written by this library.
func EncodeHeader() []byte {
	return []byte("rmcase 1\nbyte-order little\nwriter ricemath-fortranio\ndata\n")
}

func putName(o []byte, s string) []byte {
	n := min(len(s), MaxName)
	o = binary.LittleEndian.AppendUint32(o, uint32(n))
	return append(o, s[:n]...)
}

// EncodeCall encodes one call (without the header).
func EncodeCall(c *Call) []byte {
	le := binary.LittleEndian
	o := append([]byte(nil), callTag...)
	o = putName(o, c.Name)
	o = le.AppendUint32(o, c.Number)
	o = le.AppendUint32(o, uint32(len(c.Args)))
	for _, a := range c.Args {
		o = putName(o, a.Name)
		o = le.AppendUint32(o, uint32(a.Kind)+1)
		o = le.AppendUint32(o, uint32(a.Dir))
		o = le.AppendUint32(o, uint32(a.ElemLen))
		o = le.AppendUint32(o, uint32(len(a.Shape)))
		for i := 0; i < len(a.Lower) && i < len(a.Shape); i++ {
			o = le.AppendUint32(o, uint32(a.Lower[i]))
			o = le.AppendUint32(o, uint32(a.Shape[i]))
		}
		for _, part := range [][]byte{a.Before, a.After} {
			o = le.AppendUint32(o, uint32(len(part)))
			o = append(o, part...)
		}
	}
	return o
}

// Tolerances are the tolerances of a replay: a default and one for each argument name.
type Tolerances struct {
	Default Tolerance
	Args    map[string]Tolerance
}

func (t *Tolerances) get(name string) Tolerance {
	if v, ok := t.Args[name]; ok {
		return v
	}
	return t.Default
}

func deref(p *float64) float64 {
	if p == nil {
		return 0
	}
	return *p
}

// ArgReport is the result for one argument over all calls.
type ArgReport struct {
	Name             string
	Calls            int
	AbsTol, RelTol   float64
	MaxAbs           float64
	MaxAbsCall       uint32
	MaxAbsSubscript  []int64
	MaxRel           float64
	MaxRelCall       uint32
	MaxRelSubscript  []int64
	Outside          int
	FirstBadCall     uint32
	HasFirstBadCall  bool
	BadOutput        int
	EqualBits        bool
}

// Equal tells whether all compared values agree and every output was given.
func (a *ArgReport) Equal() bool { return a.Outside == 0 && a.BadOutput == 0 }

// ValueRange is the smallest and largest value of a numeric input.
type ValueRange struct {
	Name   string
	Lo, Hi float64
}

// CallSummary is what the replay knows of one call, for Reduce.
type CallSummary struct {
	Number uint32
	MaxAbs float64
	Ranges []ValueRange
}

// ReplayReport is the report of Replay.
type ReplayReport struct {
	Calls     int
	Args      []*ArgReport
	Summaries []CallSummary
}

// Equal tells whether all arguments agree within their tolerances.
func (r *ReplayReport) Equal() bool {
	for _, a := range r.Args {
		if !a.Equal() {
			return false
		}
	}
	return true
}

// ToText returns the report as text: one block for each argument.
func (r *ReplayReport) ToText() string {
	res := "equal within the tolerances"
	if !r.Equal() {
		res = "DIFFERENT"
	}
	s := fmt.Sprintf("calls: %d\nresult: %s\n", r.Calls, res)
	for _, a := range r.Args {
		bits := "no"
		if a.EqualBits {
			bits = "yes"
		}
		s += fmt.Sprintf("argument %s: calls %d, tolerance abs %s rel %s, largest abs %s (call %d, subscript %s), largest rel %s (call %d, subscript %s), outside %d, bad outputs %d, equal bits %s\n",
			a.Name, a.Calls, fmtExp(a.AbsTol), fmtExp(a.RelTol), fmtExp(a.MaxAbs), a.MaxAbsCall, subText(a.MaxAbsSubscript),
			fmtExp(a.MaxRel), a.MaxRelCall, subText(a.MaxRelSubscript), a.Outside, a.BadOutput, bits)
		if a.HasFirstBadCall {
			s += fmt.Sprintf("  first bad call: %d\n", a.FirstBadCall)
		}
	}
	return s
}

func subText(v []int64) string {
	parts := make([]string, len(v))
	for i, x := range v {
		parts[i] = fmt.Sprint(x)
	}
	return "[" + strings.Join(parts, ", ") + "]"
}

func subscriptOf(sub []int, lower []int32) []int64 {
	out := []int64{}
	for i := 0; i < len(sub) && i < len(lower); i++ {
		out = append(out, int64(lower[i])+int64(sub[i])-1)
	}
	return out
}

func numbersOf(d CaptureData) ([]float64, bool) {
	switch d.Kind {
	case DataInt:
		v := make([]float64, len(d.Ints))
		for i, x := range d.Ints {
			v[i] = float64(x)
		}
		return v, true
	case DataReal, DataComplex:
		return d.Reals, true
	case DataLogical:
		v := make([]float64, len(d.Logicals))
		for i, x := range d.Logicals {
			if x {
				v[i] = 1
			}
		}
		return v, true
	}
	return nil, false
}

// NamedData is an output of a port: the argument name and its values.
type NamedData struct {
	Name string
	Data CaptureData
}

func (r *ReplayReport) slot(name string, tol Tolerance) *ArgReport {
	for _, a := range r.Args {
		if a.Name == name {
			return a
		}
	}
	a := &ArgReport{Name: name, AbsTol: deref(tol.Abs), RelTol: deref(tol.Rel), EqualBits: true}
	r.Args = append(r.Args, a)
	return a
}

func compareOutput(a *CaptureArg, want, got CaptureData, t Tolerance, call uint32, r *ArgReport, callMax *float64) (bad bool) {
	if want.Kind == DataText {
		n := 0
		for i := 0; i < len(want.Texts) && i < len(got.Texts); i++ {
			if string(want.Texts[i]) != string(got.Texts[i]) {
				n++
			}
		}
		if d := len(want.Texts) - len(got.Texts); d < 0 {
			n -= d
		} else {
			n += d
		}
		if n > 0 {
			r.Outside += n
			r.EqualBits = false
			if !r.HasFirstBadCall {
				r.FirstBadCall, r.HasFirstBadCall = call, true
			}
		}
		return false
	}
	w, _ := numbersOf(want)
	g, _ := numbersOf(got)
	parts := 1
	if want.Kind == DataComplex {
		parts = 2
	}
	if len(w) != len(g) || len(w)%parts != 0 {
		return true
	}
	opts := DefaultOptions()
	opts.AbsTol, opts.RelTol, opts.NaNEqual = deref(t.Abs), deref(t.Rel), true
	n := len(w) / parts
	shape, lower := a.Shape, a.Lower
	if len(a.Shape) == 0 || a.Count() != n {
		shape, lower = []int{n}, []int32{1}
	}
	for p := 0; p < parts; p++ {
		var wp, gp []float64
		for i := p; i < len(w); i += parts {
			wp, gp = append(wp, w[i]), append(gp, g[i])
		}
		c, err := CompareArrays(wp, gp, shape, opts)
		if err != nil {
			return true
		}
		r.Outside += c.Outside
		if c.WithinTolerance+c.Outside > 0 {
			r.EqualBits = false
		}
		if c.Outside > 0 && !r.HasFirstBadCall {
			r.FirstBadCall, r.HasFirstBadCall = call, true
		}
		scalar := len(a.Shape) == 0
		if m := c.MaxAbs; m != nil {
			*callMax = math.Max(*callMax, m.Value)
			if m.Value > r.MaxAbs {
				r.MaxAbs, r.MaxAbsCall, r.MaxAbsSubscript = m.Value, call, nil
				if !scalar {
					r.MaxAbsSubscript = subscriptOf(m.Place.Subscripts, lower)
				}
			}
		}
		if m := c.MaxRel; m != nil && m.Value > r.MaxRel {
			r.MaxRel, r.MaxRelCall, r.MaxRelSubscript = m.Value, call, nil
			if !scalar {
				r.MaxRelSubscript = subscriptOf(m.Place.Subscripts, lower)
			}
		}
	}
	return false
}

// Replay gives each recorded call to port, which returns the outputs by name.
// Each Out and InOut argument is compared with the recorded value after the
// call, element by element, with the tolerance of its name. A text argument is
// equal or not. Errors: the case file is bad.
func Replay(cases *CaseReader, tol Tolerances, port func(*Call) []NamedData) (*ReplayReport, error) {
	rep := &ReplayReport{}
	for {
		call, err := cases.NextCall()
		if err != nil {
			return nil, err
		}
		if call == nil {
			return rep, nil
		}
		rep.Calls++
		var ranges []ValueRange
		for i := range call.Args {
			a := &call.Args[i]
			if a.Dir == DirOut {
				continue
			}
			d, err := a.BeforeData()
			if err != nil {
				continue
			}
			v, ok := numbersOf(d)
			if !ok {
				continue
			}
			lo, hi := math.Inf(1), math.Inf(-1)
			for _, x := range v {
				if !math.IsNaN(x) {
					lo, hi = math.Min(lo, x), math.Max(hi, x)
				}
			}
			if lo <= hi {
				ranges = append(ranges, ValueRange{a.Name, lo, hi})
			}
		}
		outputs := port(call)
		callMax := 0.0
		for i := range call.Args {
			a := &call.Args[i]
			if a.Dir == DirIn {
				continue
			}
			t := tol.get(a.Name)
			r := rep.slot(a.Name, t)
			r.Calls++
			want, err := a.AfterData()
			if err != nil {
				return nil, err
			}
			bad := true
			for _, o := range outputs {
				if o.Name == a.Name {
					bad = o.Data.Kind != want.Kind || compareOutput(a, want, o.Data, t, call.Number, r, &callMax)
					break
				}
			}
			if bad {
				r.BadOutput++
				r.EqualBits = false
				if !r.HasFirstBadCall {
					r.FirstBadCall, r.HasFirstBadCall = call.Number, true
				}
			}
		}
		rep.Summaries = append(rep.Summaries, CallSummary{call.Number, callMax, ranges})
	}
}

// Reduce chooses the calls to keep as a small test set: the n calls with the
// largest differences, and for each numeric input the call with its smallest
// value and the call with its largest value. It returns the call numbers, sorted.
func Reduce(report *ReplayReport, n int) []uint32 {
	order := append([]CallSummary(nil), report.Summaries...)
	sort.SliceStable(order, func(i, j int) bool {
		if order[i].MaxAbs != order[j].MaxAbs {
			return order[i].MaxAbs > order[j].MaxAbs
		}
		return order[i].Number < order[j].Number
	})
	var keep []uint32
	for i := 0; i < len(order) && i < n; i++ {
		keep = append(keep, order[i].Number)
	}
	var names []string
	seen := map[string]bool{}
	for _, s := range report.Summaries {
		for _, r := range s.Ranges {
			if !seen[r.Name] {
				seen[r.Name] = true
				names = append(names, r.Name)
			}
		}
	}
	for _, nm := range names {
		var lo, hi float64
		var loCall, hiCall uint32
		found := false
		for _, s := range report.Summaries {
			for _, r := range s.Ranges {
				if r.Name != nm {
					continue
				}
				if !found || r.Lo < lo {
					lo, loCall = r.Lo, s.Number
				}
				if !found || r.Hi > hi {
					hi, hiCall = r.Hi, s.Number
				}
				found = true
			}
		}
		if found {
			keep = append(keep, loCall, hiCall)
		}
	}
	sort.Slice(keep, func(i, j int) bool { return keep[i] < keep[j] })
	out := keep[:0]
	for i, v := range keep {
		if i == 0 || v != keep[i-1] {
			out = append(out, v)
		}
	}
	return out
}

// Extract copies the calls with the given numbers into a new case file
// (header included), for example the result of Reduce. Errors: the case file is bad.
func Extract(cases *CaseReader, keep []uint32) ([]byte, error) {
	o := EncodeHeader()
	for {
		c, err := cases.NextCall()
		if err != nil {
			return nil, err
		}
		if c == nil {
			return o, nil
		}
		for _, k := range keep {
			if k == c.Number {
				o = append(o, EncodeCall(c)...)
				break
			}
		}
	}
}
