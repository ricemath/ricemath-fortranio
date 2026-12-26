// Package fortranio reads and writes the text of Fortran programs. It is a
// pure Go port of the Rust crate, with the standard library only.
//
// Ported modules: errors (the Error type), numbers (free and field reading,
// exact decimal digits) and fixed (card image columns).
//
// Not ported yet, in this order: FORMAT, list-directed, namelist,
// unformatted, compare and replay. A later task finishes them.
package fortranio
