# Language coverage

Each language folder of this library offers the functions of the C header. A language that does not have a function yet is in the file tools/language_gaps/LANGUAGE.txt of its language. A function that a language cannot have gets a row in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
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
