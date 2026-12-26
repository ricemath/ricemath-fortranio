package fortranio

import (
	"bufio"
	"fmt"
	"io"
	"math"
	"strings"
)

// Limits of ReadFormatted.
const (
	MaxReadWork  = 5_000_000
	MaxReadField = 4096
)

// ReadOptions configures ReadFormattedWith.
type ReadOptions struct {
	Pad bool
}

type fmtReader struct {
	recs   [][]rune
	ri     int
	pos    int
	scale  int
	blanks Blanks
	comma  bool
	kinds  []Kind
	ki     int
	hasH   bool
	half8  float64
	half4  float32
	out    []Value
	pad    bool
	budget int
}

func (st *fmtReader) fail(it Item, col int, kind ErrorKind, why string) error {
	desc := (Node{Repeat: 1, Item: it}).String()
	return NewError(kind, "records", col, fmt.Sprintf("record %d, column %d, descriptor %s: %s", st.ri+1, col+1, desc, why))
}

func (st *fmtReader) field(it Item, w int) (string, error) {
	if st.ri >= len(st.recs) {
		return "", st.fail(it, 0, EndOfInput, "no more records")
	}
	if w == 0 {
		return "", st.fail(it, st.pos, Unsupported, "a width of 0 on input")
	}
	rec := st.recs[st.ri]
	start := min(st.pos, len(rec))
	end := min(st.pos+w, len(rec))
	if end-start < w && !st.pad && st.pos+w > len(rec) {
		return "", st.fail(it, st.pos, EndOfInput, "the record is too short")
	}
	got := end - start
	if got < w && w > MaxReadField {
		return "", st.fail(it, st.pos, Limit, "a field wider than 4096 in a short record")
	}
	var sb strings.Builder
	sb.WriteString(string(rec[start:end]))
	if got < w {
		sb.WriteString(strings.Repeat(" ", w-got))
	}
	st.pos += w
	return sb.String(), nil
}

func (st *fmtReader) readReal(it Item, w, d int, wide bool) (float64, float32, error) {
	col := st.pos
	f, err := st.field(it, w)
	if err != nil {
		return 0, 0, err
	}
	if st.comma {
		f = strings.ReplaceAll(f, ",", ".")
	}
	if wide {
		v, err := ParseRealField(f, len(f), d, st.scale, st.blanks)
		if err != nil {
			e := err.(*Error)
			return 0, 0, st.fail(it, col+e.Position, e.Kind, e.Reason)
		}
		return v, 0, nil
	}
	v, err := ParseRealFieldF32(f, len(f), d, st.scale, st.blanks)
	if err != nil {
		e := err.(*Error)
		return 0, 0, st.fail(it, col+e.Position, e.Kind, e.Reason)
	}
	return 0, v, nil
}

func (st *fmtReader) data(it Item) error {
	k := st.kinds[st.ki]
	col := st.pos
	switch {
	case it.Kind == ItemInt && (k.Type == KindInt4 || k.Type == KindInt8):
		f, err := st.field(it, it.W)
		if err != nil {
			return err
		}
		var v int64
		if it.Letter == 'I' {
			v, err = ParseIntField(f, len(f), st.blanks)
		} else {
			radix := uint32(16)
			if it.Letter == 'B' {
				radix = 2
			} else if it.Letter == 'O' {
				radix = 8
			}
			var u uint64
			u, err = ParseRadixField(f, len(f), radix, st.blanks)
			if err == nil {
				if k.Type == KindInt4 {
					v = int64(int32(uint32(u)))
				} else {
					v = int64(u)
				}
			}
		}
		if err != nil {
			e := err.(*Error)
			return st.fail(it, col+e.Position, e.Kind, e.Reason)
		}
		if k.Type == KindInt8 {
			st.out = append(st.out, IntValue(v))
		} else {
			if v < math.MinInt32 || v > math.MaxInt32 {
				return st.fail(it, col, Overflow, "value too large for 4 bytes")
			}
			st.out = append(st.out, Int4Value(int32(v)))
		}
		st.ki++
	case it.Kind == ItemReal && it.Mode != 'X' && (k.Type == KindReal4 || k.Type == KindReal8):
		a, b, err := st.readReal(it, it.W, it.D, k.Type == KindReal8)
		if err != nil {
			return err
		}
		if k.Type == KindReal8 {
			st.out = append(st.out, Real8Value(a))
		} else {
			st.out = append(st.out, Real4Value(b))
		}
		st.ki++
	case it.Kind == ItemReal && (k.Type == KindComplex4 || k.Type == KindComplex8):
		wide := k.Type == KindComplex8
		a, b, err := st.readReal(it, it.W, it.D, wide)
		if err != nil {
			return err
		}
		if !st.hasH {
			st.hasH, st.half8, st.half4 = true, a, b
		} else {
			st.hasH = false
			if wide {
				st.out = append(st.out, Complex8Value(st.half8, a))
			} else {
				st.out = append(st.out, Complex4Value(st.half4, b))
			}
			st.ki++
		}
	case it.Kind == ItemLogical && k.Type == KindLogical:
		f, err := st.field(it, it.W)
		if err != nil {
			return err
		}
		v, err := ParseLogicalField(f, len(f))
		if err != nil {
			e := err.(*Error)
			return st.fail(it, col+e.Position, e.Kind, e.Reason)
		}
		st.out = append(st.out, LogicalValue(v))
		st.ki++
	case it.Kind == ItemChar && k.Type == KindText:
		w := k.Length
		if it.HasW {
			w = it.W
		}
		f := ""
		if w > 0 {
			var err error
			f, err = st.field(it, w)
			if err != nil {
				return err
			}
		}
		rs := []rune(f)
		var s string
		if len(rs) >= k.Length {
			s = string(rs[len(rs)-k.Length:])
		} else {
			s = string(rs) + strings.Repeat(" ", k.Length-len(rs))
		}
		st.out = append(st.out, TextValue(s))
		st.ki++
	case it.Kind == ItemG0:
		return st.fail(it, col, Unsupported, "G0 is not read by this function")
	default:
		return st.fail(it, col, Mismatch, "the descriptor does not agree with the kind of the value")
	}
	return nil
}

func (st *fmtReader) run(nodes []Node) (bool, error) {
	for _, node := range nodes {
		for range node.Repeat {
			if st.budget == 0 {
				return false, NewError(Limit, "format", 0, "too much work for one call")
			}
			st.budget--
			done, err := st.item(node.Item)
			if err != nil || done {
				return done, err
			}
		}
	}
	return false, nil
}

func (st *fmtReader) item(it Item) (bool, error) {
	switch it.Kind {
	case ItemInt, ItemReal, ItemG0, ItemLogical, ItemChar:
		if st.ki >= len(st.kinds) {
			return true, nil
		}
		return false, st.data(it)
	case ItemText:
		return false, st.fail(it, st.pos, Unsupported, "text in a format for input")
	case ItemX, ItemTR:
		st.pos += it.W
	case ItemT:
		st.pos = max(it.W-1, 0)
	case ItemTL:
		st.pos = max(st.pos-it.W, 0)
	case ItemSlash:
		st.ri++
		st.pos = 0
	case ItemColon:
		return st.ki >= len(st.kinds), nil
	case ItemSign, ItemRound:
	case ItemScale:
		st.scale = it.Scale
	case ItemBlank:
		if it.Text == "BZ" {
			st.blanks = BlankZero
		} else {
			st.blanks = BlankNull
		}
	case ItemDecimal:
		st.comma = it.Text == "DC"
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

// ReadFormatted reads values from records using f with Pad enabled.
func ReadFormatted(f *Format, records []string, kinds []Kind) ([]Value, error) {
	return ReadFormattedWith(f, records, kinds, ReadOptions{Pad: true})
}

// ReadFormattedWith reads values from records using f and opts.
func ReadFormattedWith(f *Format, records []string, kinds []Kind, opts ReadOptions) ([]Value, error) {
	if f == nil {
		return nil, NewError(BadArgument, "format", 0, "format is nil")
	}
	for _, k := range kinds {
		if k.Type == KindText && k.Length < 0 {
			return nil, NewError(BadArgument, "kinds", 0, "text length is negative")
		}
	}
	if len(kinds) == 0 {
		return nil, nil
	}
	recs := make([][]rune, len(records))
	for i, r := range records {
		recs[i] = []rune(r)
	}
	st := fmtReader{recs: recs, kinds: kinds, pad: opts.Pad, budget: MaxReadWork}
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
		if done || st.ki >= len(st.kinds) {
			break
		}
		if !hasDataNodes(f.Items[restart:]) {
			return nil, NewError(NoData, "format", 0, "values are left and the format has no data descriptor")
		}
		st.ri++
		st.pos = 0
		start = restart
	}
	return st.out, nil
}

// ReadFormattedFrom reads records line by line from r and parses them with f.
func ReadFormattedFrom(r io.Reader, f *Format, kinds []Kind) ([]Value, error) {
	if r == nil {
		return nil, NewError(BadArgument, "r", 0, "reader is nil")
	}
	var records []string
	sc := bufio.NewScanner(r)
	for sc.Scan() {
		records = append(records, sc.Text())
	}
	if err := sc.Err(); err != nil {
		return nil, err
	}
	return ReadFormatted(f, records, kinds)
}
