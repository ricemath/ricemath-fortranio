// Package fixture reads the oracle files of tests/data and gives each line to a
// test. The files are input data made by the generators in tests/oracle.
package fixture

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
)

// Line is one line of a fixture file.
type Line struct {
	File string // base name of the file, for example numread.out
	No   int    // line number, from 1
	Text string
}

// Fields splits the line at "|" in at most n parts (n <= 0: no limit).
func (l Line) Fields(n int) []string {
	if n <= 0 {
		n = -1
	}
	return strings.SplitN(l.Text, "|", n)
}

// Name names the line for an error text.
func (l Line) Name() string { return fmt.Sprintf("%s:%d", l.File, l.No) }

// Read reads the fixture file path. Each non-empty line must have at least
// minBars "|" characters. An error names the file.
func Read(path string, minBars int) ([]Line, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("fixture %s: %w", path, err)
	}
	if len(data) == 0 {
		return nil, fmt.Errorf("fixture %s: file is empty", path)
	}
	base := filepath.Base(path)
	var out []Line
	for i, text := range strings.Split(strings.TrimRight(string(data), "\n"), "\n") {
		if strings.ContainsRune(text, 0) || strings.Count(text, "|") < minBars {
			return nil, fmt.Errorf("fixture %s:%d: malformed line %q", base, i+1, text)
		}
		out = append(out, Line{File: base, No: i + 1, Text: text})
	}
	return out, nil
}

// Each reads path and calls fn for each line, in order. It stops at the first
// error from fn.
func Each(path string, minBars int, fn func(Line) error) error {
	lines, err := Read(path, minBars)
	if err != nil {
		return err
	}
	for _, l := range lines {
		if err := fn(l); err != nil {
			return err
		}
	}
	return nil
}

// Check compares a result with the Rust result of a fixture line. The
// comparison is exact: the other bindings compare the bit pattern text. An
// error names the fixture line.
func Check(l Line, got, want string) error {
	if got != want {
		return fmt.Errorf("fixture %s: got %q, want %q (line %q)", l.Name(), got, want, l.Text)
	}
	return nil
}
