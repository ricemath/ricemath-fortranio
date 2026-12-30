// Package fortranio reads and writes the text of Fortran programs in Go.
//
// It calculates nothing. It turns Fortran text into values and values into
// Fortran text: free-form and field-width numbers, list-directed records,
// FORMAT records, card images, and the text forms of compare and replay.
// Only the standard library is used.
//
// A short example reads one list-directed record:
//
//	values, err := fortranio.ReadList("1.5 2 .TRUE.")
//
// Each function, with its arguments and an example, is listed in the README:
// https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md
package fortranio
