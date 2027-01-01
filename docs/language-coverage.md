# Language coverage

Each language folder of this library offers the functions of the C header. A language that does not have a function yet is in the file tools/language_gaps/LANGUAGE.txt of its language. A function that a language cannot have gets a row in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| fortran | digits_exp | Fortran internal formatted WRITE provides exponent-form digits; the package leaves native numeric formatting to the caller, as described in fortran/README.md. |
| fortran | digits_fixed | Fortran internal formatted WRITE provides fixed-form digits; the package leaves native numeric formatting to the caller, as described in fortran/README.md. |
| fortran | expand_tabs | Fortran character operations can replace tabs before native I/O; the package leaves text preprocessing to the caller, as described in fortran/README.md. |
| fortran | format_free | Fortran runtime manages the lifetime of native FORMAT processing; the package does not expose a C FORMAT handle, as described in fortran/README.md. |
| fortran | format_parse | Fortran READ and WRITE accept a character FORMAT directly; the package uses native FORMAT processing, as described in fortran/README.md. |
| fortran | format_read | Fortran formatted READ provides this operation natively; the package leaves native I/O to the caller, as described in fortran/README.md. |
| fortran | format_write | Fortran formatted WRITE provides this operation natively; the package leaves native I/O to the caller, as described in fortran/README.md. |
| fortran | list_read | Fortran list-directed READ provides this operation natively; the package leaves native I/O to the caller, as described in fortran/README.md. |
| fortran | list_write | Fortran list-directed WRITE provides this operation natively; the package leaves native I/O to the caller, as described in fortran/README.md. |
| fortran | parse_int_field | Fortran internal READ with an I edit descriptor reads integer fields; the package leaves native number reading to the caller, as described in fortran/README.md. |
| fortran | parse_logical_field | Fortran internal READ with an L edit descriptor reads logical fields; the package leaves native number reading to the caller, as described in fortran/README.md. |
| fortran | parse_radix_field | Fortran internal READ with B, O or Z edit descriptors reads radix fields; the package leaves native number reading to the caller, as described in fortran/README.md. |
| fortran | parse_real_field | Fortran internal formatted READ reads real fields; the package leaves native number reading to the caller, as described in fortran/README.md. |
| fortran | parse_real_free | Fortran internal list-directed READ reads real numbers; the package leaves native number reading to the caller, as described in fortran/README.md. |
| fortran | records_free | Fortran CLOSE releases a native unformatted input unit; the package does not expose a C record-reader handle, as described in fortran/README.md. |
| fortran | records_new | Fortran OPEN creates a native sequential unformatted input unit; the package leaves native record I/O to the caller, as described in fortran/README.md. |
| fortran | records_next | Fortran sequential unformatted READ advances to the next record; the package leaves native record I/O to the caller, as described in fortran/README.md. |
| fortran | writer_bytes | Fortran stream unformatted READ can retrieve the bytes of a file written with native unformatted I/O; the package does not expose a C writer buffer, as described in fortran/README.md. |
| fortran | writer_free | Fortran CLOSE releases a native unformatted output unit; the package does not expose a C record-writer handle, as described in fortran/README.md. |
| fortran | writer_new | Fortran OPEN creates a native sequential unformatted output unit; the package leaves native record I/O to the caller, as described in fortran/README.md. |
| fortran | writer_write | Fortran sequential unformatted WRITE writes a native record; the package leaves native record I/O to the caller, as described in fortran/README.md. |
