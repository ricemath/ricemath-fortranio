package fortranio

import (
	"fmt"
	"math"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

// MaxKeptDifferences is how many differences a Report keeps.
const MaxKeptDifferences = 20

const (
	maxRepeat = 4096
	markByte  = '\x01'
)

// Tolerance sets the tolerance of a part of a file. A nil field keeps the value of the Options.
type Tolerance struct {
	Abs *float64
	Rel *float64
}

// Rules holds the rules for parts of a file. Make them with ParseRules.
type Rules struct {
	IgnoreLines  []string
	IgnoreRanges [][2]string
	Columns      []ColumnRule
	After        []AfterRule
}

// ColumnRule is a tolerance for the n-th number of each line (n from 1).
type ColumnRule struct {
	Column int
	Tol    Tolerance
}

// AfterRule is a tolerance for the lines after a heading.
type AfterRule struct {
	Pattern string
	Tol     Tolerance
}

// Options are the options of a comparison. DefaultOptions asks for exact numbers.
type Options struct {
	AbsTol        float64
	RelTol        float64
	PrintedDigits bool
	NaNEqual      bool
	ExactBlanks   bool
	Rules         Rules
	WorkLimit     int
}

// DefaultOptions returns the options for an exact comparison.
func DefaultOptions() Options { return Options{WorkLimit: 4_000_000} }

// DiffKind is the kind of a difference.
type DiffKind int

// The kinds of Difference.
const (
	DiffNumber DiffKind = iota
	DiffText
	DiffOnlyA
	DiffOnlyB
)

// Place is a place. A value of 0 means that the field does not apply.
type Place struct {
	LineA, LineB, ColumnA, ColumnB, Index int
	Subscripts                            []int
}

// Difference is one difference.
type Difference struct {
	Kind  DiffKind
	Place Place
	A, B  string
	Ulps  *uint64
}

// Largest is the largest difference of one measure.
type Largest struct {
	Value float64
	Place Place
	A, B  float64
}

// Report is the result of a comparison.
type Report struct {
	Equal            bool
	Compared         int
	EqualBits        int
	WithinTolerance  int
	Outside          int
	TextDifferences  int
	OnlyA, OnlyB     int
	MaxAbs, MaxRel   *Largest
	MaxUlps          uint64
	Differences      []Difference
	Note             string
	hasNote          bool
}

// HasNote tells whether the report has a note.
func (r *Report) HasNote() bool { return r.hasNote }

func containsPattern(line, pattern string) bool {
	rest := line
	for _, piece := range strings.Split(pattern, "*") {
		if piece == "" {
			continue
		}
		at := strings.Index(rest, piece)
		if at < 0 {
			return false
		}
		rest = rest[at+len(piece):]
	}
	return true
}

func parseTolerance(words []string, pos, line int) (Tolerance, error) {
	var tol Tolerance
	for i := 0; i < len(words); i += 2 {
		var slot **float64
		switch words[i] {
		case "abs":
			slot = &tol.Abs
		case "rel":
			slot = &tol.Rel
		default:
			return tol, NewError(Mismatch, "rules", pos, fmt.Sprintf("rules line %d: expected abs or rel", line))
		}
		ok := false
		if i+1 < len(words) {
			if v, err := ParseRealFree(words[i+1]); err == nil && !math.IsInf(v, 0) && !math.IsNaN(v) && v >= 0 {
				x := v
				*slot = &x
				ok = true
			}
		}
		if !ok {
			return tol, NewError(BadNumber, "rules", pos, fmt.Sprintf("rules line %d: bad tolerance", line))
		}
	}
	return tol, nil
}

// ParseRules reads the rules from text. Blank lines and lines that start with `#` are skipped.
func ParseRules(text string) (Rules, error) {
	var rules Rules
	pos := 0
	for n, raw := range strings.Split(text, "\n") {
		at := pos
		pos += len(raw) + 1
		line := strings.TrimSpace(raw)
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		bad := func(why string) error {
			return NewError(Mismatch, "rules", at, fmt.Sprintf("rules line %d: %s", n+1, why))
		}
		word, rest := splitOnce(line)
		switch word {
		case "ignore":
			what, arg := splitOnce(rest)
			if what == "" || (arg == "" && rest == what) {
				return rules, bad("missing pattern")
			}
			switch {
			case what == "line" && arg != "":
				rules.IgnoreLines = append(rules.IgnoreLines, arg)
			case what == "from":
				from, to, found := strings.Cut(arg, " to ")
				if !found {
					return rules, bad("expected: ignore from <pattern> to <pattern>")
				}
				from, to = strings.TrimSpace(from), strings.TrimSpace(to)
				if from == "" || to == "" {
					return rules, bad("empty pattern")
				}
				rules.IgnoreRanges = append(rules.IgnoreRanges, [2]string{from, to})
			default:
				return rules, bad("expected: ignore line <pattern> or ignore from <pattern> to <pattern>")
			}
		case "column":
			words := strings.Fields(rest)
			c := 0
			if len(words) > 0 {
				c, _ = strconv.Atoi(words[0])
			}
			if c < 1 {
				return rules, bad("expected a column number from 1")
			}
			tol, err := parseTolerance(words[1:], at, n+1)
			if err != nil {
				return rules, err
			}
			rules.Columns = append(rules.Columns, ColumnRule{c, tol})
		case "after":
			words := strings.Fields(rest)
			cut := len(words)
			for i, w := range words {
				if w == "abs" || w == "rel" {
					cut = i
					break
				}
			}
			if cut == 0 {
				return rules, bad("missing pattern")
			}
			tol, err := parseTolerance(words[cut:], at, n+1)
			if err != nil {
				return rules, err
			}
			rules.After = append(rules.After, AfterRule{strings.Join(words[:cut], " "), tol})
		default:
			return rules, bad("unknown rule")
		}
	}
	return rules, nil
}

// splitOnce splits at the first white space and trims the rest.
func splitOnce(s string) (string, string) {
	i := strings.IndexFunc(s, unicode.IsSpace)
	if i < 0 {
		return s, ""
	}
	_, w := utf8.DecodeRuneInString(s[i:])
	return s[:i], strings.TrimSpace(s[i+w:])
}

type tok struct {
	col, s, e int
	star      bool
}

func wordByte(c byte) bool {
	return c >= '0' && c <= '9' || c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c == '_'
}

func isDigit(c byte) bool { return c >= '0' && c <= '9' }

func isAlpha(c byte) bool { return c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' }

func numberLen(b string, i int) int {
	n := len(b)
	j := i
	if j < n && (b[j] == '+' || b[j] == '-') {
		j++
	}
	d0 := j
	for j < n && isDigit(b[j]) {
		j++
	}
	digits := j - d0
	point := false
	if j < n && b[j] == '.' {
		point = true
		j++
		f0 := j
		for j < n && isDigit(b[j]) {
			j++
		}
		digits += j - f0
	}
	if digits == 0 {
		return 0
	}
	if j < n {
		k := j
		letter := strings.IndexByte("eEdDqQ", b[k]) >= 0
		if letter {
			k++
		}
		if k < n && (b[k] == '+' || b[k] == '-') && (letter || point) {
			k++
		} else if !letter {
			k = j
		}
		if k > j {
			e0 := k
			for k < n && isDigit(b[k]) {
				k++
			}
			if k > e0 {
				j = k
			}
		}
	}
	return j - i
}

func specialLen(b string, i int) int {
	j := i
	if j < len(b) && (b[j] == '+' || b[j] == '-') {
		j++
	}
	rest := b[j:]
	starts := func(w string) bool { return len(rest) >= len(w) && strings.EqualFold(rest[:len(w)], w) }
	l := 0
	switch {
	case starts("infinity"):
		l = 8
	case starts("inf") || starts("nan"):
		l = 3
	default:
		return 0
	}
	return j - i + l
}

func scan(line string, exact bool) (toks []tok, skel string) {
	n := len(line)
	var raw strings.Builder
	i, textFrom := 0, 0
	for i < n {
		c := line[i]
		prevOK := i == 0 || !wordByte(line[i-1])
		startLike := isDigit(c) || c == '.' || c == '+' || c == '-' || c == '*' || isAlpha(c)
		if !startLike || !prevOK {
			i++
			continue
		}
		var length int
		star := false
		repeat := 1
		vs := i
		switch {
		case c == '*':
			j := i
			for j < n && line[j] == '*' {
				j++
			}
			length = j - i
			star = true
		case isAlpha(c) || ((c == '+' || c == '-') && i+1 < n && isAlpha(line[i+1])):
			length = specialLen(line, i)
		default:
			length = numberLen(line, i)
			allDigits := true
			for _, d := range []byte(line[i : i+length]) {
				if !isDigit(d) {
					allDigits = false
				}
			}
			if length > 0 && i+length < n && line[i+length] == '*' && allDigits {
				v := i + length + 1
				vl := 0
				if v < n {
					vl = max(numberLen(line, v), specialLen(line, v))
				}
				r, err := strconv.Atoi(line[i : i+length])
				if err != nil {
					r = math.MaxInt
				}
				if vl > 0 && r >= 1 && r <= maxRepeat {
					repeat = r
					vs = v
					length = (v - i) + vl
				}
			}
		}
		endOK := i+length >= n || !wordByte(line[i+length])
		if length == 0 || !endOK {
			i++
			for i < n && wordByte(line[i]) {
				i++
			}
			continue
		}
		s, e := i, i+length
		if repeat > 1 {
			s = vs
		}
		raw.WriteString(line[textFrom:i])
		for k := 0; k < repeat; k++ {
			raw.WriteByte(markByte)
			toks = append(toks, tok{col: i + 1, s: s, e: e, star: star})
		}
		i += length
		textFrom = i
	}
	raw.WriteString(line[textFrom:])
	if exact {
		return toks, raw.String()
	}
	var sk strings.Builder
	pending := false
	last := rune(0)
	for _, ch := range raw.String() {
		if ch == ' ' || ch == '\t' {
			pending = true
			continue
		}
		if pending && sk.Len() > 0 && last != markByte && ch != markByte {
			sk.WriteByte(' ')
		}
		pending = false
		sk.WriteRune(ch)
		last = ch
	}
	return toks, sk.String()
}

func pow10(k int) float64 {
	k = min(max(k, -340), 340)
	r := 1.0
	for i := 0; i < max(k, -k); i++ {
		r *= 10
	}
	if k < 0 {
		return 1 / r
	}
	return r
}

// lastPlace is the exponent of 10 of the last printed place of a number text.
func lastPlace(t string) int {
	frac, exp := 0, 0
	inFrac := false
	for i := 0; i < len(t); i++ {
		c := t[i]
		switch {
		case c == '.':
			inFrac = true
		case isDigit(c) && inFrac:
			frac++
		case strings.IndexByte("eEdDqQ+-", c) >= 0 && i > 0:
			j := i
			if isAlpha(t[j]) {
				j++
			}
			neg := j < len(t) && t[j] == '-'
			if j < len(t) && (t[j] == '+' || t[j] == '-') {
				j++
			}
			v := 0
			for j < len(t) && isDigit(t[j]) {
				v = min(v*10+int(t[j]-'0'), math.MaxInt32)
				j++
			}
			if neg {
				v = -v
			}
			return v - frac
		}
	}
	return exp - frac
}

func parseValue(t string) float64 {
	neg := false
	body := t
	switch {
	case strings.HasPrefix(t, "-"):
		neg, body = true, t[1:]
	case strings.HasPrefix(t, "+"):
		body = t[1:]
	}
	var v float64
	switch {
	case len(body) >= 3 && strings.EqualFold(body[:3], "nan"):
		v = math.NaN()
	case len(body) >= 3 && strings.EqualFold(body[:3], "inf"):
		v = math.Inf(1)
	default:
		x, err := ParseRealFree(body)
		if err != nil {
			x = math.NaN()
		}
		v = x
	}
	if neg {
		return -v
	}
	return v
}

func isNaNText(t string) bool {
	t = strings.TrimLeft(t, "+-")
	return len(t) >= 3 && strings.EqualFold(t[:3], "nan")
}

func agree(a, b, abs, rel float64, unit *float64, nanEqual bool) bool {
	if math.IsNaN(a) || math.IsNaN(b) {
		return nanEqual && math.IsNaN(a) && math.IsNaN(b)
	}
	if a == b {
		return true
	}
	if math.IsInf(a, 0) || math.IsInf(b, 0) {
		return false
	}
	d := math.Abs(a - b)
	if d <= abs || d <= rel*math.Max(math.Abs(a), math.Abs(b)) {
		return true
	}
	return unit != nil && d <= *unit*(1+1e-9)
}

func absDiff(a, b uint64) uint64 {
	if a > b {
		return a - b
	}
	return b - a
}

func ulps64(a, b float64) *uint64 {
	if math.IsNaN(a) || math.IsNaN(b) {
		return nil
	}
	k := func(x float64) uint64 {
		bits := math.Float64bits(x)
		if bits>>63 == 1 {
			return ^bits
		}
		return bits | 1<<63
	}
	u := absDiff(k(a), k(b))
	return &u
}

func ulps32(a, b float32) *uint64 {
	if a != a || b != b {
		return nil
	}
	k := func(x float32) uint64 {
		bits := math.Float32bits(x)
		if bits>>31 == 1 {
			return uint64(^bits)
		}
		return uint64(bits | 1<<31)
	}
	u := absDiff(k(a), k(b))
	return &u
}

func clip(s string) string {
	end := min(len(s), 200)
	for end > 0 && end < len(s) && !utf8.RuneStart(s[end]) {
		end--
	}
	return s[:end]
}

func (r *Report) push(d Difference) {
	if len(r.Differences) < MaxKeptDifferences {
		r.Differences = append(r.Differences, d)
	}
}

func (r *Report) measure(a, b float64, place Place) {
	if math.IsInf(a, 0) || math.IsNaN(a) || math.IsInf(b, 0) || math.IsNaN(b) {
		return
	}
	d := math.Abs(a - b)
	if d == 0 {
		return
	}
	rel := d / math.Max(math.Abs(a), math.Abs(b))
	if r.MaxAbs == nil || d > r.MaxAbs.Value {
		r.MaxAbs = &Largest{d, place, a, b}
	}
	if r.MaxRel == nil || rel > r.MaxRel.Value {
		r.MaxRel = &Largest{rel, place, a, b}
	}
}

func (r *Report) finish() *Report {
	r.Equal = r.Outside == 0 && r.TextDifferences == 0 && r.OnlyA == 0 && r.OnlyB == 0
	return r
}

// DifferenceCount is the number of differences of all kinds.
func (r *Report) DifferenceCount() int {
	return r.Outside + r.TextDifferences + r.OnlyA + r.OnlyB
}

// fmtExp formats like Rust `{:e}`: shortest digits, exponent without padding.
func fmtExp(x float64) string {
	s := strconv.FormatFloat(x, 'e', -1, 64)
	m, e, _ := strings.Cut(s, "e")
	n, _ := strconv.Atoi(e)
	return m + "e" + strconv.Itoa(n)
}

// fmtDebug formats like Rust `{:?}` for f64.
func fmtDebug(x float64) string {
	switch {
	case math.IsNaN(x):
		return "NaN"
	case math.IsInf(x, 1):
		return "inf"
	case math.IsInf(x, -1):
		return "-inf"
	}
	a := math.Abs(x)
	if a != 0 && (a < 1e-4 || a >= 1e16) {
		return fmtExp(x)
	}
	s := strconv.FormatFloat(x, 'f', -1, 64)
	if !strings.Contains(s, ".") {
		s += ".0"
	}
	return s
}

func placeText(p Place) string {
	if len(p.Subscripts) > 0 {
		subs := make([]string, len(p.Subscripts))
		for i, v := range p.Subscripts {
			subs[i] = strconv.Itoa(v)
		}
		return fmt.Sprintf("element (%s) index %d", strings.Join(subs, ","), p.Index)
	}
	s := ""
	if p.LineA > 0 {
		s += fmt.Sprintf("A line %d", p.LineA)
		if p.ColumnA > 0 {
			s += fmt.Sprintf(" column %d", p.ColumnA)
		}
	}
	if p.LineB > 0 {
		if s != "" {
			s += ", "
		}
		s += fmt.Sprintf("B line %d", p.LineB)
		if p.ColumnB > 0 {
			s += fmt.Sprintf(" column %d", p.ColumnB)
		}
	}
	if p.Index > 0 {
		s += fmt.Sprintf(", number %d", p.Index)
	}
	return s
}

// ToText returns the report as text for people.
func (r *Report) ToText() string {
	var s strings.Builder
	if r.Equal {
		s.WriteString("EQUAL\n")
	} else {
		s.WriteString("DIFFERENT\n")
	}
	fmt.Fprintf(&s, "numbers compared: %d; equal bits: %d; within tolerance: %d; outside tolerance: %d\n",
		r.Compared, r.EqualBits, r.WithinTolerance, r.Outside)
	fmt.Fprintf(&s, "text differences: %d; lines only in A: %d; lines only in B: %d\n", r.TextDifferences, r.OnlyA, r.OnlyB)
	for _, l := range []struct {
		name string
		v    *Largest
	}{{"absolute", r.MaxAbs}, {"relative", r.MaxRel}} {
		if l.v != nil {
			fmt.Fprintf(&s, "largest %s difference: %s (%s vs %s) at %s\n", l.name, fmtExp(l.v.Value),
				fmtDebug(l.v.A), fmtDebug(l.v.B), placeText(l.v.Place))
		}
	}
	if r.MaxUlps > 0 {
		fmt.Fprintf(&s, "largest difference in units in the last place: %d\n", r.MaxUlps)
	}
	if r.hasNote {
		fmt.Fprintf(&s, "note: %s\n", r.Note)
	}
	if len(r.Differences) > 0 {
		fmt.Fprintf(&s, "first %d of %d differences:\n", len(r.Differences), r.DifferenceCount())
		for _, d := range r.Differences {
			var what string
			switch d.Kind {
			case DiffNumber:
				what = fmt.Sprintf("number %s vs %s", d.A, d.B)
			case DiffText:
				what = fmt.Sprintf("text %q vs %q", d.A, d.B)
			case DiffOnlyA:
				what = fmt.Sprintf("only in A %q", d.A)
			default:
				what = fmt.Sprintf("only in B %q", d.B)
			}
			ulps := ""
			if d.Ulps != nil {
				ulps = fmt.Sprintf(" (%d ulp)", *d.Ulps)
			}
			fmt.Fprintf(&s, "  %s: %s%s\n", placeText(d.Place), what, ulps)
		}
	}
	return s.String()
}

func jnum(x float64) string {
	if math.IsInf(x, 0) || math.IsNaN(x) {
		return "null"
	}
	return fmtExp(x)
}

func jstr(t string) string {
	var s strings.Builder
	s.WriteByte('"')
	for _, c := range t {
		switch {
		case c == '"':
			s.WriteString("\\\"")
		case c == '\\':
			s.WriteString("\\\\")
		case c == '\n':
			s.WriteString("\\n")
		case c == '\r':
			s.WriteString("\\r")
		case c == '\t':
			s.WriteString("\\t")
		case c < 0x20:
			fmt.Fprintf(&s, "\\u%04x", c)
		default:
			s.WriteRune(c)
		}
	}
	s.WriteByte('"')
	return s.String()
}

func jplace(p Place) string {
	subs := make([]string, len(p.Subscripts))
	for i, v := range p.Subscripts {
		subs[i] = strconv.Itoa(v)
	}
	return fmt.Sprintf("{\"line_a\":%d,\"line_b\":%d,\"column_a\":%d,\"column_b\":%d,\"index\":%d,\"subscripts\":[%s]}",
		p.LineA, p.LineB, p.ColumnA, p.ColumnB, p.Index, strings.Join(subs, ","))
}

// ToJSON returns the report as JSON. A number that is not finite is written as null.
func (r *Report) ToJSON() string {
	var s strings.Builder
	fmt.Fprintf(&s, "{\"equal\":%t,\"compared\":%d,\"equal_bits\":%d,\"within_tolerance\":%d,\"outside\":%d,\"text_differences\":%d,\"only_a\":%d,\"only_b\":%d,\"max_ulps\":%d",
		r.Equal, r.Compared, r.EqualBits, r.WithinTolerance, r.Outside, r.TextDifferences, r.OnlyA, r.OnlyB, r.MaxUlps)
	for _, l := range []struct {
		name string
		v    *Largest
	}{{"max_abs", r.MaxAbs}, {"max_rel", r.MaxRel}} {
		fmt.Fprintf(&s, ",\"%s\":", l.name)
		if l.v == nil {
			s.WriteString("null")
		} else {
			fmt.Fprintf(&s, "{\"value\":%s,\"a\":%s,\"b\":%s,\"place\":%s}", jnum(l.v.Value), jnum(l.v.A), jnum(l.v.B), jplace(l.v.Place))
		}
	}
	s.WriteString(",\"note\":")
	if r.hasNote {
		s.WriteString(jstr(r.Note))
	} else {
		s.WriteString("null")
	}
	s.WriteString(",\"differences\":[")
	for i, d := range r.Differences {
		if i > 0 {
			s.WriteByte(',')
		}
		kind := [...]string{"number", "text", "only_a", "only_b"}[d.Kind]
		ulps := "null"
		if d.Ulps != nil {
			ulps = strconv.FormatUint(*d.Ulps, 10)
		}
		fmt.Fprintf(&s, "{\"kind\":\"%s\",\"place\":%s,\"a\":%s,\"b\":%s,\"ulps\":%s}", kind, jplace(d.Place), jstr(d.A), jstr(d.B), ulps)
	}
	s.WriteString("]}")
	return s.String()
}

type ln struct {
	no    int
	text  string
	after int
}

// rustLines splits like Rust str::lines.
func rustLines(text string) []string {
	if text == "" {
		return nil
	}
	parts := strings.Split(text, "\n")
	if parts[len(parts)-1] == "" {
		parts = parts[:len(parts)-1]
	}
	for i, p := range parts {
		parts[i] = strings.TrimSuffix(p, "\r")
	}
	return parts
}

func selectLines(text string, rules *Rules) []ln {
	var out []ln
	after := 0
	inRange := -1
	for i, line := range rustLines(text) {
		for k, a := range rules.After {
			if containsPattern(line, a.Pattern) {
				after = k + 1
				break
			}
		}
		ignored := false
		for _, p := range rules.IgnoreLines {
			if containsPattern(line, p) {
				ignored = true
				break
			}
		}
		if inRange >= 0 {
			ignored = true
			if containsPattern(line, rules.IgnoreRanges[inRange][1]) {
				inRange = -1
			}
		} else {
			for r, rg := range rules.IgnoreRanges {
				if containsPattern(line, rg[0]) {
					ignored = true
					if !containsPattern(line, rg[1]) {
						inRange = r
					}
					break
				}
			}
		}
		if !ignored {
			out = append(out, ln{i + 1, line, after})
		}
	}
	return out
}

func toleranceFor(opts *Options, after, index int) (float64, float64) {
	abs, rel := opts.AbsTol, opts.RelTol
	if after > 0 {
		t := opts.Rules.After[after-1].Tol
		if t.Abs != nil {
			abs = *t.Abs
		}
		if t.Rel != nil {
			rel = *t.Rel
		}
	}
	for _, c := range opts.Rules.Columns {
		if c.Column == index {
			if c.Tol.Abs != nil {
				abs = *c.Tol.Abs
			}
			if c.Tol.Rel != nil {
				rel = *c.Tol.Rel
			}
		}
	}
	return abs, rel
}

func comparePair(la, lb ln, opts *Options, rep *Report) {
	ta, sa := scan(la.text, opts.ExactBlanks)
	tb, sb := scan(lb.text, opts.ExactBlanks)
	if sa != sb || len(ta) != len(tb) {
		rep.TextDifferences++
		rep.push(Difference{Kind: DiffText, Place: Place{LineA: la.no, LineB: lb.no}, A: clip(la.text), B: clip(lb.text)})
		return
	}
	for k := range ta {
		x, y := ta[k], tb[k]
		xa, xb := la.text[x.s:x.e], lb.text[y.s:y.e]
		rep.Compared++
		place := Place{LineA: la.no, LineB: lb.no, ColumnA: x.col, ColumnB: y.col, Index: k + 1}
		var ok bool
		switch {
		case x.star || y.star:
			ok = x.star && y.star
			if ok {
				rep.EqualBits++
			}
		case xa == xb && !isNaNText(xa):
			rep.EqualBits++
			continue
		default:
			a, b := parseValue(xa), parseValue(xb)
			abs, rel := toleranceFor(opts, la.after, k+1)
			var unit *float64
			if opts.PrintedDigits {
				u := pow10(max(lastPlace(xa), lastPlace(xb)))
				unit = &u
			}
			ok = agree(a, b, abs, rel, unit, opts.NaNEqual)
			rep.measure(a, b, place)
			if ok {
				if math.Float64bits(a) == math.Float64bits(b) {
					rep.EqualBits++
				} else {
					rep.WithinTolerance++
				}
			}
		}
		if !ok {
			rep.Outside++
			rep.push(Difference{Kind: DiffNumber, Place: place, A: xa, B: xb})
		}
	}
}

func onlyLine(l ln, aSide bool, rep *Report) {
	var place Place
	d := Difference{}
	t := clip(l.text)
	if aSide {
		place.LineA = l.no
		rep.OnlyA++
		d.Kind, d.A = DiffOnlyA, t
	} else {
		place.LineB = l.no
		rep.OnlyB++
		d.Kind, d.B = DiffOnlyB, t
	}
	d.Place = place
	rep.push(d)
}

// CompareText compares two texts by their numbers. Each line is cut into
// numbers (Fortran forms, `3*1.5`, `***`, `Inf`, `NaN`) and other text. The
// other text must be equal after blanks are joined. Lines that only one text
// has are found with a longest common subsequence of the lines. Any input
// gives a report.
func CompareText(a, b string, opts Options) *Report {
	la, lb := selectLines(a, &opts.Rules), selectLines(b, &opts.Rules)
	rep := &Report{}
	n, m := len(la), len(lb)
	if n == m {
		for i := 0; i < n; i++ {
			comparePair(la[i], lb[i], &opts, rep)
		}
		return rep.finish()
	}
	same := func(x, y ln) bool {
		_, sx := scan(x.text, opts.ExactBlanks)
		_, sy := scan(y.text, opts.ExactBlanks)
		return sx == sy
	}
	p := 0
	for p < n && p < m && same(la[p], lb[p]) {
		comparePair(la[p], lb[p], &opts, rep)
		p++
	}
	s := 0
	for s < n-p && s < m-p && same(la[n-1-s], lb[m-1-s]) {
		s++
	}
	ma, mb := la[p:n-s], lb[p:m-s]
	for _, op := range align(ma, mb, &opts, rep) {
		switch {
		case op[0] >= 0 && op[1] >= 0:
			comparePair(ma[op[0]], mb[op[1]], &opts, rep)
		case op[0] >= 0:
			onlyLine(ma[op[0]], true, rep)
		case op[1] >= 0:
			onlyLine(mb[op[1]], false, rep)
		}
	}
	for k := s - 1; k >= 0; k-- {
		comparePair(la[n-1-k], lb[m-1-k], &opts, rep)
	}
	return rep.finish()
}

// align returns pairs of the longest common subsequence; -1 marks a line of one side only.
func align(ma, mb []ln, opts *Options, rep *Report) [][2]int {
	x, y := len(ma), len(mb)
	var ops [][2]int
	if x == 0 || y == 0 || x > opts.WorkLimit/max(y, 1) || x*y > opts.WorkLimit {
		if x != 0 && y != 0 {
			rep.Note, rep.hasNote = "the line alignment is too large; lines were compared one by one", true
		}
		for i := 0; i < max(x, y); i++ {
			op := [2]int{-1, -1}
			if i < x {
				op[0] = i
			}
			if i < y {
				op[1] = i
			}
			ops = append(ops, op)
		}
		return ops
	}
	keys := func(side []ln) []string {
		out := make([]string, len(side))
		for i, l := range side {
			_, out[i] = scan(l.text, opts.ExactBlanks)
		}
		return out
	}
	ka, kb := keys(ma), keys(mb)
	width := y + 1
	t := make([]uint32, (x+1)*width)
	for i := x - 1; i >= 0; i-- {
		for j := y - 1; j >= 0; j-- {
			if ka[i] == kb[j] {
				t[i*width+j] = t[(i+1)*width+j+1] + 1
			} else {
				t[i*width+j] = max(t[(i+1)*width+j], t[i*width+j+1])
			}
		}
	}
	i, j := 0, 0
	for i < x && j < y {
		switch {
		case ka[i] == kb[j]:
			ops = append(ops, [2]int{i, j})
			i++
			j++
		case t[(i+1)*width+j] >= t[i*width+j+1]:
			ops = append(ops, [2]int{i, -1})
			i++
		default:
			ops = append(ops, [2]int{-1, j})
			j++
		}
	}
	for ; i < x; i++ {
		ops = append(ops, [2]int{i, -1})
	}
	for ; j < y; j++ {
		ops = append(ops, [2]int{-1, j})
	}
	return ops
}

func checkShape(la, lb int, shape []int) error {
	total := 1
	for _, d := range shape {
		if d < 0 {
			return NewError(BadArgument, "shape", 0, "an extent is negative")
		}
		if d != 0 && total > math.MaxInt/d {
			return NewError(Limit, "shape", 0, "the shape is too large")
		}
		total *= d
	}
	if la != total || lb != total {
		return NewError(Mismatch, "shape", 0, "the length of an array does not match the shape")
	}
	return nil
}

func compareArraysWith(a, b []float64, shape []int, opts Options, ulps func(int) *uint64) (*Report, error) {
	if err := checkShape(len(a), len(b), shape); err != nil {
		return nil, err
	}
	rep := &Report{}
	for k := range a {
		x, y := a[k], b[k]
		rep.Compared++
		u := ulps(k)
		if u != nil {
			rep.MaxUlps = max(rep.MaxUlps, *u)
		}
		subs := make([]int, 0, len(shape))
		kk := k
		for _, d := range shape {
			subs = append(subs, kk%d+1)
			kk /= d
		}
		place := Place{Index: k + 1, Subscripts: subs}
		rep.measure(x, y, place)
		if agree(x, y, opts.AbsTol, opts.RelTol, nil, opts.NaNEqual) {
			if math.Float64bits(x) == math.Float64bits(y) {
				rep.EqualBits++
			} else {
				rep.WithinTolerance++
			}
		} else {
			rep.Outside++
			rep.push(Difference{Kind: DiffNumber, Place: place, A: fmtDebug(x), B: fmtDebug(y), Ulps: u})
		}
	}
	return rep.finish(), nil
}

// CompareArrays compares two float64 arrays of the same shape in column-major
// order. Subscripts start at 1. Errors: Mismatch when a length differs from the
// product of the shape; Limit when that product overflows; BadArgument for a
// negative extent.
func CompareArrays(a, b []float64, shape []int, opts Options) (*Report, error) {
	return compareArraysWith(a, b, shape, opts, func(k int) *uint64 {
		if k >= len(b) {
			return nil
		}
		return ulps64(a[k], b[k])
	})
}

// CompareArraysF32 is like CompareArrays for float32; the units in the last place are those of float32.
func CompareArraysF32(a, b []float32, shape []int, opts Options) (*Report, error) {
	wa, wb := make([]float64, len(a)), make([]float64, len(b))
	for i, v := range a {
		wa[i] = float64(v)
	}
	for i, v := range b {
		wb[i] = float64(v)
	}
	return compareArraysWith(wa, wb, shape, opts, func(k int) *uint64 {
		if k >= len(b) {
			return nil
		}
		return ulps32(a[k], b[k])
	})
}
