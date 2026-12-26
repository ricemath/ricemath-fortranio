package fortranio

import (
	"slices"
	"testing"
)

func TestFixedColumns(t *testing.T) {
	cases := []struct {
		line   string
		widths []int
		tabs   bool
		want   []string
	}{
		{"  12  3.5abc", []int{4, 2, 3}, false, []string{"  12", "  ", "3.5"}},
		{"ab", []int{1, 1, 3}, false, []string{"a", "b", ""}},
		{"1\t2", []int{8, 1}, true, []string{"1       ", "2"}},
		{"", []int{2, 0}, false, []string{"", ""}},
		{"abc", nil, false, []string{}},
		{"äö", []int{1, 1}, false, []string{"ä", "ö"}},
	}
	for _, c := range cases {
		got, err := FixedColumns(c.line, c.widths, c.tabs)
		if err != nil || !slices.Equal(got, c.want) {
			t.Errorf("%q: %q %v", c.line, got, err)
		}
	}
	if _, err := FixedColumns("a", []int{-1}, false); KindOf(err) != BadArgument {
		t.Error("negative width")
	}
	if s, err := ExpandTabs("a\tb"); err != nil || s != "a       b" {
		t.Errorf("%q %v", s, err)
	}
}
