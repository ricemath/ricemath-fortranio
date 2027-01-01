# Language coverage

Each language folder of this library offers the functions of the C header. A language that does not have a function yet is in the file tools/language_gaps/LANGUAGE.txt of its language. A function that a language cannot have gets a row in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| perl | format_free | the name is Format->DESTROY |
| perl | records_free | the name is Records->DESTROY |
| perl | writer_free | the name is Writer->DESTROY |
