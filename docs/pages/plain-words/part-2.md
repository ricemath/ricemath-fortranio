# In plain words, part 2

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

<<<<<<< HEAD
### digits_fixed_f32

**In plain words:** Writes a number in fixed form with the digits you ask for, rounding it once as a single precision number. Use it when the saved numbers are single precision.

### digits_fixed_ratio

**In plain words:** Writes a whole number or an exact fraction in fixed form with the digits you ask for, without rounding it to a double first. Use it for integers too large for a double.

### digits_exp_f32

**In plain words:** Gives the digits of a single precision number in exponent form and the power of ten, rounding it once. Use it when the saved numbers are single precision.

### digits_exp_ratio

**In plain words:** Gives the digits of a whole number or an exact fraction in exponent form and the power of ten, without rounding it to a double first. Use it for integers too large for a double.
=======
### get_array

**In plain words:** Gives you a table from named settings, filling unset entries with a value you choose. Use it when an input file supplies only some entries; later assignments replace earlier ones, and the first table direction fills fastest.

### get_array_from

**In plain words:** Gives you a table from named settings with starting labels you choose for each direction. Use it when an old program numbers table entries from a different starting point.

### parse_real_free

**In plain words:** Turns a written Fortran number into a numeric value, ignoring spaces at the ends. Use it to read results whose numbers have no fixed column width.

### parse_real_free_f32

**In plain words:** Gives you a number from Fortran text, rounded directly to lower precision. Use it when reading results into storage that keeps fewer digits per number.

### parse_real_field

**In plain words:** Reads a number from a chosen column width, using your rules for spaces and an unwritten decimal point. Use it for report columns where the layout tells you how to read the digits.

### parse_real_field_f32

**In plain words:** Gives you a lower precision number from a column with chosen rules for spaces and decimal placement. Use it when loading a fixed width report into storage that keeps fewer digits.

### parse_int_field

**In plain words:** Reads a whole number with an optional sign from a chosen column width. Use it for a count in a report where spaces follow a chosen rule.

### parse_radix_field

**In plain words:** Reads a whole number written with binary, octal, or hexadecimal digits, the number styles often used for stored bit patterns. Use it when a program report prints such patterns instead of ordinary decimal counts.

### parse_logical_field

**In plain words:** Gives you a yes or no answer from a text column containing a Fortran true or false entry. Use it to read a saved program setting that acts as a switch.

### digits_fixed

**In plain words:** Gives you rounded decimal text with a chosen number of places after the point and no sign. Use it when building a report column that needs a fixed number of decimal places.

### digits_exp

**In plain words:** Gives you rounded digits without a sign, plus a separate count of decimal places to shift. Use it when building report text for very large or very small numbers.

### bytes

**In plain words:** Gives you the size of a record length marker, or the next chunk of stored data when reading a record. Use these tools when working through the raw contents of a saved binary file.

### position

**In plain words:** Tells you where reading will continue, counted in bytes from the start of the data. Use it to locate the next record in a file or the next item within a record.

### with_max_subrecord

**In plain words:** Sets how large each piece of a split record may be when writing. Use it when a saved binary file needs long records divided into smaller pieces.

### write_record

**In plain words:** Saves data as a record, either adding it with length markers or placing it in a chosen fixed length slot. Use it to build a binary file in the record style that another program expects.

### as_bytes

**In plain words:** Gives you a view of the binary data built so far while keeping the writer available. Use it to inspect a record or file before adding more data.

### into_bytes

**In plain words:** Gives you the finished binary data and ends your use of that writer. Use it when the record or file is ready to pass to another part of your program.

### flush_to

**In plain words:** Sends buffered binary data to a destination and clears the buffer after a successful write. Use it to save accumulated records without keeping them all in memory.

### detect_layout

**In plain words:** Finds possible ways a binary file stores record lengths and orders its bytes. Use it when opening a saved file whose storage layout is unknown.

### record_bytes

**In plain words:** Tells you how many bytes each fixed length record occupies, or whether that length cannot fit. Use it when checking the size of slots in a binary file.

### offset

**In plain words:** Finds where a chosen fixed length record starts, counted in bytes from the file beginning. Use it when you need the location of a particular saved record.

### record

**In plain words:** Gives you a chosen fixed length record from file data already in memory. Use it to inspect a saved entry without stepping through earlier entries.

### record_count

**In plain words:** Counts how many complete fixed length records fit in a file of the given size. Use it to find how many saved entries are available, leaving any incomplete tail out of the count.

### read_from

**In plain words:** Reads a chosen fixed length record directly from a file without loading the rest. Use it to fetch a saved entry from a file too large to keep in memory.

### for_record

**In plain words:** Sets the record number that a reader includes in its error reports. Use it when reading several saved records so a problem can be traced to the right entry.

### remaining

**In plain words:** Counts the bytes still unread in the current data. Use it to check how much of a saved record remains before reading another item.

### seek

**In plain words:** Moves the reader to a chosen byte position within the data. Use it to revisit an earlier part of a saved binary stream or skip ahead to a known location.

### get

**In plain words:** Reads the next stored number using the chosen size and byte order. Use it when a saved binary record contains numbers whose storage form you already know.

### complex

**In plain words:** Reads a stored number with real and imaginary parts, taking the real part first. Use it when a scientific program saves each such result as a pair of numbers.

### logical

**In plain words:** Reads a stored true or false setting using its chosen byte width. Use it when a binary record holds a program switch rather than a quantity.

### text

**In plain words:** Reads a chosen length of stored data as text and reports an error if the bytes cannot form valid text. Use it to recover a label from a binary record.

### finish

**In plain words:** Checks that every byte of the record has been read and reports an error if any remain. Use it after reading a saved entry to catch data your reading instructions left unused.

### read_fields

**In plain words:** Gives you values from a binary record by following a list of field descriptions, up to a limit you choose. Use it when a saved entry mixes numbers, switches, and labels.

### put

**In plain words:** Adds a number to a binary record using the chosen byte order. Use it to build a saved entry one numeric item at a time.

### put_slice

**In plain words:** Adds a list of numbers to a binary record in their existing order. Use it when saving a row of results together rather than adding each number separately.

### put_complex

**In plain words:** Adds a number with real and imaginary parts to a binary record, saving the real part first. Use it to prepare paired results for a scientific program to read.

### put_logical

**In plain words:** Adds a true or false setting to a binary record with a chosen byte width. Use it when saving a switch alongside the other inputs of a program.

### put_text

**In plain words:** Adds text to a binary record at a chosen width, cutting long text or filling short text with spaces. Use it when saving a label into a fixed length slot.

### parse_layout

**In plain words:** Turns written field descriptions into reading instructions for binary records, including repeated fields. Use it to describe the order and sizes of numbers, switches, and text in a saved entry.

### to_value

**In plain words:** Gives you an independent copy of a value, including a copy of any text it holds. Use it when keeping a saved label after the original text is no longer available.

### as_ref

**In plain words:** Gives you a view of a value that shares any text with the original instead of copying it. Use it to pass a saved label to another operation while keeping the original available.
>>>>>>> b6b3e478ea23ed90098861661c51c24e21e27a46
