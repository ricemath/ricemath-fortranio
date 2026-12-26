package fortranio

import (
	"fmt"
	"strings"
	"unicode/utf8"
)

// Limits of the FORMAT parser.
const (
	MaxFormatNumber = 100_000
	MaxFormatDepth  = 8
)

// ItemKind identifies a FORMAT edit descriptor or control item.
type ItemKind int

const (
	ItemInt ItemKind = iota + 1
	ItemReal
	ItemG0
	ItemLogical
	ItemChar
	ItemText
	ItemX
	ItemT
	ItemTL
	ItemTR
	ItemSlash
	ItemColon
	ItemSign
	ItemScale
	ItemBlank
	ItemDecimal
	ItemRound
	ItemGroup
	ItemUnlimited
)

// Item is one FORMAT edit descriptor or control item.
type Item struct {
	Kind   ItemKind
	Letter byte
	Mode   byte
	W      int
	HasW   bool
	D      int
	HasD   bool
	M      int
	HasM   bool
	E      int
	HasE   bool
	Scale  int
	Text   string
	Nodes  []Node
}

// Node is an Item with its repeat count (at least 1).
type Node struct {
	Repeat int
	Item   Item
}

// Format is a parsed FORMAT specification.
type Format struct {
	Items []Node
}

type fmtParser struct {
	b   string
	pos int
}

func upperASCII(c byte) byte {
	if c >= 'a' && c <= 'z' {
		return c - 32
	}
	return c
}

func (p *fmtParser) err(kind ErrorKind, pos int, reason string) error {
	return NewError(kind, "text", pos, reason)
}

func (p *fmtParser) skip() {
	for p.pos < len(p.b) && (p.b[p.pos] == ' ' || p.b[p.pos] == '\t') {
		p.pos++
	}
}

func (p *fmtParser) peek() (byte, bool) {
	p.skip()
	if p.pos >= len(p.b) {
		return 0, false
	}
	return upperASCII(p.b[p.pos]), true
}

func (p *fmtParser) eat(c byte) bool {
	if ch, ok := p.peek(); ok && ch == c {
		p.pos++
		return true
	}
	return false
}

func (p *fmtParser) number(what string) (int, error) {
	p.skip()
	start := p.pos
	v := 0
	hasDigit := false
	for p.pos < len(p.b) {
		c := p.b[p.pos]
		if isDigit(c) {
			hasDigit = true
			if v <= MaxFormatNumber {
				v = v*10 + int(c-'0')
			}
			p.pos++
		} else if c == ' ' || c == '\t' {
			p.pos++
		} else {
			break
		}
	}
	if !hasDigit {
		return 0, p.err(BadFormat, start, "missing "+what)
	}
	if v > MaxFormatNumber {
		return 0, p.err(Limit, start, fmt.Sprintf("%s is larger than %d", what, MaxFormatNumber))
	}
	return v, nil
}

func (p *fmtParser) dotNumber(what string) (int, error) {
	if !p.eat('.') {
		return 0, p.err(BadFormat, p.pos, "missing '.' before "+what)
	}
	return p.number(what)
}

func (p *fmtParser) text(quote byte) (Item, error) {
	start := p.pos
	p.pos++
	var out strings.Builder
	for {
		if p.pos >= len(p.b) {
			return Item{}, p.err(BadFormat, start, "the text has no closing quote")
		}
		c := p.b[p.pos]
		if c == quote {
			if p.pos+1 < len(p.b) && p.b[p.pos+1] == quote {
				out.WriteByte(quote)
				p.pos += 2
				continue
			}
			p.pos++
			break
		}
		out.WriteByte(c)
		p.pos++
	}
	return Item{Kind: ItemText, Text: out.String()}, nil
}

func (p *fmtParser) hollerith(n int) (Item, error) {
	start := p.pos
	p.pos++
	if p.pos+n > len(p.b) {
		return Item{}, p.err(BadFormat, start, "the H text is shorter than its count")
	}
	raw := p.b[p.pos : p.pos+n]
	if !utf8.ValidString(raw) {
		return Item{}, p.err(BadFormat, start, "the H count cuts a character")
	}
	p.pos += n
	return Item{Kind: ItemText, Text: raw}, nil
}

func (p *fmtParser) group(depth int) ([]Node, error) {
	if depth > MaxFormatDepth {
		return nil, p.err(Limit, p.pos, "more than 8 nested groups")
	}
	p.pos++
	items, err := p.list(depth)
	if err != nil {
		return nil, err
	}
	if !p.eat(')') {
		return nil, p.err(BadFormat, p.pos, "missing ')' to close the group")
	}
	return items, nil
}

func (p *fmtParser) list(depth int) ([]Node, error) {
	var items []Node
	for {
		c, ok := p.peek()
		if !ok || c == ')' {
			return items, nil
		}
		node, err := p.node(depth)
		if err != nil {
			return nil, err
		}
		sepFree := node.Item.Kind == ItemSlash || node.Item.Kind == ItemColon || node.Item.Kind == ItemScale
		next, hasNext := p.peek()
		startsFree := hasNext && (next == '/' || next == ':')
		items = append(items, node)
		if p.eat(',') {
			nc, nok := p.peek()
			if !nok || nc == ')' {
				return nil, p.err(BadFormat, p.pos, "missing item after ','")
			}
		} else if hasNext && next != ')' && !sepFree && !startsFree {
			return nil, p.err(BadFormat, p.pos, "missing ',' between items")
		}
	}
}

func (p *fmtParser) node(depth int) (Node, error) {
	p.skip()
	start := p.pos
	c, _ := p.peek()
	if c == ',' {
		return Node{}, p.err(BadFormat, p.pos, "missing item before ','")
	}
	if c == '*' {
		p.pos++
		if nc, ok := p.peek(); !ok || nc != '(' {
			return Node{}, p.err(BadFormat, p.pos, "missing '(' after '*'")
		}
		items, err := p.group(depth + 1)
		if err != nil {
			return Node{}, err
		}
		if nc, ok := p.peek(); ok && nc != ')' {
			return Node{}, p.err(BadFormat, p.pos, "the unlimited group must be the last item")
		}
		return Node{Repeat: 1, Item: Item{Kind: ItemUnlimited, Nodes: items}}, nil
	}
	if c == '+' || c == '-' {
		p.pos++
		k, err := p.number("shift count before P")
		if err != nil {
			return Node{}, err
		}
		if !p.eat('P') {
			return Node{}, p.err(BadFormat, p.pos, "missing 'P' after the signed number")
		}
		if c == '-' {
			k = -k
		}
		return Node{Repeat: 1, Item: Item{Kind: ItemScale, Scale: k}}, nil
	}
	if isDigit(c) {
		n, err := p.number("repeat count")
		if err != nil {
			return Node{}, err
		}
		c2, ok := p.peek()
		if ok {
			switch c2 {
			case 'X':
				p.pos++
				return Node{Repeat: 1, Item: Item{Kind: ItemX, W: n}}, nil
			case 'P':
				p.pos++
				return Node{Repeat: 1, Item: Item{Kind: ItemScale, Scale: n}}, nil
			case 'H':
				p.skip()
				it, err := p.hollerith(n)
				return Node{Repeat: 1, Item: it}, err
			}
		}
		if n == 0 {
			return Node{}, p.err(BadFormat, start, "the repeat count must be at least 1")
		}
		if ok && c2 == '(' {
			items, err := p.group(depth + 1)
			return Node{Repeat: n, Item: Item{Kind: ItemGroup, Nodes: items}}, err
		}
		if ok && c2 == '/' {
			p.pos++
			return Node{Repeat: n, Item: Item{Kind: ItemSlash}}, nil
		}
		if ok && strings.ContainsRune("IBOZEFDGLA", rune(c2)) {
			it, err := p.descriptor()
			if err != nil {
				return Node{}, err
			}
			switch it.Kind {
			case ItemInt, ItemReal, ItemG0, ItemLogical, ItemChar:
				return Node{Repeat: n, Item: it}, nil
			default:
				return Node{}, p.err(BadFormat, start, "this item has no repeat count")
			}
		}
		return Node{}, p.err(BadFormat, p.pos, "missing edit descriptor after the repeat count")
	}
	switch c {
	case '(':
		items, err := p.group(depth + 1)
		return Node{Repeat: 1, Item: Item{Kind: ItemGroup, Nodes: items}}, err
	case '\'', '"':
		p.skip()
		it, err := p.text(p.b[p.pos])
		return Node{Repeat: 1, Item: it}, err
	case '/':
		p.pos++
		return Node{Repeat: 1, Item: Item{Kind: ItemSlash}}, nil
	case ':':
		p.pos++
		return Node{Repeat: 1, Item: Item{Kind: ItemColon}}, nil
	default:
		it, err := p.descriptor()
		return Node{Repeat: 1, Item: it}, err
	}
}

func (p *fmtParser) descriptor() (Item, error) {
	start := p.pos
	c, _ := p.peek()
	p.pos++
	switch c {
	case 'I', 'B', 'O', 'Z':
		if c == 'B' {
			if l, ok := p.peek(); ok && (l == 'N' || l == 'Z') {
				p.pos++
				return Item{Kind: ItemBlank, Text: "B" + string(l)}, nil
			}
		}
		w, err := p.number("width")
		if err != nil {
			return Item{}, err
		}
		it := Item{Kind: ItemInt, Letter: c, W: w, HasW: true}
		if nc, ok := p.peek(); ok && nc == '.' {
			m, err := p.dotNumber("minimum digits")
			if err != nil {
				return Item{}, err
			}
			it.M, it.HasM = m, true
		}
		return it, nil
	case 'F':
		w, err := p.number("width")
		if err != nil {
			return Item{}, err
		}
		d, err := p.dotNumber("digits after the point")
		return Item{Kind: ItemReal, Letter: 'F', W: w, HasW: true, D: d, HasD: true}, err
	case 'D':
		if l, ok := p.peek(); ok && (l == 'C' || l == 'P') {
			p.pos++
			return Item{Kind: ItemDecimal, Text: "D" + string(l)}, nil
		}
		fallthrough
	case 'E', 'G':
		var mode byte
		if c == 'E' {
			if l, ok := p.peek(); ok && (l == 'N' || l == 'S' || l == 'X') {
				p.pos++
				mode = l
			}
		}
		w, err := p.number("width")
		if err != nil {
			return Item{}, err
		}
		if c == 'G' && w == 0 {
			it := Item{Kind: ItemG0}
			if nc, ok := p.peek(); ok && nc == '.' {
				d, err := p.dotNumber("digits")
				if err != nil {
					return Item{}, err
				}
				it.D, it.HasD = d, true
			}
			return it, nil
		}
		d, err := p.dotNumber("digits after the point")
		if err != nil {
			return Item{}, err
		}
		it := Item{Kind: ItemReal, Letter: c, Mode: mode, W: w, HasW: true, D: d, HasD: true}
		if c != 'D' {
			if nc, ok := p.peek(); ok && nc == 'E' {
				p.pos++
				e, err := p.number("exponent width")
				if err != nil {
					return Item{}, err
				}
				it.E, it.HasE = e, true
			}
		}
		return it, nil
	case 'L':
		w, err := p.number("width")
		return Item{Kind: ItemLogical, W: w, HasW: true}, err
	case 'A':
		it := Item{Kind: ItemChar}
		if nc, ok := p.peek(); ok && isDigit(nc) {
			w, err := p.number("width")
			if err != nil {
				return Item{}, err
			}
			it.W, it.HasW = w, true
		}
		return it, nil
	case 'X':
		return Item{Kind: ItemX, W: 1}, nil
	case 'T':
		if l, ok := p.peek(); ok && (l == 'L' || l == 'R') {
			p.pos++
			n, err := p.number("position")
			if l == 'L' {
				return Item{Kind: ItemTL, W: n}, err
			}
			return Item{Kind: ItemTR, W: n}, err
		}
		n, err := p.number("position")
		if err != nil {
			return Item{}, err
		}
		if n == 0 {
			return Item{}, p.err(BadFormat, start, "the position of T must be at least 1")
		}
		return Item{Kind: ItemT, W: n}, nil
	case 'S':
		if l, ok := p.peek(); ok && (l == 'P' || l == 'S') {
			p.pos++
			return Item{Kind: ItemSign, Text: "S" + string(l)}, nil
		}
		return Item{Kind: ItemSign, Text: "S"}, nil
	case 'R':
		if l, ok := p.peek(); ok && strings.ContainsRune("UDZNCP", rune(l)) {
			p.pos++
			return Item{Kind: ItemRound, Text: "R" + string(l)}, nil
		}
		return Item{}, p.err(BadFormat, start, "unknown rounding mode after 'R'")
	default:
		return Item{}, p.err(BadFormat, start, "unknown edit descriptor")
	}
}

// ParseFormat parses a FORMAT specification, with or without outer parentheses.
func ParseFormat(text string) (*Format, error) {
	p := fmtParser{b: text}
	var items []Node
	var err error
	if c, ok := p.peek(); ok && c == '(' {
		items, err = p.group(0)
		if err != nil {
			return nil, err
		}
		if _, ok := p.peek(); ok {
			return nil, p.err(BadFormat, p.pos, "text after the closing ')'")
		}
	} else {
		items, err = p.list(0)
		if err != nil {
			return nil, err
		}
		if _, ok := p.peek(); ok {
			return nil, p.err(BadFormat, p.pos, "unmatched ')'")
		}
	}
	return &Format{Items: items}, nil
}

func formatNodes(sb *strings.Builder, nodes []Node) {
	for i, n := range nodes {
		if i > 0 {
			sb.WriteByte(',')
		}
		sb.WriteString(n.String())
	}
}

// String prints a Node in normal form.
func (n Node) String() string {
	var sb strings.Builder
	if n.Repeat != 1 {
		fmt.Fprintf(&sb, "%d", n.Repeat)
	}
	it := n.Item
	switch it.Kind {
	case ItemInt:
		fmt.Fprintf(&sb, "%c%d", it.Letter, it.W)
		if it.HasM {
			fmt.Fprintf(&sb, ".%d", it.M)
		}
	case ItemReal:
		if it.Mode != 0 {
			fmt.Fprintf(&sb, "E%c", it.Mode)
		} else {
			sb.WriteByte(it.Letter)
		}
		fmt.Fprintf(&sb, "%d.%d", it.W, it.D)
		if it.HasE {
			fmt.Fprintf(&sb, "E%d", it.E)
		}
	case ItemG0:
		sb.WriteString("G0")
		if it.HasD {
			fmt.Fprintf(&sb, ".%d", it.D)
		}
	case ItemLogical:
		fmt.Fprintf(&sb, "L%d", it.W)
	case ItemChar:
		sb.WriteByte('A')
		if it.HasW {
			fmt.Fprintf(&sb, "%d", it.W)
		}
	case ItemText:
		sb.WriteByte('\'')
		sb.WriteString(strings.ReplaceAll(it.Text, "'", "''"))
		sb.WriteByte('\'')
	case ItemX:
		fmt.Fprintf(&sb, "%dX", it.W)
	case ItemT:
		fmt.Fprintf(&sb, "T%d", it.W)
	case ItemTL:
		fmt.Fprintf(&sb, "TL%d", it.W)
	case ItemTR:
		fmt.Fprintf(&sb, "TR%d", it.W)
	case ItemSlash:
		sb.WriteByte('/')
	case ItemColon:
		sb.WriteByte(':')
	case ItemSign, ItemBlank, ItemDecimal, ItemRound:
		sb.WriteString(it.Text)
	case ItemScale:
		fmt.Fprintf(&sb, "%dP", it.Scale)
	case ItemGroup:
		sb.WriteByte('(')
		formatNodes(&sb, it.Nodes)
		sb.WriteByte(')')
	case ItemUnlimited:
		sb.WriteString("*(")
		formatNodes(&sb, it.Nodes)
		sb.WriteByte(')')
	}
	return sb.String()
}

// String prints the Format in normal form.
func (f *Format) String() string {
	var sb strings.Builder
	sb.WriteByte('(')
	formatNodes(&sb, f.Items)
	sb.WriteByte(')')
	return sb.String()
}
