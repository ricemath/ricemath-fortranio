# Language coverage

Each language folder of this library offers the functions of the C header. A language that does not have a function yet is in the file tools/language_gaps/LANGUAGE.txt of its language. A function that a language cannot have gets a row in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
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
