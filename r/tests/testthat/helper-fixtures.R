data_dir <- function() Sys.getenv("RICEMATH_FORTRANIO_DATA", unset = "../../../tests/data")
fixture_lines <- function(name) {
  x <- readLines(file.path(data_dir(), name), warn = FALSE)
  x[nzchar(x)]
}
hex_raw <- function(h) as.raw(strtoi(substring(h, seq(1, nchar(h), 2), seq(2, nchar(h), 2)), 16L))
from_bits <- function(h, size) readBin(hex_raw(h), "double", size = size, endian = "big")
bits_of <- function(x, size) {
  paste(toupper(as.character(writeBin(x, raw(), size = size, endian = "big"))), collapse = "")
}
same_real <- function(a, b) (is.nan(a) && is.nan(b)) || identical(bits_of(a, 8), bits_of(b, 8))
decode_spec <- function(spec) {
  items <- strsplit(spec, ";", fixed = TRUE)[[1]]
  kinds <- character(0)
  vals <- list()
  for (it in items) {
    k <- sub(":.*", "", it)
    x <- sub("^[^:]*:", "", it)
    kinds <- c(kinds, tolower(k))
    vals[[length(vals) + 1L]] <- switch(k,
      I4 = as.numeric(x), I8 = x, R4 = from_bits(x, 4), R8 = from_bits(x, 8), L = (x == "T"), A = x,
      C4 = complex(real = from_bits(strsplit(x, ":")[[1]][1], 4), imaginary = from_bits(strsplit(x, ":")[[1]][2], 4)),
      C8 = complex(real = from_bits(strsplit(x, ":")[[1]][1], 8), imaginary = from_bits(strsplit(x, ":")[[1]][2], 8)))
  }
  list(values = vals, kinds = kinds)
}
