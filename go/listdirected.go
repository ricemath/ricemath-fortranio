package fortranio

import (
	"fmt"
	"io"
	"math"
	"strconv"
	"strings"
	"unicode/utf8"
)

// ListOptions configures ReadListWith and ReadListFrom.
type ListOptions struct {
	DecimalComma bool
}

func isListBlank(c byte) bool { return c == ' ' || c == '\t' || c == '\r' || c == '\n' }

type listReader struct {
	b  string
	i  int
	dc bool
}

func (rd *listReader) skipBlanks() {
	for rd.i < len(rd.b) && isListBlank(rd.b[rd.i]) {
		rd.i++
	}
}

func (rd *listReader) isSep(c byte) bool {
	if rd.dc {
		return c == ';'
	}
	return c == ','
}

func (rd *listReader) endsToken(c byte) bool {
	return isListBlank(c) || c == '/' || (c == ',' && !rd.dc) || c == ';'
}

func (rd *listReader) finishValue() error {
	rd.skipBlanks()
	if rd.i < len(rd.b) {
		c := rd.b[rd.i]
		if rd.isSep(c) {
			rd.i++
		} else if c == ';' {
			return NewError(BadNumber, "text", rd.i, "a semicolon is a separator only with decimal comma")
		}
	}
	return nil
}

func (rd *listReader) quotedEnd() (int, error) {
	q := rd.b[rd.i]
	j := rd.i + 1
	for j < len(rd.b) {
		if rd.b[j] == q {
			if j+1 < len(rd.b) && rd.b[j+1] == q {
				j += 2
				continue
			}
			return j + 1, nil
		}
		j++
	}
	return 0, NewError(EndOfInput, "text", len(rd.b), "text in quotes is not closed")
}

func (rd *listReader) tokenEnd(k Kind) (int, error) {
	c := rd.b[rd.i]
	if c == '\'' || c == '"' {
		return rd.quotedEnd()
	}
	if c == '(' && (k.Type == KindComplex4 || k.Type == KindComplex8) {
		if p := strings.IndexByte(rd.b[rd.i:], ')'); p >= 0 {
			return rd.i + p + 1, nil
		}
		return 0, NewError(EndOfInput, "text", len(rd.b), "a complex value is not closed")
	}
	isText := k.Type == KindText
	j := rd.i
	for j < len(rd.b) {
		x := rd.b[j]
		stop := rd.endsToken(x)
		if isText {
			stop = isListBlank(x) || x == '/' || rd.isSep(x)
		}
		if stop {
			break
		}
		j++
	}
	return j, nil
}

func shiftErr(err error, base int) error {
	if e, ok := err.(*Error); ok {
		return NewError(e.Kind, e.Arg, e.Position+base, e.Reason)
	}
	return err
}

func parseRealToken(tok string, dc bool, base int, wide bool) (Value, error) {
	t := tok
	if dc {
		if p := strings.IndexByte(tok, '.'); p >= 0 {
			return Value{}, NewError(BadNumber, "text", base+p, "a point is not a decimal mark with decimal comma")
		}
		t = strings.ReplaceAll(tok, ",", ".")
	}
	if wide {
		v, err := ParseRealFree(t)
		if err != nil {
			return Value{}, shiftErr(err, base)
		}
		return Real8Value(v), nil
	}
	v, err := ParseRealFreeF32(t)
	if err != nil {
		return Value{}, shiftErr(err, base)
	}
	return Real4Value(v), nil
}

func unquoteListText(tok string, length int) Value {
	s := tok
	if len(tok) >= 2 && (tok[0] == '\'' || tok[0] == '"') {
		q := tok[:1]
		inner := tok[1 : len(tok)-1]
		s = strings.ReplaceAll(inner, q+q, q)
		s = strings.ReplaceAll(s, "\r", "")
		s = strings.ReplaceAll(s, "\n", "")
	}
	rs := []rune(s)
	if len(rs) > length {
		rs = rs[:length]
	}
	out := string(rs)
	if len(rs) < length {
		out += strings.Repeat(" ", length-len(rs))
	}
	return TextValue(out)
}

func convertListToken(k Kind, tok string, base int, dc bool) (Value, error) {
	switch k.Type {
	case KindInt4, KindInt8:
		v, err := ParseIntField(tok, len(tok), BlankNull)
		if err != nil {
			return Value{}, shiftErr(err, base)
		}
		if k.Type == KindInt8 {
			return IntValue(v), nil
		}
		if v < math.MinInt32 || v > math.MaxInt32 {
			return Value{}, NewError(Overflow, "text", base, "value too large for 4 bytes")
		}
		return Int4Value(int32(v)), nil
	case KindReal4:
		return parseRealToken(tok, dc, base, false)
	case KindReal8:
		return parseRealToken(tok, dc, base, true)
	case KindLogical:
		v, err := ParseLogicalField(tok, len(tok))
		if err != nil {
			return Value{}, shiftErr(err, base)
		}
		return LogicalValue(v), nil
	case KindText:
		return unquoteListText(tok, k.Length), nil
	case KindComplex4, KindComplex8:
		if !strings.HasPrefix(tok, "(") || !strings.HasSuffix(tok, ")") {
			return Value{}, NewError(BadNumber, "text", base, "a complex value is (real, imaginary)")
		}
		inner := tok[1 : len(tok)-1]
		sep := ","
		if dc {
			sep = ";"
		}
		re, im, ok := strings.Cut(inner, sep)
		if !ok {
			return Value{}, NewError(BadNumber, "text", base, "a complex value needs two parts")
		}
		wide := k.Type == KindComplex8
		a, err := parseRealToken(strings.Trim(re, " \t\r\n"), dc, base+1, wide)
		if err != nil {
			return Value{}, err
		}
		b, err := parseRealToken(strings.Trim(im, " \t\r\n"), dc, base+1, wide)
		if err != nil {
			return Value{}, err
		}
		if wide {
			return Complex8Value(a.Real8, b.Real8), nil
		}
		return Complex4Value(a.Real4, b.Real4), nil
	default:
		return Value{}, NewError(BadArgument, "kinds", base, "unknown value kind")
	}
}

// ReadList reads list-directed values from text into out and reports which slots were set.
func ReadList(text string, kinds []Kind, out []Value) ([]bool, error) {
	return ReadListWith(text, kinds, out, ListOptions{})
}

// ReadListWith reads list-directed values from text into out with options.
func ReadListWith(text string, kinds []Kind, out []Value, opts ListOptions) ([]bool, error) {
	const maxRepeat = 1_000_000_000
	if len(kinds) != len(out) {
		return nil, NewError(Mismatch, "out", 0, "kinds and out have different lengths")
	}
	for _, k := range kinds {
		if k.Type == KindText && k.Length < 0 {
			return nil, NewError(BadArgument, "kinds", 0, "text length is negative")
		}
	}
	set := make([]bool, len(kinds))
	rd := listReader{b: text, dc: opts.DecimalComma}
	slot := 0
	for slot < len(kinds) {
		rd.skipBlanks()
		if rd.i >= len(rd.b) {
			return nil, NewError(EndOfInput, "text", rd.i, "the input ends before all values are read")
		}
		c := rd.b[rd.i]
		if c == '/' {
			break
		}
		loneComma := rd.dc && c == ',' && (rd.i+1 >= len(rd.b) || isListBlank(rd.b[rd.i+1]))
		if rd.isSep(c) || loneComma {
			rd.i++
			slot++
			continue
		}
		repeat := uint64(1)
		star := false
		digits := 0
		for rd.i+digits < len(rd.b) && isDigit(rd.b[rd.i+digits]) {
			digits++
		}
		if digits > 0 && rd.i+digits < len(rd.b) && rd.b[rd.i+digits] == '*' {
			n, err := strconv.ParseUint(text[rd.i:rd.i+digits], 10, 64)
			if err != nil || n == 0 || n > maxRepeat {
				return nil, NewError(Mismatch, "text", rd.i, "the repeat count must be from 1 to 1000000000")
			}
			repeat = n
			star = true
			rd.i += digits + 1
		}
		isNull := star && (rd.i >= len(rd.b) || rd.endsToken(rd.b[rd.i]) || rd.isSep(rd.b[rd.i]))
		if isNull {
			if repeat > uint64(len(kinds)-slot) {
				slot = len(kinds)
			} else {
				slot += int(repeat)
			}
			if err := rd.finishValue(); err != nil {
				return nil, err
			}
			continue
		}
		if rd.i >= len(rd.b) {
			return nil, NewError(EndOfInput, "text", rd.i, "a value is missing after the repeat count")
		}
		start := rd.i
		dcSaved := rd.dc
		if star {
			rd.dc = false
		}
		end, err := rd.tokenEnd(kinds[slot])
		if err != nil {
			return nil, err
		}
		if !rd.dc && (kinds[slot].Type == KindInt4 || kinds[slot].Type == KindInt8) && end < len(rd.b) && rd.b[end] == ';' {
			return nil, NewError(BadNumber, "text", end, "a semicolon is a separator only with decimal comma")
		}
		rd.i = end
		for n := repeat; n > 0 && slot < len(kinds); n-- {
			v, err := convertListToken(kinds[slot], text[start:end], start, rd.dc && !star)
			if err != nil {
				return nil, err
			}
			out[slot] = v
			set[slot] = true
			slot++
		}
		err = rd.finishValue()
		rd.dc = dcSaved
		if err != nil {
			return nil, err
		}
	}
	return set, nil
}

// ReadListFrom reads all of r and parses list-directed values into out.
func ReadListFrom(r io.Reader, kinds []Kind, out []Value, opts ListOptions) ([]bool, error) {
	if r == nil {
		return nil, NewError(BadArgument, "r", 0, "reader is nil")
	}
	data, err := io.ReadAll(r)
	if err != nil {
		return nil, err
	}
	return ReadListWith(string(data), kinds, out, opts)
}

func listRealText(x float64, sig, expDigits, extra int, infShort bool) (string, bool) {
	if math.IsNaN(x) {
		return "NaN", false
	}
	sign := ""
	if math.Signbit(x) {
		sign = "-"
	}
	if math.IsInf(x, 0) {
		if infShort {
			return sign + "Inf", false
		}
		return sign + "Infinity", false
	}
	a := math.Abs(x)
	if a == 0 {
		return sign + "0." + strings.Repeat("0", sig-1), true
	}
	ds, k, _ := DigitsExp(a, sig)
	if k >= -1 && k < sig {
		if k < 0 {
			return sign + "0." + ds, true
		}
		cut := k + 1
		return sign + ds[:cut] + "." + ds[cut:], true
	}
	ds, k, _ = DigitsExp(a, sig+extra)
	esign := "+"
	if k < 0 {
		esign = "-"
		k = -k
	}
	return fmt.Sprintf("%s%s.%sE%s%0*d", sign, ds[:1], ds[1:], esign, expDigits, k), false
}

func listRealItem(x float64, wide bool) string {
	sig, ed, field := 9, 2, 16
	if wide {
		sig, ed, field = 17, 3, 25
	}
	t, isF := listRealText(x, sig, ed, 0, false)
	if isF {
		trail := ed + 2
		return rightPad(t, field-trail) + strings.Repeat(" ", trail)
	}
	return rightPad(t, field)
}

func listComplexItem(re, im float64, wide bool) string {
	sig, ed, total := 9, 2, 35
	if wide {
		sig, ed, total = 17, 3, 53
	}
	a, _ := listRealText(re, sig, ed, 1, true)
	b, _ := listRealText(im, sig, ed, 1, true)
	return rightPad("("+a+","+b+")", total)
}

// WriteList formats values in gfortran list-directed form.
func WriteList(values []Value, lineLength int) ([]string, error) {
	if lineLength < 0 {
		return nil, NewError(BadArgument, "lineLength", 0, "line length is negative")
	}
	var records []string
	var cur strings.Builder
	curLen := 0
	prevText := false
	for _, v := range values {
		var body string
		isText := false
		switch v.Type {
		case KindInt8:
			body = rightPad(strconv.FormatInt(v.Int, 10), 20)
		case KindInt4:
			body = rightPad(strconv.FormatInt(int64(v.Int4), 10), 11)
		case KindReal4:
			body = listRealItem(float64(v.Real4), false)
		case KindReal8:
			body = listRealItem(v.Real8, true)
		case KindComplex4:
			body = listComplexItem(float64(real(v.Complex4)), float64(imag(v.Complex4)), false)
		case KindComplex8:
			body = listComplexItem(real(v.Complex8), imag(v.Complex8), true)
		case KindLogical:
			if v.Logical {
				body = "T"
			} else {
				body = "F"
			}
		case KindText:
			body = v.Text
			isText = true
		default:
			return nil, NewError(BadArgument, "values", 0, "unknown value kind")
		}
		sep := 1
		if isText && prevText {
			sep = 0
		}
		n := utf8.RuneCountInString(body)
		if lineLength > 0 && curLen > 0 && curLen+sep+n > lineLength {
			records = append(records, cur.String())
			cur.Reset()
			curLen = 0
		}
		if curLen == 0 {
			cur.WriteByte(' ')
			curLen = 1
		} else if sep == 1 {
			cur.WriteByte(' ')
			curLen++
		}
		cur.WriteString(body)
		curLen += n
		prevText = isText
	}
	if curLen > 0 {
		records = append(records, cur.String())
	}
	return records, nil
}

// WriteListTo writes each list-directed record followed by '\n' to w.
func WriteListTo(w io.Writer, values []Value, lineLength int) error {
	if w == nil {
		return NewError(BadArgument, "w", 0, "writer is nil")
	}
	recs, err := WriteList(values, lineLength)
	if err != nil {
		return err
	}
	for _, r := range recs {
		if _, err := io.WriteString(w, r+"\n"); err != nil {
			return err
		}
	}
	return nil
}
