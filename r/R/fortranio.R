# R interface to the C library of ricemath-fortranio. Each function moves data to a .Call wrapper.

.blanks <- function(blanks) {
  blanks <- match.arg(blanks, c("null", "zero"))
  as.integer(blanks == "zero")
}

#' Read a real number in list-directed form
#' @param text one string, for example "1.5D3"
#' @param single read as a single-precision real
#' @return a number; a bad text is an error
#' @export
parse_real_free <- function(text, single = FALSE) .Call(C_parse_real_free, text, single)

#' Read an Fw.d field
#' @param text the field text
#' @param w field width in characters
#' @param d digits after the point
#' @param scale the P scale factor
#' @param blanks "null" or "zero": how blanks are read
#' @param single read as a single-precision real
#' @return a number
#' @export
parse_real_field <- function(text, w, d, scale = 0L, blanks = "null", single = FALSE) {
  .Call(C_parse_real_field, text, w, d, as.integer(scale), .blanks(blanks), single)
}

#' Read an Iw field
#' @param text the field text
#' @param w field width in characters
#' @param blanks "null" or "zero"
#' @return a number
#' @export
parse_int_field <- function(text, w, blanks = "null") .Call(C_parse_int_field, text, w, .blanks(blanks))

#' Read a Bw, Ow or Zw field
#' @param text the field text
#' @param w field width in characters
#' @param radix 2, 8 or 16
#' @param blanks "null" or "zero"
#' @return a number
#' @export
parse_radix_field <- function(text, w, radix, blanks = "null") {
  .Call(C_parse_radix_field, text, w, as.integer(radix), .blanks(blanks))
}

#' Read an Lw field
#' @param text the field text
#' @param w field width in characters
#' @return TRUE or FALSE
#' @export
parse_logical_field <- function(text, w) .Call(C_parse_logical_field, text, w)

#' Exact digits of a number with d places after the point
#' @param x a number
#' @param d places after the point
#' @return a string
#' @export
digits_fixed <- function(x, d) .Call(C_digits_fixed, x, d)

#' n significant digits of a number and its decimal exponent
#' @param x a number
#' @param n number of digits
#' @return a list with `digits` and `exponent`
#' @export
digits_exp <- function(x, n) .Call(C_digits_exp, x, n)

#' Replace tabs by blanks (columns of 8)
#' @param text a string
#' @return a string
#' @export
expand_tabs <- function(text) .Call(C_expand_tabs, text)

#' Remove the blanks at the end of a string, as Fortran TRIM does
#' @param text a string
#' @return a string
#' @export
trim <- function(text) .Call(C_trim, text)

#' Write values with a FORMAT
#' @param format a FORMAT text such as "(I5,F8.3)"
#' @param values a list of values
#' @param kinds one kind per value: "i4", "i8", "r4", "r8", "c4", "c8", "l", "a"
#' @return a character vector, one string per record
#' @export
write_formatted <- function(format, values, kinds) {
  .records(.Call(C_write_formatted, format, as.list(values), kinds))
}

#' Read values with a FORMAT
#' @param format a FORMAT text
#' @param text the input records, joined by newlines
#' @param kinds one kind per value; a text kind has its width, such as "a8"
#' @return a list of values
#' @export
read_formatted <- function(format, text, kinds) .Call(C_read_formatted, format, text, kinds)

#' Write values in list-directed form
#' @param values a list of values
#' @param kinds one kind per value
#' @param line_length the line length in characters, 0 for the default
#' @return a character vector, one string per record
#' @export
write_list <- function(values, kinds, line_length = 0L) {
  .records(.Call(C_write_list, as.list(values), kinds, line_length))
}

#' Read values from list-directed text
#' @param text the input text
#' @param kinds one kind per value
#' @param decimal_comma TRUE when the decimal mark is a comma
#' @return a list of values; the attribute `defaulted` marks the values left unset
#' @export
read_list <- function(text, kinds, decimal_comma = FALSE) .Call(C_read_list, text, kinds, decimal_comma)

.records <- function(text) {
  if (!nzchar(text)) return(character(0))
  # A sentinel keeps empty records at the end from being dropped by strsplit.
  pieces <- strsplit(paste0(sub("\n$", "", text), "\n."), "\n", fixed = TRUE)[[1]]
  pieces[-length(pieces)]
}

.endian <- function(endian) c(little = 0L, big = 1L)[[match.arg(endian, c("little", "big"))]]

#' Read the records of an unformatted sequential file
#' @param data a raw vector
#' @param marker 4 or 8, the size of the record marker in bytes
#' @param endian "little" or "big"
#' @return a list of raw vectors, one per record
#' @export
read_records <- function(data, marker = 4L, endian = "little") {
  .Call(C_read_records, data, as.integer(marker), .endian(endian))
}

#' Write records as an unformatted sequential file
#' @param records a list of raw vectors
#' @param marker 4 or 8
#' @param endian "little" or "big"
#' @return a raw vector
#' @export
write_records <- function(records, marker = 4L, endian = "little") {
  .Call(C_write_records, records, as.integer(marker), .endian(endian))
}

.options <- function(options) {
  if (is.null(options)) return(NULL)
  o <- utils::modifyList(list(abs_tol = 0, rel_tol = 0, printed_digits = 0L, nan_equal = FALSE,
                              exact_blanks = FALSE), options)
  as.numeric(c(o$abs_tol, o$rel_tol, o$printed_digits, o$nan_equal, o$exact_blanks))
}

.compare <- function(x) structure(x, class = "fortranio_compare")

#' Compare two texts by their numbers
#' @param a,b strings
#' @param options NULL for exact numbers, or a list with abs_tol, rel_tol, printed_digits,
#'   nan_equal, exact_blanks
#' @return a list of class `fortranio_compare` with `equal` and `report`
#' @export
compare_text <- function(a, b, options = NULL) .compare(.Call(C_compare_text, a, b, .options(options)))

#' Compare two numeric arrays
#' @param a,b numeric vectors of the same length (column-major)
#' @param shape the sizes of the array
#' @param options see compare_text
#' @param single compare as single-precision reals
#' @return a list of class `fortranio_compare`
#' @export
compare_arrays <- function(a, b, shape = length(a), options = NULL, single = FALSE) {
  .compare(.Call(C_compare_arrays, as.double(a), as.double(b), as.numeric(shape), .options(options), single))
}

#' Print a comparison
#' @param x a comparison
#' @param ... not used
#' @return x, invisibly
#' @export
print.fortranio_compare <- function(x, ...) {
  cat(if (x$equal) "equal\n" else "different\n")
  if (nzchar(x$report)) cat(x$report, if (!grepl("\n$", x$report)) "\n", sep = "")
  invisible(x)
}

#' Replay recorded calls against their recorded results
#' @param cases a raw vector in the recorded-call format
#' @param abs_tol,rel_tol the largest allowed differences
#' @return a list of class `fortranio_compare`
#' @export
replay_report <- function(cases, abs_tol = 0, rel_tol = 0) {
  .compare(.Call(C_replay_report, cases, abs_tol, rel_tol))
}
