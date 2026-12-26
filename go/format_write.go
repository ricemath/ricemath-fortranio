package fortranio

import (
	"io"
	"math"
	"math/bits"
	"strconv"
	"strings"
	"unicode/utf8"
)

// MaxWriteWork is the maximum characters and items one WriteFormatted call may process.
const MaxWriteWork = 20_000_000

type roundMode int

const (
	rmEven roundMode = iota
	rmUp
	rmDown
	rmZero
	rmAway
)

func expandFloat(x float64) ([]byte, int) {
	a := math.Abs(x)
	if a == 0 || math.IsNaN(a) || math.IsInf(a, 0) {
		return nil, 0
	}
	m, e := decompose(a)
	e += bits.TrailingZeros64(m)
	nf := 0
	if e < 0 {
		nf = -e
	}
	s, _ := DigitsFixed(a, nf)
	intLen := strings.IndexByte(s, '.')
	if intLen < 0 {
		intLen = len(s)
	}
	all := make([]byte, 0, len(s))
	for i := 0; i < len(s); i++ {
		if s[i] != '.' {
			all = append(all, s[i]-'0')
		}
	}
	lz := 0
	for lz < len(all) && all[lz] == 0 {
		lz++
	}
	all = all[lz:]
	for len(all) > 0 && all[len(all)-1] == 0 {
		all = all[:len(all)-1]
	}
	return all, intLen - lz
}

func roundDigits(ds []byte, keep int, neg bool, mode roundMode) []byte {
	kp := max(keep, 0)
	n := make([]byte, kp)
	for i := 0; i < kp && i < len(ds); i++ {
		n[i] = ds[i]
	}
	rem := 0
	switch {
	case len(ds) == 0:
		rem = 0
	case keep < 0:
		rem = 1
	case len(ds) <= kp:
		rem = 0
	case ds[kp] < 5:
		rem = 1
	case ds[kp] == 5:
		if len(ds) > kp+1 {
			rem = 3
		} else {
			rem = 2
		}
	default:
		rem = 3
	}
	up := false
	switch {
	case rem == 0 || mode == rmZero:
		up = false
	case mode == rmUp:
		up = !neg
	case mode == rmDown:
		up = neg
	case rem == 1:
		up = false
	case rem == 3 || mode == rmAway:
		up = true
	default:
		up = len(n) > 0 && n[len(n)-1]%2 == 1
	}
	if up {
		carry := true
		for i := len(n) - 1; i >= 0; i-- {
			if n[i] == 9 {
				n[i] = 0
			} else {
				n[i]++
				carry = false
				break
			}
		}
		if carry {
			n = append([]byte{1}, n...)
		}
	}
	return n
}

func limitDigits(ds []byte, pt, keep int) ([]byte, int) {
	ext := keep + 20
	if ext >= len(ds) {
		return ds, pt
	}
	if ext < 0 {
		return nil, pt
	}
	n := roundDigits(ds, ext, false, rmEven)
	if len(n) > ext {
		n = []byte{1}
		pt++
	}
	for len(n) > 0 && n[len(n)-1] == 0 {
		n = n[:len(n)-1]
	}
	return n, pt
}

func digitsToStr(d []byte) string {
	b := make([]byte, len(d))
	for i, x := range d {
		b[i] = '0' + x
	}
	return string(b)
}

func rightPad(s string, w int) string {
	n := utf8.RuneCountInString(s)
	if n >= w {
		return s
	}
	return strings.Repeat(" ", w-n) + s
}

func floorDiv3(a int) int {
	q := a / 3
	if a < 0 && a%3 != 0 {
		q--
	}
	return q
}

func nonFiniteStr(x float64, plus bool, w int) string {
	if math.IsNaN(x) {
		if w == 0 {
			return "NaN"
		}
		if w >= 3 {
			return rightPad("NaN", w)
		}
		return strings.Repeat("*", w)
	}
	sign := ""
	if x < 0 {
		sign = "-"
	} else if plus {
		sign = "+"
	}
	var body string
	if w != 0 && len(sign)+8 <= w {
		body = "Infinity"
	} else if w == 0 || len(sign)+3 <= w {
		body = "Inf"
	} else {
		return strings.Repeat("*", w)
	}
	return rightPad(sign+body, w)
}

type fmtWriter struct {
	vals    []Value
	vi      int
	rec     []rune
	pos     int
	records []string
	scale   int
	plus    bool
	mode    roundMode
	comma   bool
	budget  int
	kind4   bool
}

func (st *fmtWriter) spend(n int) error {
	if n > st.budget {
		return NewError(Limit, "format", 0, "the work of one call is limited")
	}
	st.budget -= n
	return nil
}

func (st *fmtWriter) put(s string) error {
	if err := st.spend(len(s) + 1); err != nil {
		return err
	}
	for _, r := range s {
		if st.pos < len(st.rec) {
			st.rec[st.pos] = r
		} else {
			for len(st.rec) < st.pos {
				st.rec = append(st.rec, ' ')
			}
			st.rec = append(st.rec, r)
		}
		st.pos++
	}
	return nil
}

func (st *fmtWriter) endRecord() error {
	if err := st.spend(len(st.rec) + 1); err != nil {
		return err
	}
	st.records = append(st.records, string(st.rec))
	st.rec = st.rec[:0]
	st.pos = 0
	return nil
}

func (st *fmtWriter) signStr(neg bool) string {
	if neg {
		return "-"
	}
	if st.plus {
		return "+"
	}
	return ""
}

func (st *fmtWriter) pointChar() byte {
	if st.comma {
		return ','
	}
	return '.'
}

func (st *fmtWriter) fit(s string, w int) string {
	if w == 0 {
		return s
	}
	if utf8.RuneCountInString(s) > w {
		return strings.Repeat("*", w)
	}
	return rightPad(s, w)
}

func (st *fmtWriter) fmtInt(v int64, w int, m int, hasM bool) (string, error) {
	if hasM && w > 0 && m > w {
		return "", NewError(BadFormat, "format", 0, "minimum digits larger than the width")
	}
	var digits string
	if !(v == 0 && hasM && m == 0) {
		var u uint64
		if v < 0 {
			u = uint64(-v)
		} else {
			u = uint64(v)
		}
		digits = strconv.FormatUint(u, 10)
	}
	if hasM && len(digits) < m {
		digits = strings.Repeat("0", m-len(digits)) + digits
	}
	if digits == "" {
		return strings.Repeat(" ", max(w, 1)), nil
	}
	return st.fit(st.signStr(v < 0)+digits, w), nil
}

func (st *fmtWriter) fmtRadix(u uint64, base, w, m int, hasM bool) (string, error) {
	if hasM && w > 0 && m > w {
		return "", NewError(BadFormat, "format", 0, "minimum digits larger than the width")
	}
	digits := ""
	if !(u == 0 && hasM && m == 0) {
		digits = strings.ToUpper(strconv.FormatUint(u, base))
	}
	if hasM && len(digits) < m {
		digits = strings.Repeat("0", m-len(digits)) + digits
	}
	return st.fit(digits, w), nil
}

func (st *fmtWriter) fmtF(x float64, w, d, scale int, lead0 bool) string {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return nonFiniteStr(x, st.plus, w)
	}
	neg := math.Signbit(x)
	ds, pt := expandFloat(x)
	keep := pt + d
	if len(ds) > 0 {
		keep += scale
	}
	if st.mode == rmUp || st.mode == rmDown {
		ds2, pt2 := limitDigits(ds, pt, keep)
		keep += pt2 - pt
		ds = ds2
	}
	n := roundDigits(ds, keep, neg, st.mode)
	if len(n) < d {
		pad := make([]byte, d-len(n))
		n = append(pad, n...)
	}
	split := len(n) - d
	zl := 0
	for zl < split && n[zl] == 0 {
		zl++
	}
	intS := digitsToStr(n[zl:split])
	fracS := digitsToStr(n[split:])
	sign := st.signStr(neg)
	ptc := string(st.pointChar())
	build := func(zero bool) string {
		if intS == "" && zero {
			return sign + "0" + ptc + fracS
		}
		return sign + intS + ptc + fracS
	}
	if intS == "" {
		if w == 0 {
			return build(d == 0 || lead0)
		}
		a := build(true)
		if utf8.RuneCountInString(a) <= w {
			return rightPad(a, w)
		}
		if d == 0 {
			return strings.Repeat("*", w)
		}
		b := build(false)
		if utf8.RuneCountInString(b) <= w {
			return rightPad(b, w)
		}
		return strings.Repeat("*", w)
	}
	return st.fit(build(false), w)
}

func (st *fmtWriter) fmtExp(x float64, form, letter byte, w, d int, e int, hasE bool) (string, error) {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return nonFiniteStr(x, st.plus, w), nil
	}
	neg := math.Signbit(x)
	ds, pt := expandFloat(x)
	zero := len(ds) == 0
	k := st.scale
	e10 := pt
	if zero {
		e10 = 0
	}
	var nd, intd int
	switch form {
	case 'S':
		nd, intd = d+1, 1
	case 'N':
		sci := 0
		if !zero {
			sci = e10 - 1
		}
		q := floorDiv3(sci) * 3
		intd = sci - q + 1
		nd = d + intd
	default:
		if k > 0 {
			nd, intd = d+1, k
		} else {
			nd, intd = d+k, k
		}
	}
	if nd <= 0 || (form == 'E' && k > d+1) {
		return "", NewError(BadFormat, "format", 0, "scale factor out of range for the digits")
	}
	var n []byte
	if zero {
		n = make([]byte, nd)
	} else {
		n = roundDigits(ds, nd, neg, st.mode)
	}
	if len(n) > nd {
		n = n[:nd]
		e10++
		if form == 'N' {
			sci := e10 - 1
			q := floorDiv3(sci) * 3
			intd = sci - q + 1
			n = make([]byte, d+intd)
			n[0] = 1
		}
	}
	exp := 0
	if !zero {
		switch form {
		case 'S':
			exp = e10 - 1
		case 'N':
			exp = floorDiv3(e10-1) * 3
		default:
			exp = e10 - k
		}
	}
	a := exp
	if a < 0 {
		a = -a
	}
	ov := 1 + d
	if neg || st.plus {
		ov++
	}
	if w == 0 && !hasE {
		hasE = true
		if st.kind4 {
			e = 2
		} else {
			e = 3
		}
	}
	esign := "+"
	if exp < 0 {
		esign = "-"
	}
	var es string
	if hasE {
		t := strconv.Itoa(a)
		if len(t) > e {
			if w == 0 {
				return strings.Repeat("*", ov), nil
			}
			return strings.Repeat("*", w), nil
		}
		es = string(letter) + esign + strings.Repeat("0", e-len(t)) + t
	} else if a <= 99 {
		t := strconv.Itoa(a)
		if len(t) < 2 {
			t = "0" + t
		}
		es = string(letter) + esign + t
	} else if a <= 999 {
		es = esign + strconv.Itoa(a)
	} else {
		return strings.Repeat("*", w), nil
	}
	sign := st.signStr(neg)
	ptc := string(st.pointChar())
	build := func(lead bool) string {
		var sb strings.Builder
		sb.WriteString(sign)
		if intd > 0 {
			sb.WriteString(digitsToStr(n[:intd]))
			sb.WriteString(ptc)
			sb.WriteString(digitsToStr(n[intd:]))
		} else {
			if lead {
				sb.WriteByte('0')
			}
			sb.WriteString(ptc)
			sb.WriteString(strings.Repeat("0", -intd))
			sb.WriteString(digitsToStr(n))
		}
		sb.WriteString(es)
		return sb.String()
	}
	if w == 0 {
		return build(true), nil
	}
	sa := build(true)
	if utf8.RuneCountInString(sa) <= w {
		return rightPad(sa, w), nil
	}
	if intd <= 0 {
		sb := build(false)
		if utf8.RuneCountInString(sb) <= w {
			return rightPad(sb, w), nil
		}
	}
	return strings.Repeat("*", w), nil
}

func (st *fmtWriter) fmtG(x float64, w, d, e int, hasE bool, letter byte) (string, error) {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return nonFiniteStr(x, st.plus, w), nil
	}
	if d == 0 && st.scale <= 0 {
		return "", NewError(BadFormat, "format", 0, "G needs d above 0 for a real")
	}
	ds, pt := expandFloat(x)
	e10 := 1
	if len(ds) > 0 {
		d16, pt16 := limitDigits(ds, pt, -4)
		dm := st.mode
		if dm == rmEven {
			dm = rmAway
		}
		n := roundDigits(d16, d, math.Signbit(x), dm)
		e10 = pt16
		if len(n) > d {
			e10++
		}
	}
	if e10 >= 0 && e10 <= d {
		dd := d - e10
		tail := 4
		if hasE {
			tail = e + 2
		}
		if w == 0 {
			return st.fmtF(x, 0, dd, 0, true), nil
		}
		if w <= tail {
			return strings.Repeat("*", w), nil
		}
		s := st.fmtF(x, w-tail, dd, 0, false)
		if strings.HasPrefix(s, "*") {
			return strings.Repeat("*", w), nil
		}
		return s + strings.Repeat(" ", tail), nil
	}
	return st.fmtExp(x, 'E', letter, w, d, e, hasE)
}

func fmtA(t string, w int, hasW bool) string {
	if !hasW {
		return t
	}
	rs := []rune(t)
	if len(rs) >= w {
		return string(rs[:w])
	}
	return rightPad(t, w)
}

func (st *fmtWriter) fmtL(b bool, w int) string {
	c := "F"
	if b {
		c = "T"
	}
	if w == 0 {
		return c
	}
	return rightPad(c, w)
}

func (st *fmtWriter) data(it Item) error {
	v := st.vals[st.vi]
	st.vi++
	st.kind4 = v.Type == KindReal4
	mismatch := NewError(Mismatch, "values", 0, "the value does not agree with the edit descriptor")
	var text string
	var err error
	switch it.Kind {
	case ItemInt:
		if it.Letter == 'I' {
			switch v.Type {
			case KindInt4:
				text, err = st.fmtInt(int64(v.Int4), it.W, it.M, it.HasM)
			case KindInt8:
				text, err = st.fmtInt(v.Int, it.W, it.M, it.HasM)
			default:
				return mismatch
			}
		} else {
			var u uint64
			switch v.Type {
			case KindInt4:
				u = uint64(uint32(v.Int4))
			case KindInt8:
				u = uint64(v.Int)
			case KindReal4:
				u = uint64(math.Float32bits(v.Real4))
			case KindReal8:
				u = math.Float64bits(v.Real8)
			default:
				return mismatch
			}
			base := 16
			if it.Letter == 'B' {
				base = 2
			} else if it.Letter == 'O' {
				base = 8
			}
			text, err = st.fmtRadix(u, base, it.W, it.M, it.HasM)
		}
	case ItemReal:
		if v.Type == KindReal4 || v.Type == KindReal8 {
			x := v.Real8
			if v.Type == KindReal4 {
				x = float64(v.Real4)
			}
			switch {
			case it.Letter == 'F':
				text = st.fmtF(x, it.W, it.D, st.scale, false)
			case it.Letter == 'G':
				text, err = st.fmtG(x, it.W, it.D, it.E, it.HasE, 'E')
			case (it.Letter == 'E' || it.Letter == 'D') && it.Mode == 0:
				text, err = st.fmtExp(x, 'E', it.Letter, it.W, it.D, it.E, it.HasE)
			case it.Letter == 'E' && (it.Mode == 'N' || it.Mode == 'S'):
				text, err = st.fmtExp(x, it.Mode, 'E', it.W, it.D, it.E, it.HasE)
			default:
				return NewError(Unsupported, "format", 0, "this edit descriptor is not written")
			}
		} else if it.Letter == 'G' {
			switch v.Type {
			case KindInt4:
				text, err = st.fmtInt(int64(v.Int4), it.W, 0, false)
			case KindInt8:
				text, err = st.fmtInt(v.Int, it.W, 0, false)
			case KindLogical:
				text = st.fmtL(v.Logical, it.W)
			case KindText:
				text = fmtA(v.Text, it.W, it.W != 0)
			default:
				return mismatch
			}
		} else {
			return mismatch
		}
	case ItemG0:
		switch v.Type {
		case KindReal4:
			d := 9
			if it.HasD {
				d = it.D
			}
			text, err = st.fmtG(float64(v.Real4), 0, d, 0, false, 'E')
		case KindReal8:
			d := 17
			if it.HasD {
				d = it.D
			}
			text, err = st.fmtG(v.Real8, 0, d, 0, false, 'E')
		case KindInt4:
			text, err = st.fmtInt(int64(v.Int4), 0, 0, false)
		case KindInt8:
			text, err = st.fmtInt(v.Int, 0, 0, false)
		case KindLogical:
			text = st.fmtL(v.Logical, 1)
		case KindText:
			text = v.Text
		default:
			return mismatch
		}
	case ItemLogical:
		switch v.Type {
		case KindLogical:
			text = st.fmtL(v.Logical, it.W)
		case KindInt4:
			text = st.fmtL(v.Int4 != 0, it.W)
		case KindInt8:
			text = st.fmtL(v.Int != 0, it.W)
		case KindReal4:
			text = st.fmtL(math.Float32bits(v.Real4)<<1 != 0, it.W)
		case KindReal8:
			text = st.fmtL(math.Float64bits(v.Real8)<<1 != 0, it.W)
		default:
			return mismatch
		}
	case ItemChar:
		if v.Type != KindText {
			return mismatch
		}
		text = fmtA(v.Text, it.W, it.HasW)
	default:
		return mismatch
	}
	if err != nil {
		return err
	}
	return st.put(text)
}

func hasDataNodes(nodes []Node) bool {
	for _, n := range nodes {
		switch n.Item.Kind {
		case ItemInt, ItemReal, ItemG0, ItemLogical, ItemChar:
			return true
		case ItemGroup, ItemUnlimited:
			if hasDataNodes(n.Item.Nodes) {
				return true
			}
		}
	}
	return false
}

func (st *fmtWriter) run(nodes []Node) (bool, error) {
	for _, node := range nodes {
		for range node.Repeat {
			if err := st.spend(1); err != nil {
				return false, err
			}
			done, err := st.item(node.Item)
			if err != nil || done {
				return done, err
			}
		}
	}
	return false, nil
}

func (st *fmtWriter) item(it Item) (bool, error) {
	switch it.Kind {
	case ItemInt, ItemReal, ItemG0, ItemLogical, ItemChar:
		if st.vi >= len(st.vals) {
			return true, nil
		}
		return false, st.data(it)
	case ItemText:
		return false, st.put(it.Text)
	case ItemX, ItemTR:
		st.pos += it.W
	case ItemT:
		st.pos = max(it.W-1, 0)
	case ItemTL:
		st.pos = max(st.pos-it.W, 0)
	case ItemSlash:
		return false, st.endRecord()
	case ItemColon:
		return st.vi >= len(st.vals), nil
	case ItemSign:
		st.plus = it.Text == "SP"
	case ItemScale:
		st.scale = it.Scale
	case ItemBlank:
	case ItemDecimal:
		st.comma = it.Text == "DC"
	case ItemRound:
		switch it.Text {
		case "RU":
			st.mode = rmUp
		case "RD":
			st.mode = rmDown
		case "RZ":
			st.mode = rmZero
		case "RC":
			st.mode = rmAway
		default:
			st.mode = rmEven
		}
	case ItemGroup:
		return st.run(it.Nodes)
	case ItemUnlimited:
		if !hasDataNodes(it.Nodes) {
			return false, NewError(NoData, "format", 0, "the unlimited group has no data descriptor")
		}
		for {
			done, err := st.run(it.Nodes)
			if err != nil || done {
				return done, err
			}
		}
	}
	return false, nil
}

func flattenValues(values []Value) []Value {
	out := make([]Value, 0, len(values))
	for _, v := range values {
		switch v.Type {
		case KindComplex4:
			out = append(out, Real4Value(real(v.Complex4)), Real4Value(imag(v.Complex4)))
		case KindComplex8:
			out = append(out, Real8Value(real(v.Complex8)), Real8Value(imag(v.Complex8)))
		default:
			out = append(out, v)
		}
	}
	return out
}

// WriteFormatted formats values according to f and returns the records without line ends.
func WriteFormatted(f *Format, values []Value) ([]string, error) {
	if f == nil {
		return nil, NewError(BadArgument, "format", 0, "format is nil")
	}
	st := fmtWriter{vals: flattenValues(values), budget: MaxWriteWork}
	restart := 0
	for i := len(f.Items) - 1; i >= 0; i-- {
		k := f.Items[i].Item.Kind
		if k == ItemGroup || k == ItemUnlimited {
			restart = i
			break
		}
	}
	start := 0
	for {
		done, err := st.run(f.Items[start:])
		if err != nil {
			return nil, err
		}
		if done || st.vi >= len(st.vals) {
			break
		}
		if !hasDataNodes(f.Items[restart:]) {
			return nil, NewError(NoData, "format", 0, "values are left and the format has no data descriptor")
		}
		if err := st.endRecord(); err != nil {
			return nil, err
		}
		start = restart
	}
	if err := st.endRecord(); err != nil {
		return nil, err
	}
	return st.records, nil
}

// WriteFormattedTo writes each formatted record followed by '\n' to w.
func WriteFormattedTo(w io.Writer, f *Format, values []Value) error {
	if w == nil {
		return NewError(BadArgument, "w", 0, "writer is nil")
	}
	recs, err := WriteFormatted(f, values)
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
