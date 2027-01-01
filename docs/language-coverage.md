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
