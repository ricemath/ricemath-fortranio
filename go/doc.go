// Package fortranio reads and writes the text of Fortran programs. It is a
// pure Go port of the Rust crate, with the standard library only.
//
// Ported modules: errors (the Error type), value (Value, Kind, Trim), numbers
// (free and field reading, exact decimal digits), fixed (card image columns),
// FORMAT (ParseFormat, WriteFormatted, WriteFormattedTo, ReadFormatted,
// ReadFormattedWith, ReadFormattedFrom) and list-directed (ReadList,
// ReadListWith, ReadListFrom, WriteList, WriteListTo).
//
// Not ported yet, in this order: namelist (not yet in the Rust crate),
// unformatted, compare and replay. A later task finishes them.
package fortranio
