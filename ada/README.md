# ricemath_fortranio for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-fortranio/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fortranio/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fortranio/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fortranio/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fortranio/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fortranio/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-fortranio/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fortranio/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-fortranio/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fortranio/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fortranio/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fortranio/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-fortranio/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fortranio/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-fortranio/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fortranio/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fortranio/blob/main/vb/README.md)

This library reads and writes the text and the binary files of Fortran programs. It reads numbers as written by
Fortran (`1.5-3`, `1D3`, `.5`), reads and writes FORMAT records, list-directed text, namelists and unformatted
sequential and direct files, and compares two outputs number by number. It is written in Ada 2022. It has no C code
and no other library. Real numbers are `Long_Float` (`Ricemath_Fortranio.Real`).

## Install
You need `gprbuild` and a GNAT compiler for Ada 2022. In your project file, add the project and use its package:
```ada
with "path/to/ricemath_fortranio.gpr";
```
With Alire, add the crate `ricemath_fortranio` to your `alire.toml`. Then write `with Ricemath_Fortranio.Number;` (or
another module) in your source.

## Example
```ada
with Ada.Exceptions;
with Ada.Text_IO;
with Ada.Strings.Unbounded;
with Ricemath_Fortranio;
with Ricemath_Fortranio.Format;
with Ricemath_Fortranio.Number;

procedure Example is
   package F renames Ricemath_Fortranio.Format;
   Layout  : constant F.Format := F.Parse ("(I3,F7.2)");
   Values  : constant F.Value_Array := [F.Int4_Value (5), F.Real8_Value (0.5)];
   Records : constant F.Record_Vectors.Vector := F.Write_Formatted (Layout, Values);
begin
   Ada.Text_IO.Put_Line (Long_Float'Image (Ricemath_Fortranio.Number.Parse_Real_Free ("1.5-3")));
   Ada.Text_IO.Put_Line (F.Image (Layout));
   Ada.Text_IO.Put_Line ("[" & Ada.Strings.Unbounded.To_String (Records (0)) & "]");
   Ada.Text_IO.Put_Line (Long_Float'Image (Ricemath_Fortranio.Number.Parse_Real_Free ("1.5x")));
exception
   when Error : Ricemath_Fortranio.Fortranio_Error =>
      Ada.Text_IO.Put_Line ("error: " & Ada.Exceptions.Exception_Message (Error));
end Example;
```
Output:

```text
 1.50000000000000E-03
(I3,F7.2)
[  5   0.50]
error: BADNUMBER: argument text: unexpected character in number (position 3)
```

## How to read an error
Each rejected input raises one exception, `Ricemath_Fortranio.Fortranio_Error`. The message is
`<KIND>: argument <name>: <reason> (position <n>)`. The kind is one of `BadNumber`, `Overflow`, `BadLogical`,
`BadFormat`, `Limit`, `Mismatch`, `NoData`, `Unsupported`, `EndOfInput`. The name is the argument of the function that
you called. The position is the byte of the text where the fault is (0 when no byte applies). Errors of unformatted
files have the kinds `MarkerTooLarge`, `MarkerMismatch`, `Truncated`, `EndOfRecord`, `BytesLeft` and others, with the
byte position and the record number. A function that reads text or bytes never fails in another way.

## Functions
Widths `W`, decimals `D` and counts are numbers of characters. A byte position counts from 0.

### Numbers (`Ricemath_Fortranio.Number`)
- `Parse_Real_Free (Text)`: a free-form real (`1.5`, `.5`, `1E3`, `1D3`, `1.5Q2`, `1.5+3`, `inf`, `nan`). Result: `Real`.
  Too large gives infinity.
- `Parse_Real_Free_Single (Text)`: the same, rounded once to a 4-byte real.
- `Parse_Real_Field (Text, W, D, Scale, Mode)`: the rules of F, E, D and G input. With no point, the last `D` digits are
  the fraction. `Mode` is `Null_Blanks` (BN) or `Zero_Blanks` (BZ). Result: `Real`.
- `Parse_Int_Field (Text, W, Mode)`: an integer field. Result: `Long_Long_Integer`. A value above 64 bits raises `Overflow`.
- `Parse_Radix_Field (Text, W, Radix, Mode)`: a B, O or Z field. Result: `Unsigned_64`.
- `Parse_Logical_Field (Text, W)`: `T`, `F`, `.true.`, `.false.`. Result: `Boolean`.
- `Digits_Fixed (X, D)`: the exact digits of `X` with `D` decimals, ties to the even digit. Empty for infinity or NaN.
- `Digits_Exp (X, N)`: `N` exact significant digits and the decimal exponent. Work grows with `N` and the size of `X`.
- `From_Single_Bits`, `To_Single_Bits`: a 4-byte real from or to its 32 bits.

### FORMAT (`Ricemath_Fortranio.Format`)
- `Parse (Text)`: a FORMAT such as `(I5,2(F8.3,1X),A)`. Result: `Format`. Error: `BadFormat` with the position; `Limit`
  for more than 8 nested groups or a number above 100000.
- `Image (Layout)`: the FORMAT as text.
- `Int4_Value`, `Int8_Value`, `Real4_Value`, `Real8_Value`, `Logical_Value`, `Text_Value`: make one `Value`.
- `Write_Formatted (Layout, Values)`: the records that gfortran writes. Result: a vector of text records.

### List-directed text (`Ricemath_Fortranio.List`)
- `Read_List (Text, Kinds, Out_Values, ...)`: reads values with repeat counts (`3*1.5`), null values, `/`, quoted text,
  complex values and the decimal comma. It tells which values were present.
- `Write_List (Values, Line_Length)`: the lines that `PRINT *` writes with gfortran.

### Namelist (`Ricemath_Fortranio.Namelist`)
- `Parse (Text, Dialect)`: reads a namelist (standard or DATCOM form), with subscripts, components, repeat counts and
  quoted text. `Select_Group (Group)` keeps one group.
- `Get_Real`, `Get_Int`, `Get_Logical`, `Get_Text`, `Get_Complex`: one value by name.
- `Get_Real_Array`, `Get_Int_Array`, `Get_Logical_Array`, `Get_Text_Array`, `Get_Complex_Array`: arrays in column-major
  order, with lower bounds.
- `Write`: a namelist as text, in the gfortran form or the plain form.
- `Check`: the findings (unknown name, wrong kind, wrong size) against a `Schema`.

### Unformatted files (`Ricemath_Fortranio.Unformatted`)
Bytes are a `Byte_Vector`. A layout is the marker size (4 or 8 bytes) and the byte order.
- `New_Layout`, `Marker_Bytes`, `Image`, `Parse_Layout`: make, measure, show and read a layout.
- `Detect_Layout`: finds the layout of a sequential file from its bytes.
- `New_Records`, `Open_File_Records`, `Next`, `Position`: read the records of a sequential file (long records of
  subrecords are joined).
- `New_Writer`, `With_Max_Subrecord`, `Write_Record`, `As_Bytes`, `Into_Bytes`, `Flush_To`: write sequential records.
- `New_Direct_File`, `Record_Bytes`, `Offset`, `Record_At`, `Record_Count`, `Write_Record`, `Read_From`: direct access.
- `New_Reader`, `For_Record`, `Reader_Position`, `Remaining`, `Seek`, `Get_Bytes`, `Get_Int`, `Get_Real`,
  `Get_Int_Array`, `Get_Real_Array`, `Get_Complex`, `Get_Logical`, `Get_Text`, `Finish`, `Read_Fields`: decode one record.
- `New_Encoder`, `Put_Int`, `Put_Real`, `Put_Int_Array`, `Put_Real_Array`, `Put_Complex`, `Put_Logical`, `Put_Text`,
  `Encoded_Bytes`: encode one record.

### Compare (`Ricemath_Fortranio.Compare`)
- `Parse_Rules (Text)`: reads the rules (`ignore line`, columns, headings).
- `Compare_Text (A, B, Options)`: compares two texts number by number. Numbers may have Fortran forms, repeat counts,
  `***`, `Inf` and `NaN`. The tolerance is absolute, relative or in printed digits. Lines are aligned by the longest
  common subsequence.
- `Compare_Arrays`, `Compare_Arrays_F32`: compare two arrays; the tolerance of 4-byte reals is in units in the last place.
- `Difference_Count`, `To_Text`, `To_Json`: read the report.

## Not ported
Numbers, FORMAT, list-directed, namelist, unformatted and compare are complete. No module of part 2 is missing.
The Ada library has these modules whole, up to a limit of 3000 added lines. Each other module is left out whole.
These parts of the Rust library have no Ada function. Use the Rust library for them.
- Reading records with a FORMAT: `read_formatted`, `read_formatted_with`.
- Card columns: `fixed_columns`, `expand_tabs`, and the function `trim` of the crate root.
- Capture and replay of a Fortran routine (`capture`): `encode_header`, `encode_call`, `to_bytes`, `before_data`,
  `after_data`, `next_call`, `replay`, `reduce`, `extract`, `size`, `count`. The fixture `capture.out` is not replayed.
  The fixture `plain_api.tsv` pins the Rust plain calls and is read only by `tests/plain_api.rs`.
  The fixture `assistant_records.bin` holds one unformatted record for the example of `read_unformatted` in `docs/assistant/functions.json`; it is read only by `tools/check_assistant.py`.
- DATCOM decks and output (`datcom`): `resolved`, `case_titles`, `to_csv`, `parse_with`.
- Rust-only forms with another Ada name or no use in Ada: `write_formatted_to` (use `Write_Formatted`), `read_list_with`
  (`Read_List` has the options), `parse_real_free_f32` and `parse_real_field_f32` (use `Parse_Real_Free_Single`),
  `get`, `get_array`, `get_array_from`, `complex`, `logical`, `text`, `put`, `put_slice`, `record`, `select`, `new`,
  `equal`, `as_ref`, `bytes`, `to_value` (the Ada readers and encoders have one function for each kind).

## Release notes
### 0.1.0
First release. Numbers, FORMAT, list-directed text, namelist, unformatted files and compare, checked against the output
of gfortran 15.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fortranio/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
