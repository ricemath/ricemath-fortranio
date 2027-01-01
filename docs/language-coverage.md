# Language coverage

Each language folder of this library offers the functions of the C header. A language that does not have a function yet is in the file tools/language_gaps/LANGUAGE.txt of its language. A function that a language cannot have gets a row in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| excel-xll | records_free | The C call releases an owned reader handle; worksheet cells cannot own that handle or guarantee exactly one release during recalculation. |
| excel-xll | records_new | The C reader copies binary bytes and returns a mutable native handle; worksheet cells have neither a binary byte type nor an owned handle type. |
| excel-xll | records_next | The C call advances a native reader handle into a binary byte buffer; cell recalculation has no ordered cursor lifetime or binary byte result. |
| excel-xll | replay_report | The C call consumes an encoded binary capture stream; worksheet cells supply UTF-16 text rather than arbitrary binary bytes, and the add-in has no binary capture input. |
| excel-xll | writer_bytes | The C call returns arbitrary binary bytes from a native writer handle; the worksheet cell interface returns UTF-16 text, numbers or truth values, with no binary byte type. |
| excel-xll | writer_free | The C call releases an owned writer handle; worksheet cells cannot own that handle or guarantee exactly one release during recalculation. |
| excel-xll | writer_new | The C call returns a mutable native writer handle; worksheet cells have no owned handle type or deterministic lifetime. |
| excel-xll | writer_write | The C call appends binary bytes to a native writer handle; cell recalculation cannot guarantee append order or carry a binary byte buffer. |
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
