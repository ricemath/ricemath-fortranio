# Language coverage

Each language folder of this library offers the functions of the C header. A language that does not have a function yet is in the file tools/language_gaps/LANGUAGE.txt of its language. A function that a language cannot have gets a row in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| ada | expand_tabs | Card-column processing is excluded as a whole from the native Ada port; there is no fixed-column module. Use the Rust `fixed::expand_tabs` function, as described in ada/README.md. |
| ada | format_free | Ada `Format` owns its container components, which finalize automatically when the object leaves scope; there is no C handle to free. |
| ada | format_parse | the name is Ricemath_Fortranio.Format.Parse |
| ada | format_read | FORMAT input is excluded from the native Ada port; its FORMAT package parses layouts and writes records, but has no input descriptor interpreter. Use Rust `read_formatted` or `read_formatted_with`, as described in ada/README.md. |
| ada | format_write | the name is Ricemath_Fortranio.Format.Write_Formatted |
| ada | list_read | the name is Ricemath_Fortranio.List.Read_List |
| ada | list_write | the name is Ricemath_Fortranio.List.Write_List |
| ada | records_free | Ada `Records` owns its byte vector, which finalizes automatically when the object leaves scope; there is no C handle to free. |
| ada | records_new | the name is Ricemath_Fortranio.Unformatted.New_Records |
| ada | records_next | the name is Ricemath_Fortranio.Unformatted.Next |
| ada | replay_report | The native Ada port excludes the capture module as a whole and has no decoder for the binary `rmcase 1` call format required by this export. Use Rust capture replay; ada/README.md documents this module boundary and the excluded `capture.out` fixture. |
| ada | writer_bytes | the name is Ricemath_Fortranio.Unformatted.As_Bytes |
| ada | writer_free | Ada `Record_Writer` owns its output vector, which finalizes automatically when the object leaves scope; there is no C handle to free. |
| ada | writer_new | the name is Ricemath_Fortranio.Unformatted.New_Writer |
| ada | writer_write | the name is Ricemath_Fortranio.Unformatted.Write_Record |
| excel-xll | records_free | The C call releases an owned reader handle; worksheet cells cannot own that handle or guarantee exactly one release during recalculation. |
| excel-xll | records_new | The C reader copies binary bytes and returns a mutable native handle; worksheet cells have neither a binary byte type nor an owned handle type. |
| excel-xll | records_next | The C call advances a native reader handle into a binary byte buffer; cell recalculation has no ordered cursor lifetime or binary byte result. |
| excel-xll | replay_report | The C call consumes an encoded binary capture stream; worksheet cells supply UTF-16 text rather than arbitrary binary bytes, and the add-in has no binary capture input. |
| excel-xll | writer_bytes | The C call returns arbitrary binary bytes from a native writer handle; the worksheet cell interface returns UTF-16 text, numbers or truth values, with no binary byte type. |
| excel-xll | writer_free | The C call releases an owned writer handle; worksheet cells cannot own that handle or guarantee exactly one release during recalculation. |
| excel-xll | writer_new | The C call returns a mutable native writer handle; worksheet cells have no owned handle type or deterministic lifetime. |
| excel-xll | writer_write | The C call appends binary bytes to a native writer handle; cell recalculation cannot guarantee append order or carry a binary byte buffer. |
| excel | compare_arrays | The Excel add-in calls only the WebAssembly package, and that package has no compare function; the result is a record of counts and worst positions, which one cell cannot hold. |
| excel | compare_text | The Excel add-in calls only the WebAssembly package, and that package has no text compare function; the result is a report record that one cell cannot hold. |
| excel | format_free | A parsed FORMAT is a handle to memory of the library; an Excel cell holds only a number, a text or an error, and a custom function has no owner that frees the handle. FORMATREAD and FORMATWRITE parse the FORMAT on each call. |
| excel | format_parse | A parsed FORMAT is a handle to memory of the library; an Excel cell cannot hold a handle, so FORMATREAD and FORMATWRITE take the FORMAT as text on each call. |
| excel | list_read | The function reads list-directed input into a record of typed values; the WebAssembly package has no such function, and a record of mixed types is not a cell value. |
| excel | list_write | The function writes list-directed output from a record of typed values; the WebAssembly package has no such function, and a record of mixed types is not a cell value. |
| excel | records_free | A record reader is a handle to memory of the library over a file; an Excel custom function runs in a sandbox with no file access and cannot hold or free a handle. |
| excel | records_new | A record reader is a handle to memory of the library over a file; an Excel custom function runs in a sandbox with no file access and cannot hold a handle between calls. |
| excel | records_next | A record reader keeps its position between calls over a file; an Excel custom function has no file access and no state that the calculation order keeps. |
| excel | replay_report | The function replays a file of recorded cases and gives a report record; an Excel custom function has no file access, and the report is not a cell value. |
| excel | writer_bytes | A writer is a handle with a buffer of bytes; an Excel cell cannot hold a handle or a byte buffer, and a custom function has no state that the calculation order keeps. |
| excel | writer_free | A writer is a handle to memory of the library; an Excel cell cannot hold a handle, and a custom function has no owner that frees it. |
| excel | writer_new | A writer is a handle to memory of the library; an Excel cell cannot hold a handle between calls. |
| excel | writer_write | A writer is a handle with state between calls; Excel may calculate cells in any order and more than once, so the order of the writes is not defined. |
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
| go | format_free | Go frees a Format with its garbage collector; a Format has no release call |
| go | list_read | the name is ReadList |
| go | list_write | the name is WriteList |
| go | records_free | Go frees a Records value with its garbage collector; it has no release call |
| go | records_new | the name is NewRecords |
| go | records_next | the name is Records.Next |
| go | writer_bytes | the name is RecordWriter.Bytes |
| go | writer_free | Go frees a RecordWriter with its garbage collector; it has no release call |
| go | writer_new | the name is NewRecordWriter |
| go | writer_write | the name is RecordWriter.WriteRecord |
| perl | format_free | the name is Format->DESTROY |
| perl | records_free | the name is Records->DESTROY |
| perl | writer_free | the name is Writer->DESTROY |
