\name{fortranio}
\alias{fortranio}
\alias{parse_real_free}
\alias{parse_real_field}
\alias{parse_int_field}
\alias{parse_radix_field}
\alias{parse_logical_field}
\alias{digits_fixed}
\alias{digits_exp}
\alias{expand_tabs}
\alias{trim}
\alias{write_formatted}
\alias{read_formatted}
\alias{write_list}
\alias{read_list}
\alias{read_records}
\alias{write_records}
\alias{compare_text}
\alias{compare_arrays}
\alias{replay_report}
\alias{print.fortranio_compare}
\title{Read and write numbers and records as a Fortran program does}
\description{
Each function calls the C library of ricemath-fortranio. A bad input gives an R error.
A comparison is a list with a print method. An unformatted record is a raw vector.
}
\usage{
parse_real_free(text, single = FALSE)
parse_real_field(text, w, d, scale = 0L, blanks = "null", single = FALSE)
parse_int_field(text, w, blanks = "null")
parse_radix_field(text, w, radix, blanks = "null")
parse_logical_field(text, w)
digits_fixed(x, d)
digits_exp(x, n)
expand_tabs(text)
trim(text)
write_formatted(format, values, kinds)
read_formatted(format, text, kinds)
write_list(values, kinds, line_length = 0L)
read_list(text, kinds, decimal_comma = FALSE)
read_records(data, marker = 4L, endian = "little")
write_records(records, marker = 4L, endian = "little")
compare_text(a, b, options = NULL)
compare_arrays(a, b, shape = length(a), options = NULL, single = FALSE)
replay_report(cases, abs_tol = 0, rel_tol = 0)
\method{print}{fortranio_compare}(x, ...)
}
\arguments{
\item{text,a,b}{a string.}
\item{w,d,n}{widths and counts, in characters or digits.}
\item{scale,radix,blanks,single}{read options.}
\item{x}{a number, or a comparison for print.}
\item{format,values,kinds,line_length,decimal_comma}{FORMAT text, values and their kinds.}
\item{data,records,marker,endian}{raw bytes and the layout of the record markers.}
\item{options,shape,cases,abs_tol,rel_tol}{comparison settings.}
\item{...}{not used.}
}
\value{A number, a string, a list or a raw vector, as named in the README.}
\examples{
\dontrun{
parse_real_free("1.5D3")
}
}
