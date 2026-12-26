package fortranio_test

import (
	"errors"
	"fmt"
	"io"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fortranio/go"
)

// readmeExample is the program on the user page go/README.md.
func readmeExample(out io.Writer) error {
	f, err := fortranio.ParseFormat("(I3,F7.2)")
	if err != nil {
		return err
	}
	records, err := fortranio.WriteFormatted(f, []fortranio.Value{fortranio.IntValue(5), fortranio.Real8Value(0.5)})
	if err != nil {
		return err
	}
	fmt.Fprintf(out, "|%s|\n", records[0])

	x, err := fortranio.ParseRealFree("1.5-3")
	if err != nil {
		return err
	}
	fmt.Fprintln(out, x)

	_, err = fortranio.ParseRealFree("1.5x")
	var fe *fortranio.Error
	if errors.As(err, &fe) {
		fmt.Fprintln(out, fe.Kind, fe.Arg, fe.Position)
	}
	fmt.Fprintln(out, errors.Is(err, fortranio.ErrKind(fortranio.BadNumber)))
	return nil
}

// Example_readme runs the program of the user page and checks its output.
func Example_readme() {
	if err := readmeExample(os.Stdout); err != nil {
		fmt.Println(err)
	}
	// Output:
	// |  5   0.50|
	// 0.0015
	// BadNumber text 3
	// true
}

// TestExampleReadme checks that the output printed on go/README.md equals the
// output of the example.
func TestExampleReadme(t *testing.T) {
	var got strings.Builder
	if err := readmeExample(&got); err != nil {
		t.Fatal(err)
	}
	page, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile("(?s)Output:\n\n```text\n(.*?)```").FindSubmatch(page)
	if m == nil {
		t.Fatal("README.md has no output block")
	}
	if string(m[1]) != got.String() {
		t.Errorf("page output %q, example output %q", m[1], got.String())
	}
}
