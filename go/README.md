# fortranio (Go)

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/pages/under-construction.md#vb)

Read and write the text of Fortran programs from Go.

## What it does

The library reads and writes numbers, FORMAT records and list-directed text the way gfortran does. It reads card
images by columns. It prints numbers as exact decimal digits. It uses only the Go standard library.

## Install

```text
go get github.com/ricemath/ricemath-fortranio/go
```

Module path: `github.com/ricemath/ricemath-fortranio/go`. Package: `fortranio`. It needs `go 1.24`.

## Example

```go
f, err := fortranio.ParseFormat("(I3,F7.2)")
records, err := fortranio.WriteFormatted(f, []fortranio.Value{fortranio.IntValue(5), fortranio.Real8Value(0.5)})
fmt.Printf("|%s|\n", records[0])

x, err := fortranio.ParseRealFree("1.5-3")
fmt.Println(x)

_, err = fortranio.ParseRealFree("1.5x")
var fe *fortranio.Error
if errors.As(err, &fe) {
	fmt.Println(fe.Kind, fe.Arg, fe.Position)
}
fmt.Println(errors.Is(err, fortranio.ErrKind(fortranio.BadNumber)))
```

Output:

```text
|  5   0.50|
0.0015
BadNumber text 3
true
```

(The page test runs this program, so the output is true. The program checks each `err`; the lines are left out here.)

## Errors

Each function that can fail returns an `error`. The error is a `*fortranio.Error` with four fields:

- `Kind`: what went wrong. One of `BadNumber`, `Overflow`, `BadLogical`, `BadFormat`, `Limit`, `Mismatch`, `NoData`,
  `Unsupported`, `EndOfInput`, `BadArgument`.
- `Arg`: the name of the argument that was rejected.
- `Position`: the byte position in the input, from 0.
- `Reason`: a short text.

Use `errors.As(err, &fe)` to get the `*Error`. Use `errors.Is(err, fortranio.ErrKind(fortranio.BadNumber))` to test
the kind. Use `errors.Is(err, fortranio.NewError(fortranio.BadNumber, "text", 0, ""))` to test the kind and the
argument name. `KindOf(err)` returns the kind, or 0 when the error is not a `*Error`.

## Functions

Lengths and widths are in characters (columns) unless the text says bytes. Positions in errors are bytes.

### Reading numbers

- `ParseRealFree(text string) (float64, error)`: reads `1.5`, `.5`, `5.`, `1E3`, `1D3`, `1.5Q2`, `1.5+3`, `inf`,
  `nan`. Too large gives infinity. Error: `BadNumber` with the position of the first bad byte.
- `ParseRealFreeF32(text string) (float32, error)`: the same, rounded to `float32`.
- `ReadRealFree(r io.Reader, maxBytes int) (float64, error)`: the same, from a reader. It reads at most `maxBytes`
  bytes; more gives `Limit`.
- `ParseRealField(text string, w, d, scale int, blanks Blanks) (float64, error)`: reads an F, E, D or G field of
  width `w`. With no point, the last `d` digits are the fraction. `scale` is the scale factor; it applies only when
  there is no exponent. `BlankZero` reads blanks as zeros; `BlankNull` ignores them.
- `ParseRealFieldF32(text string, w, d, scale int, blanks Blanks) (float32, error)`: the same, as `float32`.
- `ParseIntField(text string, w int, blanks Blanks) (int64, error)`: reads an I field. Errors: `BadNumber`,
  `Overflow` (above 64 bits).
- `ParseRadixField(text string, w int, radix uint32, blanks Blanks) (uint64, error)`: reads a B, O or Z field.
  `radix` is 2, 8 or 16. Errors: `BadNumber`, `Overflow`.
- `ParseLogicalField(text string, w int) (bool, error)`: reads an L field (`T`, `.true.`, `F`, `.false.`). Error:
  `BadLogical`.

### Writing digits

- `DigitsFixed(x float64, d int) (string, error)`: the absolute value of `x` rounded to `d` decimals, as exact
  decimal text. A tie goes to the even digit. Not a number or infinity gives empty text. A negative `d` gives
  `BadArgument`.
- `DigitsExp(x float64, n int) (string, int, error)`: the `n` significant digits of `x` and the decimal exponent.
  A negative `n` gives `BadArgument`.
- `WriteDigitsFixed(w io.Writer, x float64, d int) error`: the same as `DigitsFixed`, written to `w`.

### Card images

- `ExpandTabs(line string) (string, error)`: replaces each tab by blanks up to the next tab stop (every 8 columns).
- `FixedColumns(line string, widths []int, tabs bool) ([]string, error)`: cuts `line` into fields of the given
  widths. With `tabs` true, tabs are expanded first. A negative width gives `BadArgument`.

### FORMAT

- `ParseFormat(text string) (*Format, error)`: parses a FORMAT such as `(I5,2(F8.3,1X),A)`. Errors: `BadFormat`
  (with position); `Limit` for more than 8 nested groups or a number above 100000. `Format.String()` prints it back.
- `WriteFormatted(f *Format, values []Value) ([]string, error)`: returns the records as text, without line ends.
  Errors: `Mismatch` (a value that does not fit the descriptor), `NoData`, `BadFormat`, `Unsupported`, `Limit`.
- `WriteFormattedTo(w io.Writer, f *Format, values []Value) error`: writes each record and a line feed to `w`.
- `ReadFormatted(f *Format, records []string, kinds []Kind) ([]Value, error)`: reads one value for each kind.
- `ReadFormattedWith(f *Format, records []string, kinds []Kind, opts ReadOptions) ([]Value, error)`: the same;
  `opts.Pad` true pads short records with blanks.
- `ReadFormattedFrom(r io.Reader, f *Format, kinds []Kind) ([]Value, error)`: the same, from a reader.

### List-directed text

- `ReadList(text string, kinds []Kind, out []Value) ([]bool, error)`: reads values separated by blanks, commas or
  slashes into `out` (same length as `kinds`). The result tells which slots were set. A null value leaves its slot.
- `ReadListWith(text string, kinds []Kind, out []Value, opts ListOptions) ([]bool, error)`: the same;
  `opts.DecimalComma` true reads a comma as the decimal mark.
- `ReadListFrom(r io.Reader, kinds []Kind, out []Value, opts ListOptions) ([]bool, error)`: the same, from a reader.
- `WriteList(values []Value, lineLength int) ([]string, error)`: prints values the way gfortran writes them with
  `*`, in lines of at most `lineLength` characters. A negative length gives `BadArgument`.
- `WriteListTo(w io.Writer, values []Value, lineLength int) error`: the same, written to `w`.

### Values and errors

- `IntValue(int64)`, `Int4Value(int32)`, `Real4Value(float32)`, `Real8Value(float64)`, `Complex4Value(re, im float32)`,
  `Complex8Value(re, im float64)`, `LogicalValue(bool)`, `TextValue(string)`: build a `Value`.
- `TextKind(length int) Kind`: the kind of text of a fixed length. The other kinds are the variables `Int8Kind`,
  `Int4Kind`, `Real4Kind`, `Real8Kind`, `Complex4Kind`, `Complex8Kind` and `LogicalKind`.
- `Trim(text string) string`: removes the blanks at the end of `text`.
- `KindOf(err error) ErrorKind`, `NewError(kind, arg, position, reason)`, `ErrKind(kind)`: see Errors.

### Compare of outputs

Compare finds the numbers in each line of two texts and compares them by value, so `0.1000E+01` and `1.00000` agree.
The other text of a line must be equal after blanks are joined. A `Report` holds the counts, the largest differences and
the first 20 differences, each with its place.

- `DefaultOptions() Options`: options for an exact comparison. Set `AbsTol`, `RelTol`, `PrintedDigits` (agree to one
  unit of the last printed place), `NaNEqual`, `ExactBlanks` (do not join blanks), `Rules` and `WorkLimit`.
- `ParseRules(text string) (Rules, error)`: reads rules, one per line: `ignore line <pattern>`,
  `ignore from <pattern> to <pattern>`, `column <n> abs <x> rel <y>`, `after <pattern> abs <x> rel <y>`. `*` in a pattern
  stands for any text. Blank lines and lines that start with `#` are skipped. Errors: `Mismatch` for a bad line,
  `BadNumber` for a bad tolerance; the position is the byte where the line starts.
- `CompareText(a, b string, opts Options) *Report`: compares two texts. It reads `3*1.5`, `***`, `Inf` and `NaN`. Lines
  that only one text has are found by alignment; above `WorkLimit` cells the lines are compared one by one and the
  report has a note. It has no error: any input gives a report.
- `CompareArrays(a, b []float64, shape []int, opts Options) (*Report, error)`: compares two arrays of one shape in
  column-major order. Subscripts start at 1. It counts the difference in units in the last place. Errors: `Mismatch`
  when a length is not the product of the shape, `Limit` when that product overflows, `BadArgument` for a negative extent.
- `CompareArraysF32(a, b []float32, shape []int, opts Options) (*Report, error)`: the same for `float32`, with the units
  in the last place of `float32`.

`Report` has the methods `ToText()`, `ToJSON()`, `DifferenceCount()` and `HasNote()`.

### Unformatted files

A sequential unformatted file has a marker of 4 or 8 bytes, in little or big byte order, before and after each record.

- `NewRecords(data []byte, layout Layout) *Records`: reads the records of a file in memory. `Next()` gives
  `(record, ok, err)`. A record of several subrecords is joined. Errors: `Limit` (a marker is larger than the file),
  `Mismatch` (the markers of a record differ), `EndOfInput` (the file ends inside a record). The error has the byte
  position and the record number.
- `NewRecordWriter(layout Layout) *RecordWriter`: writes records like gfortran. `WriteRecord(data)` splits a long record
  into subrecords (`SetMaxSubrecord(n)` sets the limit); `Bytes()` gives the file.
- `DetectLayout(first []byte, fileLen uint64) Detection`: tests the four layouts on the first bytes of a file of
  `fileLen` bytes. The result is `DetectOne`, `DetectSeveral` (an empty file fits several) or `DetectNoMatch`.
- `ParseLayout(text string) ([]FieldSpec, error)`: reads a record layout such as `i4, 3*r8, a10`. The items are
  `i1 i2 i4 i8`, `r4 r8`, `c4 c8` (complex), `l1 l2 l4 l8` and `a<n>` (text). Errors: `BadFormat` for a bad item,
  `Limit` for a repeat count above 1000000 or more than 4096 items.
- `NewRecordReader(data []byte, endian Endian, record int) *RecordReader`: reads the values of one record. The methods
  are `Int(size)`, `Real(size)`, `Logical(size)`, `Bytes(n)`, `ReadFields(specs, maxValues)` and `Finish()`. Errors:
  `EndOfInput` when the record is short, `BadArgument` for a bad size, `Mismatch` when `Finish` finds bytes left.
- `NewRecordEncoder(endian Endian) *RecordEncoder`: builds a record with `PutInt`, `PutReal`, `PutLogical` and
  `PutText`; `Bytes()` gives it.

### Capture and replay of calls

A case file (`rmcase 1`, little-endian) holds the inputs and outputs of calls of a routine. Replay gives the inputs to a
new routine and compares its outputs with the recorded ones.

- `EncodeHeader() []byte`: the header of a case file.
- `EncodeCall(c *Call) []byte`: one call in the form of the file (without the header).
- `NewCaseReader(src io.Reader) (*CaseReader, error)`: reads the header. `NextCall()` gives the next `*Call`, or `nil`
  at the end. Errors have kind `Mismatch` with the byte position and the reason.
- `Replay(cases *CaseReader, tol Tolerances, port func(*Call) []NamedData) (*ReplayReport, error)`: calls `port` for
  each recorded call; it returns the outputs by argument name. Each `Out` and `InOut` argument is compared with the
  recorded value, with the tolerance of its name. The report names the argument, the call and the subscript of the
  largest difference; `Equal()` and `ToText()` show the result. An error is the error of a bad case file.
- `Reduce(report *ReplayReport, n int) []uint32`: the numbers of the `n` calls with the largest differences, and for each
  numeric input the calls with its smallest and largest value, sorted.
- `Extract(cases *CaseReader, keep []uint32) ([]byte, error)`: a new case file (header included) with the kept calls.

## Not ported

These parts of the Rust library are not in the Go library yet:

- The helpers `DirectFile` (direct-access files) and `FileRecords` (a reader over `io.ReadSeeker`) of the Rust unformatted module.
- Namelist, which is not in the Rust library yet.

## Release notes

- Compare, unformatted files and capture and replay are in the Go library.
- Version 0.1.0: numbers, card images, exact digits, FORMAT read and write, list-directed read and write.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
