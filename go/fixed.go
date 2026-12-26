package fortranio

import "strings"

// TabWidth is the distance between two tab stops.
const TabWidth = 8

// ExpandTabs replaces each tab by blanks up to the next tab stop.
func ExpandTabs(line string) (string, error) {
	var sb strings.Builder
	col := 0
	for _, c := range line {
		if c == '\t' {
			n := TabWidth - col%TabWidth
			sb.WriteString(strings.Repeat(" ", n))
			col += n
		} else {
			sb.WriteRune(c)
			col++
		}
	}
	return sb.String(), nil
}

// FixedColumns cuts a card image into fields of the given widths in
// characters. A negative width is rejected with BadArgument.
func FixedColumns(line string, widths []int, tabs bool) ([]string, error) {
	for _, w := range widths {
		if w < 0 {
			return nil, NewError(BadArgument, "widths", 0, "width is negative")
		}
	}
	if tabs {
		line, _ = ExpandTabs(line)
	}
	rs := []rune(line)
	out := make([]string, 0, len(widths))
	for _, w := range widths {
		n := min(w, len(rs))
		out = append(out, string(rs[:n]))
		rs = rs[n:]
	}
	return out, nil
}
