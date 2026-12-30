// Package fortranio reads and writes the text of Fortran programs in Go.
//
// It calculates no numbers. It turns Fortran text into Go values and Go values
// into Fortran text: free-form and field-width numbers, list-directed records,
// FORMAT records, card images, and the text forms of compare and replay.
// Only the standard library is used.
//
// A short example reads one free-form real number:
//
//	x, err := fortranio.ParseRealFree("1.5E3") // x is 1500
//
// Each function, with its arguments and an example, is listed in the README:
// https://github.com/ricemath/ricemath-fortranio/blob/main/go/README.md
package fortranio
