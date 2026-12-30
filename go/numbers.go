package fortranio

import (
	"io"
	"math"
	"math/big"
	"math/bits"
	"strconv"
	"strings"
)

// Blanks tells how blanks inside a numeric field are read.
type Blanks int

// The blank modes.
const (
	BlankNull Blanks = iota
	BlankZero
)

const bigExp = 1_000_000_000_000

type scanKind int

const (
	scFinite scanKind = iota
	scInf
	scNaN
)

type scanned struct {
	neg   bool
	kind  scanKind
	digit string
	exp10 int64
}

func isDigit(c byte) bool { return c >= '0' && c <= '9' }
func isAlpha(c byte) bool { return (c|0x20) >= 'a' && (c|0x20) <= 'z' }
func isHex(c byte) bool   { return isDigit(c) || ((c|0x20) >= 'a' && (c|0x20) <= 'f') }
func isExpLetter(c byte) bool {
	switch c {
	case 'e', 'E', 'd', 'D', 'q', 'Q':
		return true
	}
	return false
}

type scanner struct {
	b   []byte
	pos []int
	end int
	arg string
}

func (s *scanner) bad(i int, r string) *Error {
	p := s.end
	if i < len(s.pos) {
		p = s.pos[i]
	}
	return NewError(BadNumber, s.arg, p, r)
}

func (s *scanner) scan(d int, hasD bool, scale int64) (*scanned, error) {
	b := s.b
	i := 0
	neg := false
	if len(b) > 0 && (b[0] == '+' || b[0] == '-') {
		neg = b[0] == '-'
		i = 1
	}
	if i < len(b) && isAlpha(b[i]) && !isExpLetter(b[i]) {
		j := i
		for j < len(b) && isAlpha(b[j]) {
			j++
		}
		switch strings.ToLower(string(b[i:j])) {
		case "inf", "infinity":
			if j == len(b) {
				return &scanned{neg: neg, kind: scInf}, nil
			}
			return nil, s.bad(j, "text after infinity")
		case "nan":
			if j == len(b) {
				return &scanned{neg: neg, kind: scNaN}, nil
			}
			if b[j] == '(' && b[len(b)-1] == ')' && !strings.Contains(string(b[j+1:len(b)-1]), ")") {
				return &scanned{neg: neg, kind: scNaN}, nil
			}
			return nil, s.bad(j, "bad text after nan")
		}
		return nil, s.bad(i, "unknown word, expected inf, infinity or nan")
	}
	var digits []byte
	for i < len(b) && isDigit(b[i]) {
		digits = append(digits, b[i])
		i++
	}
	fracLen := 0
	hasPoint := false
	if i < len(b) && b[i] == '.' {
		hasPoint = true
		i++
		for i < len(b) && isDigit(b[i]) {
			digits = append(digits, b[i])
			fracLen++
			i++
		}
	}
	if len(digits) == 0 {
		if hasD && i == len(b) {
			return &scanned{neg: neg, digit: "0"}, nil
		}
		return nil, s.bad(i, "no digits")
	}
	hasExp := false
	var ev int64
	if i < len(b) {
		c := b[i]
		eneg := false
		if isExpLetter(c) {
			i++
		} else if c != '+' && c != '-' {
			return nil, s.bad(i, "unexpected character in number")
		}
		if i < len(b) && (b[i] == '+' || b[i] == '-') {
			eneg = b[i] == '-'
			i++
		}
		start := i
		for i < len(b) && isDigit(b[i]) {
			ev = min(ev*10+int64(b[i]-'0'), bigExp)
			i++
		}
		if i == start {
			return nil, s.bad(i, "missing digits of the exponent")
		}
		if i != len(b) {
			return nil, s.bad(i, "unexpected character after the exponent")
		}
		hasExp = true
		if eneg {
			ev = -ev
		}
	}
	frac := int64(min(d, bigExp))
	if hasPoint {
		frac = int64(fracLen)
	}
	exp10 := ev - frac
	if !hasExp {
		exp10 -= scale
	}
	first := 0
	for first < len(digits)-1 && digits[first] == '0' {
		first++
	}
	return &scanned{neg: neg, digit: string(digits[first:]), exp10: exp10}, nil
}

func (s *scanned) float(bitSize int) float64 {
	switch s.kind {
	case scInf:
		if s.neg {
			return math.Inf(-1)
		}
		return math.Inf(1)
	case scNaN:
		return math.NaN()
	}
	t := s.digit + "e" + strconv.FormatInt(s.exp10, 10)
	if s.neg {
		t = "-" + t
	}
	v, _ := strconv.ParseFloat(t, bitSize) // a range error gives the infinity or zero wanted
	return v
}

func freeScanner(text string) (*scanner, error) {
	blank := func(c byte) bool { return c == ' ' || c == '\t' }
	start := 0
	for start < len(text) && blank(text[start]) {
		start++
	}
	stop := len(text)
	for stop > start && blank(text[stop-1]) {
		stop--
	}
	if start == stop {
		return nil, NewError(BadNumber, "text", len(text), "empty text, a number is missing")
	}
	pos := make([]int, 0, stop-start)
	for i := start; i < stop; i++ {
		pos = append(pos, i)
	}
	return &scanner{b: []byte(text[start:stop]), pos: pos, end: len(text), arg: "text"}, nil
}

func parseFree(text string, bitSize int) (float64, error) {
	sc, err := freeScanner(text)
	if err != nil {
		return 0, err
	}
	s, err := sc.scan(0, false, 0)
	if err != nil {
		return 0, err
	}
	return s.float(bitSize), nil
}

// ParseRealFree reads a real number in free form, rounded once to float64.
func ParseRealFree(text string) (float64, error) { return parseFree(text, 64) }

// ParseRealFreeF32 reads a real number in free form, rounded once to float32.
func ParseRealFreeF32(text string) (float32, error) {
	v, err := parseFree(text, 32)
	return float32(v), err
}

// ReadRealFree reads all of r and parses it as ParseRealFree does. It reads
// at most maxBytes bytes; more input gives a Limit error.
func ReadRealFree(r io.Reader, maxBytes int) (float64, error) {
	data, err := io.ReadAll(io.LimitReader(r, int64(maxBytes)+1))
	if err != nil {
		return 0, err
	}
	if len(data) > maxBytes {
		return 0, NewError(Limit, "r", maxBytes, "input is longer than maxBytes")
	}
	return ParseRealFree(string(data))
}

func cleanField(text string, w int, blanks Blanks) *scanner {
	w = max(w, 0)
	field := text[:min(len(text), w)]
	s := &scanner{end: len(field), arg: "text"}
	for i := 0; i < len(field); i++ {
		c := field[i]
		if c == ' ' {
			if blanks == BlankZero && len(s.b) > 0 {
				s.b = append(s.b, '0')
				s.pos = append(s.pos, i)
			}
		} else {
			s.b = append(s.b, c)
			s.pos = append(s.pos, i)
		}
	}
	return s
}

func parseField(text string, w, d, scale int, blanks Blanks, bitSize int) (float64, error) {
	if w < 0 {
		return 0, NewError(BadArgument, "w", 0, "width is negative")
	}
	if d < 0 {
		return 0, NewError(BadArgument, "d", 0, "digits after the point is negative")
	}
	sc := cleanField(text, w, blanks)
	if len(sc.b) == 0 {
		return 0, nil
	}
	s, err := sc.scan(d, true, int64(scale))
	if err != nil {
		return 0, err
	}
	return s.float(bitSize), nil
}

// ParseRealField reads a real by the rules of the F, E, D and G input.
func ParseRealField(text string, w, d, scale int, blanks Blanks) (float64, error) {
	return parseField(text, w, d, scale, blanks, 64)
}

// ParseRealFieldF32 is ParseRealField with a float32 result.
func ParseRealFieldF32(text string, w, d, scale int, blanks Blanks) (float32, error) {
	v, err := parseField(text, w, d, scale, blanks, 32)
	return float32(v), err
}

func parseDigits(text string, w int, radix uint64, blanks Blanks) (neg bool, v uint64, err error) {
	if w < 0 {
		return false, 0, NewError(BadArgument, "w", 0, "width is negative")
	}
	sc := cleanField(text, w, blanks)
	b := sc.b
	if len(b) == 0 {
		return false, 0, nil
	}
	i := 0
	if b[0] == '+' || b[0] == '-' {
		neg = b[0] == '-'
		i = 1
	}
	if i == len(b) {
		return false, 0, sc.bad(i, "no digits")
	}
	for ; i < len(b); i++ {
		dig, e := strconv.ParseUint(string(b[i]), 16, 8)
		if !isHex(b[i]) || e != nil || dig >= radix {
			return false, 0, sc.bad(i, "not a digit of this base")
		}
		hi, lo := bits.Mul64(v, radix)
		sum, carry := bits.Add64(lo, dig, 0)
		if hi != 0 || carry != 0 {
			return false, 0, NewError(Overflow, "text", sc.pos[i], "value too large for 64 bits")
		}
		v = sum
	}
	return neg, v, nil
}

// ParseIntField reads an integer of the I edit descriptor.
func ParseIntField(text string, w int, blanks Blanks) (int64, error) {
	neg, v, err := parseDigits(text, w, 10, blanks)
	if err != nil {
		return 0, err
	}
	over := NewError(Overflow, "text", 0, "value too large for int64")
	if neg {
		if v > 1<<63 {
			return 0, over
		}
		return int64(-v), nil
	}
	if v > math.MaxInt64 {
		return 0, over
	}
	return int64(v), nil
}

// ParseRadixField reads the B, O or Z edit descriptor; radix is 2, 8 or 16.
func ParseRadixField(text string, w int, radix uint32, blanks Blanks) (uint64, error) {
	if radix != 2 && radix != 8 && radix != 16 {
		return 0, NewError(BadArgument, "radix", 0, "base must be 2, 8 or 16")
	}
	neg, v, err := parseDigits(text, w, uint64(radix), blanks)
	if err != nil {
		return 0, err
	}
	if neg {
		return -v, nil
	}
	return v, nil
}

// ParseLogicalField reads the L edit descriptor.
func ParseLogicalField(text string, w int) (bool, error) {
	if w < 0 {
		return false, NewError(BadArgument, "w", 0, "width is negative")
	}
	b := text[:min(len(text), w)]
	i := 0
	for i < len(b) && b[i] == ' ' {
		i++
	}
	if i < len(b) && b[i] == '.' {
		i++
	}
	if i >= len(b) {
		return false, NewError(BadLogical, "text", i, "the field has no T or F")
	}
	switch b[i] {
	case 'T', 't':
		return true, nil
	case 'F', 'f':
		return false, nil
	}
	return false, NewError(BadLogical, "text", i, "expected T or F")
}

// scaledRound returns round(m * 2^e * 10^p), a tie to the even integer.
func scaledRound(m uint64, e int, p int64) *big.Int {
	n := new(big.Int).SetUint64(m)
	d := big.NewInt(1)
	if e > 0 {
		n.Lsh(n, uint(e))
	} else {
		d.Lsh(d, uint(-e))
	}
	ap := p
	if ap < 0 {
		ap = -ap
	}
	pow := new(big.Int).Exp(big.NewInt(10), big.NewInt(ap), nil)
	if p > 0 {
		n.Mul(n, pow)
	} else {
		d.Mul(d, pow)
	}
	q, r := new(big.Int).QuoRem(n, d, new(big.Int))
	r.Lsh(r, 1)
	if c := r.Cmp(d); c > 0 || (c == 0 && q.Bit(0) == 1) {
		q.Add(q, big.NewInt(1))
	}
	return q
}

func decompose(x float64) (uint64, int) {
	b := math.Float64bits(x)
	exp := int((b >> 52) & 0x7FF)
	frac := b & (1<<52 - 1)
	if exp == 0 {
		return frac, -1074
	}
	return frac | 1<<52, exp - 1075
}

// DigitsFixed returns |x| rounded to d decimals, as exact decimal text. For
// NaN and infinity the text is empty. A negative d gives a BadArgument error.
func DigitsFixed(x float64, d int) (string, error) {
	if d < 0 {
		return "", NewError(BadArgument, "d", 0, "digits after the point is negative")
	}
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return "", nil
	}
	m, e := decompose(x)
	s := scaledRound(m, e, int64(d)).String()
	if len(s) < d+1 {
		s = strings.Repeat("0", d+1-len(s)) + s
	}
	if d > 0 {
		s = s[:len(s)-d] + "." + s[len(s)-d:]
	}
	return s, nil
}

// DigitsExp returns the n significant decimal digits of |x| and the decimal
// exponent k, so that |x| is about d.ddd * 10^k, correctly rounded. For zero
// the digits are n zeros. For NaN, infinity or n = 0 the digits are empty.
func DigitsExp(x float64, n int) (string, int, error) {
	if n < 0 {
		return "", 0, NewError(BadArgument, "n", 0, "digit count is negative")
	}
	if math.IsNaN(x) || math.IsInf(x, 0) || n == 0 {
		return "", 0, nil
	}
	if x == 0 {
		return strings.Repeat("0", n), 0, nil
	}
	m, e := decompose(x)
	e2 := int64(e) + int64(64-bits.LeadingZeros64(m)) - 1
	k := (e2 * 78913) >> 18
	var last string
	for range 8 {
		last = scaledRound(m, e, int64(n)-1-k).String()
		switch {
		case len(last) == n:
			return last, int(k), nil
		case len(last) > n:
			k++
		default:
			k--
		}
	}
	return last, int(k), nil
}

// WriteDigitsFixed writes DigitsFixed(x, d) to w.
func WriteDigitsFixed(w io.Writer, x float64, d int) error {
	s, err := DigitsFixed(x, d)
	if err != nil {
		return err
	}
	_, err = io.WriteString(w, s)
	return err
}
