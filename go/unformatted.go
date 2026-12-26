package fortranio

import (
	"encoding/binary"
	"fmt"
	"math"
	"strconv"
	"strings"
)

// Endian is the byte order of the markers and the data of an unformatted file.
type Endian int

// The byte orders.
const (
	Little Endian = iota
	Big
)

// MarkerSize is the size of the record markers in bytes: 4 or 8.
type MarkerSize int

// The marker sizes.
const (
	Marker4 MarkerSize = 4
	Marker8 MarkerSize = 8
)

// Layout is the marker size and byte order of a sequential unformatted file.
type Layout struct {
	Marker MarkerSize
	Endian Endian
}

// AllLayouts lists the four layouts, in the order that DetectLayout tries them.
var AllLayouts = [4]Layout{{Marker4, Little}, {Marker4, Big}, {Marker8, Little}, {Marker8, Big}}

// String describes the layout, for example "4-byte little-endian markers".
func (l Layout) String() string {
	e := "little-endian"
	if l.Endian == Big {
		e = "big-endian"
	}
	return fmt.Sprintf("%d-byte %s markers", int(l.Marker), e)
}

// unfErr builds an error of the unformatted module. The kinds map as follows:
// a marker larger than the file is Limit, a marker mismatch is Mismatch, a cut
// file or record is EndOfInput, bytes left are Mismatch, a bad record number or
// value is BadArgument, and a bad layout text is BadFormat.
func unfErr(kind ErrorKind, pos int64, record int, reason string) error {
	if record > 0 {
		reason = fmt.Sprintf("record %d: %s", record, reason)
	}
	return NewError(kind, "unformatted", int(min(pos, math.MaxInt)), reason)
}

func (l Layout) order() byteOrder {
	if l.Endian == Big {
		return binary.BigEndian
	}
	return binary.LittleEndian
}

// readMarker reads a marker; missing bytes read as zero.
func (l Layout) readMarker(b []byte) int64 {
	var buf [8]byte
	m := int(l.Marker)
	copy(buf[:m], b)
	if l.Marker == Marker4 {
		return int64(int32(l.order().Uint32(buf[:4])))
	}
	return int64(l.order().Uint64(buf[:]))
}

func (l Layout) pushMarker(out []byte, v int64) []byte {
	if l.Marker == Marker4 {
		v32 := int32(math.MaxInt32)
		if v >= math.MinInt32 && v <= math.MaxInt32 {
			v32 = int32(v)
		}
		return l.order().AppendUint32(out, uint32(v32))
	}
	return l.order().AppendUint64(out, uint64(v))
}

func absU64(v int64) uint64 {
	if v < 0 {
		return uint64(-v) // also right for the minimum, which wraps to itself
	}
	return uint64(v)
}

func checkLen(length uint64, pos int64, m int, fileLen uint64, record int) error {
	if length > fileLen {
		return unfErr(Limit, pos, record, "the marker is larger than the file")
	}
	end := uint64(pos) + uint64(m)*2 + length
	if end < length || end > fileLen {
		return unfErr(EndOfInput, int64(fileLen), record, "the file ends inside the record")
	}
	return nil
}

func checkAfter(m2 int64, length uint64, inRecord bool, pos int64, record int) error {
	want := int64(math.MaxInt64)
	if length <= math.MaxInt64 {
		want = int64(length)
	}
	if inRecord {
		want = -want
	}
	if m2 != want {
		return unfErr(Mismatch, pos, record, "the marker after the data differs from the marker before it")
	}
	return nil
}

// Records reads the records of an in-memory sequential unformatted file.
type Records struct {
	data   []byte
	layout Layout
	pos    int
	record int
	failed bool
}

// NewRecords starts reading data with the layout.
func NewRecords(data []byte, layout Layout) *Records { return &Records{data: data, layout: layout} }

// Position is the byte position of the next record.
func (r *Records) Position() int { return r.pos }

func (r *Records) sub(inRecord bool) (start, length int, more bool, err error) {
	m := int(r.layout.Marker)
	pos := r.pos
	fileLen := uint64(len(r.data))
	if len(r.data)-pos < m {
		return 0, 0, false, unfErr(EndOfInput, int64(fileLen), r.record, "the file ends inside a marker")
	}
	m1 := r.layout.readMarker(r.data[pos:])
	l64 := absU64(m1)
	if err = checkLen(l64, int64(pos), m, fileLen, r.record); err != nil {
		return
	}
	length = int(l64)
	after := pos + m + length
	m2 := r.layout.readMarker(r.data[after:])
	if err = checkAfter(m2, l64, inRecord, int64(after), r.record); err != nil {
		return
	}
	r.pos = after + m
	return pos + m, length, m1 < 0, nil
}

// Next returns the next record. ok is false at the end of the data. After an
// error, Next returns ok false. The record may share memory with the data.
func (r *Records) Next() (rec []byte, ok bool, err error) {
	if r.failed || r.pos >= len(r.data) {
		return nil, false, nil
	}
	r.record++
	rec, err = r.nextRecord()
	if err != nil {
		r.failed = true
		return nil, true, err
	}
	return rec, true, nil
}

func (r *Records) nextRecord() ([]byte, error) {
	start, length, more, err := r.sub(false)
	if err != nil {
		return nil, err
	}
	if !more {
		return r.data[start : start+length : start+length], nil
	}
	joined := append([]byte(nil), r.data[start:start+length]...)
	for more {
		if r.pos >= len(r.data) {
			return nil, unfErr(EndOfInput, int64(len(r.data)), r.record, "the file ends before the last subrecord of the record")
		}
		s, l, mo, err := r.sub(true)
		if err != nil {
			return nil, err
		}
		joined = append(joined, r.data[s:s+l]...)
		more = mo
	}
	return joined, nil
}

// DefaultMaxSubrecord is the largest subrecord that gfortran writes.
const DefaultMaxSubrecord = 2_147_483_639

// RecordWriter writes records with markers into memory.
type RecordWriter struct {
	layout Layout
	maxSub int
	out    []byte
}

// NewRecordWriter makes a writer for the layout.
func NewRecordWriter(layout Layout) *RecordWriter {
	return &RecordWriter{layout: layout, maxSub: DefaultMaxSubrecord}
}

// SetMaxSubrecord sets the largest subrecord, kept between 1 and the largest marker value.
func (w *RecordWriter) SetMaxSubrecord(n int) {
	top := math.MaxInt64
	if w.layout.Marker == Marker4 {
		top = math.MaxInt32
	}
	w.maxSub = min(max(n, 1), top)
}

// WriteRecord writes one record, split into subrecords when it is longer than the largest subrecord.
func (w *RecordWriter) WriteRecord(data []byte) {
	if len(data) == 0 {
		w.out = w.layout.pushMarker(w.out, 0)
		w.out = w.layout.pushMarker(w.out, 0)
		return
	}
	count := (len(data) + w.maxSub - 1) / w.maxSub
	for i := 0; i < count; i++ {
		chunk := data[i*w.maxSub : min((i+1)*w.maxSub, len(data))]
		l := int64(len(chunk))
		before, after := l, l
		if i+1 < count {
			before = -l
		}
		if i > 0 {
			after = -l
		}
		w.out = w.layout.pushMarker(w.out, before)
		w.out = append(w.out, chunk...)
		w.out = w.layout.pushMarker(w.out, after)
	}
}

// Bytes returns the bytes written so far.
func (w *RecordWriter) Bytes() []byte { return w.out }

// DetectionKind tells how many layouts fit.
type DetectionKind int

// The results of DetectLayout.
const (
	DetectNoMatch DetectionKind = iota
	DetectOne
	DetectSeveral
)

// Detection is the result of DetectLayout.
type Detection struct {
	Kind    DetectionKind
	Layouts []Layout
}

func fits(first []byte, fileLen uint64, layout Layout) bool {
	m := int(layout.Marker)
	pos, checked := 0, 0
	inRecord := false
	for {
		if pos == len(first) {
			if uint64(pos) >= fileLen && inRecord {
				return false
			}
			break
		}
		if len(first)-pos < m {
			if uint64(len(first)) >= fileLen {
				return false
			}
			break
		}
		m1 := layout.readMarker(first[pos:])
		length := absU64(m1)
		if checkLen(length, int64(pos), m, fileLen, 0) != nil {
			return false
		}
		checked++
		if uint64(pos)+uint64(m)*2+length > uint64(len(first)) {
			break // the second marker is not in the bytes given
		}
		after := pos + m + int(length)
		if checkAfter(layout.readMarker(first[after:]), length, inRecord, 0, 0) != nil {
			return false
		}
		inRecord = m1 < 0
		pos = after + m
	}
	return checked > 0
}

// DetectLayout finds the layouts that fit the first bytes of a file of fileLen bytes.
func DetectLayout(first []byte, fileLen uint64) Detection {
	var found []Layout
	for _, l := range AllLayouts {
		if fits(first, fileLen, l) {
			found = append(found, l)
		}
	}
	switch len(found) {
	case 0:
		return Detection{Kind: DetectNoMatch}
	case 1:
		return Detection{Kind: DetectOne, Layouts: found}
	}
	return Detection{Kind: DetectSeveral, Layouts: found}
}

// FieldKind is the type of an item of a record layout text.
type FieldKind int

// The kinds of item.
const (
	FieldInt FieldKind = iota + 1
	FieldReal
	FieldComplex
	FieldLogical
	FieldText
)

// FieldSpec is an item of a record layout, repeated Repeat times. Size is the
// byte size of the value, or the length of text.
type FieldSpec struct {
	Repeat int
	Kind   FieldKind
	Size   int
}

// Limits of ParseLayout.
const (
	MaxLayoutItems = 4096
	MaxRepeat      = 1_000_000
)

// ParseLayout reads a record layout such as "i4,3*r8,a10". Errors: BadFormat
// for a bad item, Limit for too many items or a repeat count above MaxRepeat.
func ParseLayout(text string) ([]FieldSpec, error) {
	var out []FieldSpec
	offset := 0
	for _, piece := range strings.Split(text, ",") {
		at := int64(offset + len(piece) - len(strings.TrimLeft(piece, " \t\r\n")))
		offset += len(piece) + 1
		item := strings.TrimSpace(piece)
		if len(out) >= MaxLayoutItems {
			return nil, unfErr(Limit, at, 0, "too many items in the layout")
		}
		bad := func(why string) error { return unfErr(BadFormat, at, 0, why) }
		rep, kind := 1, item
		if r, k, found := strings.Cut(item, "*"); found {
			n, err := strconv.ParseUint(strings.TrimSpace(r), 10, 63)
			if err != nil {
				return nil, bad("the repeat count is not a number")
			}
			if n == 0 {
				return nil, bad("the repeat count is 0")
			}
			if n > MaxRepeat {
				return nil, unfErr(Limit, at, 0, "the repeat count is too large")
			}
			rep, kind = int(n), strings.TrimSpace(k)
		}
		if kind == "" {
			return nil, bad("the item needs a letter and a size, for example i4")
		}
		letter := kind[0] | 0x20
		size, err := strconv.ParseUint(kind[1:], 10, 32)
		if err != nil {
			return nil, bad("the item needs a letter and a size, for example i4")
		}
		var spec FieldSpec
		switch {
		case letter == 'i' && (size == 1 || size == 2 || size == 4 || size == 8):
			spec = FieldSpec{rep, FieldInt, int(size)}
		case letter == 'r' && (size == 4 || size == 8):
			spec = FieldSpec{rep, FieldReal, int(size)}
		case letter == 'c' && (size == 4 || size == 8):
			spec = FieldSpec{rep, FieldComplex, int(size)}
		case letter == 'l' && (size == 1 || size == 2 || size == 4 || size == 8):
			spec = FieldSpec{rep, FieldLogical, int(size)}
		case letter == 'a' && size > 0:
			spec = FieldSpec{rep, FieldText, int(size)}
		default:
			return nil, bad("unknown item or size")
		}
		out = append(out, spec)
	}
	return out, nil
}

// RecordReader reads the values of one record.
type RecordReader struct {
	data   []byte
	pos    int
	endian Endian
	record int
}

// NewRecordReader starts reading a record. record is the number used in errors.
func NewRecordReader(data []byte, endian Endian, record int) *RecordReader {
	return &RecordReader{data: data, endian: endian, record: record}
}

// Position is the byte position in the record.
func (r *RecordReader) Position() int { return r.pos }

// Remaining is the number of unread bytes.
func (r *RecordReader) Remaining() int { return len(r.data) - r.pos }

func (r *RecordReader) endErr() error {
	return unfErr(EndOfInput, int64(r.pos), r.record, "the record has no more bytes")
}

// Bytes reads n bytes. Error: EndOfInput when the record is shorter.
func (r *RecordReader) Bytes(n int) ([]byte, error) {
	if n < 0 || n > r.Remaining() {
		return nil, r.endErr()
	}
	b := r.data[r.pos : r.pos+n]
	r.pos += n
	return b, nil
}

func (r *RecordReader) order() byteOrder {
	if r.endian == Big {
		return binary.BigEndian
	}
	return binary.LittleEndian
}

// Int reads a signed integer of 1, 2, 4 or 8 bytes.
func (r *RecordReader) Int(size int) (int64, error) {
	if size != 1 && size != 2 && size != 4 && size != 8 {
		return 0, unfErr(BadArgument, int64(r.pos), r.record, "an integer has 1, 2, 4 or 8 bytes")
	}
	b, err := r.Bytes(size)
	if err != nil {
		return 0, err
	}
	switch size {
	case 1:
		return int64(int8(b[0])), nil
	case 2:
		return int64(int16(r.order().Uint16(b))), nil
	case 4:
		return int64(int32(r.order().Uint32(b))), nil
	}
	return int64(r.order().Uint64(b)), nil
}

// Real reads a real of 4 or 8 bytes.
func (r *RecordReader) Real(size int) (float64, error) {
	if size != 4 && size != 8 {
		return 0, unfErr(BadArgument, int64(r.pos), r.record, "a real has 4 or 8 bytes")
	}
	b, err := r.Bytes(size)
	if err != nil {
		return 0, err
	}
	if size == 4 {
		return float64(math.Float32frombits(r.order().Uint32(b))), nil
	}
	return math.Float64frombits(r.order().Uint64(b)), nil
}

// Logical reads a logical of 1, 2, 4 or 8 bytes; it is true when a byte is not zero.
func (r *RecordReader) Logical(size int) (bool, error) {
	if size != 1 && size != 2 && size != 4 && size != 8 {
		return false, unfErr(BadArgument, int64(r.pos), r.record, "a logical has 1, 2, 4 or 8 bytes")
	}
	b, err := r.Bytes(size)
	if err != nil {
		return false, err
	}
	for _, x := range b {
		if x != 0 {
			return true, nil
		}
	}
	return false, nil
}

// Finish checks that the record is read to its end. Error: Mismatch.
func (r *RecordReader) Finish() error {
	if r.Remaining() != 0 {
		return unfErr(Mismatch, int64(r.pos), r.record, "bytes are left in the record")
	}
	return nil
}

func (r *RecordReader) one(f FieldSpec) (Value, error) {
	switch f.Kind {
	case FieldInt:
		v, err := r.Int(f.Size)
		return IntValue(v), err
	case FieldReal:
		v, err := r.Real(f.Size)
		if f.Size == 4 {
			return Real4Value(float32(v)), err
		}
		return Real8Value(v), err
	case FieldComplex:
		re, err := r.Real(f.Size)
		if err != nil {
			return Value{}, err
		}
		im, err := r.Real(f.Size)
		if f.Size == 4 {
			return Complex4Value(float32(re), float32(im)), err
		}
		return Complex8Value(re, im), err
	case FieldLogical:
		v, err := r.Logical(f.Size)
		return LogicalValue(v), err
	}
	b, err := r.Bytes(f.Size)
	return TextValue(strings.ToValidUTF8(string(b), "\uFFFD")), err
}

// ReadFields reads the items of a layout, at most maxValues values.
func (r *RecordReader) ReadFields(specs []FieldSpec, maxValues int) ([]Value, error) {
	var out []Value
	for _, s := range specs {
		for i := 0; i < s.Repeat; i++ {
			if len(out) >= maxValues {
				return out, nil
			}
			v, err := r.one(s)
			if err != nil {
				return nil, err
			}
			out = append(out, v)
		}
	}
	return out, nil
}

// RecordEncoder builds the bytes of one record.
type RecordEncoder struct {
	endian Endian
	out    []byte
}

// NewRecordEncoder makes an encoder with the byte order.
func NewRecordEncoder(endian Endian) *RecordEncoder { return &RecordEncoder{endian: endian} }

func (e *RecordEncoder) order() byteOrder { return Layout{Endian: e.endian}.order() }

// PutInt appends an integer of 1, 2, 4 or 8 bytes. Error: BadArgument for another size.
func (e *RecordEncoder) PutInt(size int, v int64) error {
	switch size {
	case 1:
		e.out = append(e.out, byte(v))
	case 2:
		e.out = e.order().AppendUint16(e.out, uint16(v))
	case 4:
		e.out = e.order().AppendUint32(e.out, uint32(v))
	case 8:
		e.out = e.order().AppendUint64(e.out, uint64(v))
	default:
		return unfErr(BadArgument, int64(len(e.out)), 0, "an integer has 1, 2, 4 or 8 bytes")
	}
	return nil
}

// PutReal appends a real of 4 or 8 bytes. Error: BadArgument for another size.
func (e *RecordEncoder) PutReal(size int, v float64) error {
	switch size {
	case 4:
		e.out = e.order().AppendUint32(e.out, math.Float32bits(float32(v)))
	case 8:
		e.out = e.order().AppendUint64(e.out, math.Float64bits(v))
	default:
		return unfErr(BadArgument, int64(len(e.out)), 0, "a real has 4 or 8 bytes")
	}
	return nil
}

// PutLogical appends a logical of 1, 2, 4 or 8 bytes (1 for true, 0 for false).
func (e *RecordEncoder) PutLogical(size int, v bool) error {
	if size != 1 && size != 2 && size != 4 && size != 8 {
		return unfErr(BadArgument, int64(len(e.out)), 0, "a logical has 1, 2, 4 or 8 bytes")
	}
	x := int64(0)
	if v {
		x = 1
	}
	return e.PutInt(size, x)
}

// PutText appends text padded with blanks, or cut, to width bytes.
func (e *RecordEncoder) PutText(text string, width int) {
	b := []byte(text)
	if len(b) > width {
		b = b[:width]
	}
	e.out = append(e.out, b...)
	for i := len(b); i < width; i++ {
		e.out = append(e.out, ' ')
	}
}

// Bytes returns the bytes of the record.
func (e *RecordEncoder) Bytes() []byte { return e.out }

type byteOrder interface {
	binary.ByteOrder
	binary.AppendByteOrder
}
