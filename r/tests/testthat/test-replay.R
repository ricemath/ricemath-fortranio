# Given the fixtures made by gfortran, when the R functions read them, then the results agree bit for bit.
# Each test collects the lines that fail and checks the list once, so a run stays short.
collector <- function() {
  bad <- character(0)
  list(ok = function(cond, info) if (!isTRUE(cond)) bad <<- c(bad, info), bad = function() bad)
}
fails <- function(expr) inherits(try(expr, silent = TRUE), "try-error")

test_that("numread fixture agrees", {
  col <- collector()
  lines <- fixture_lines("numread.out")
  expect_gt(length(lines), 1000)
  bz <- function(c) if (c == "Z") "zero" else "null"
  for (line in lines) {
    p <- strsplit(line, "|", fixed = TRUE)[[1]]
    last <- p[length(p)]
    kind <- p[1]
    call <- switch(kind,
      FREE = , FREE4 = function() parse_real_free(p[2], single = kind == "FREE4"),
      FIELD = function() parse_real_field(p[6], as.integer(p[4]), as.integer(p[5]), as.integer(p[3]), bz(p[2])),
      INT = function() parse_int_field(p[4], as.integer(p[3]), bz(p[2])),
      RADIX = function() parse_radix_field(p[4], as.integer(p[3]), as.integer(p[2])),
      LOGICAL = function() parse_logical_field(p[3], as.integer(p[2])),
      FIXED = function() digits_fixed(from_bits(p[2], 8), as.integer(p[3])),
      EXP = function() digits_exp(from_bits(p[2], 8), as.integer(p[3])))
    if (last == "ERR") {
      col$ok(fails(call()), line)
      next
    }
    got <- call()
    if (kind %in% c("FREE", "FIELD", "FREE4")) {
      size <- if (kind == "FREE4") 4 else 8
      col$ok(if (last == "NAN") is.nan(got) else identical(bits_of(got, size), last), line)
    } else if (kind == "INT") {
      col$ok(got == as.numeric(last), line)
    } else if (kind == "RADIX") {
      col$ok(got == as.numeric(paste0("0x", last)), line)
    } else if (kind == "LOGICAL") {
      col$ok(identical(got, last == "T"), line)
    } else if (kind == "FIXED") {
      col$ok(identical(got, sub("\\.$", "", last)), line)
    } else {
      mant <- sub("E.*", "", last)
      col$ok(identical(got$digits, gsub(".", "", mant, fixed = TRUE)) &&
               got$exponent == as.integer(sub(".*E", "", last)), line)
    }
  }
  expect_identical(col$bad(), character(0))
})

test_that("fmtwrite fixture agrees", {
  col <- collector()
  cases <- list()
  for (line in fixture_lines("fmtwrite.out")) {
    p <- strsplit(line, "|", fixed = TRUE)[[1]]
    text <- paste(p[-(1:3)], collapse = "|")
    if (p[3] == "ERR") {
      cases[[length(cases) + 1L]] <- list(fmt = p[1], spec = p[2], err = TRUE, want = character(0))
    } else if (p[3] == "1") {
      cases[[length(cases) + 1L]] <- list(fmt = p[1], spec = p[2], err = FALSE, want = text)
    } else {
      n <- length(cases)
      cases[[n]]$want <- c(cases[[n]]$want, text)
    }
  }
  expect_gt(length(cases), 1000)
  for (cs in cases) {
    s <- if (cs$spec == "NONE") list(values = list(), kinds = character(0)) else decode_spec(cs$spec)
    f <- paste0("(", cs$fmt, ")")
    info <- paste(cs$fmt, cs$spec)
    if (cs$err) col$ok(fails(write_formatted(f, s$values, s$kinds)), info)
    else col$ok(identical(write_formatted(f, s$values, s$kinds), cs$want), info)
  }
  expect_identical(col$bad(), character(0))
})

test_that("listout fixture agrees", {
  col <- collector()
  specs <- character(0)
  want <- list()
  for (line in readLines(file.path(data_dir(), "listout.out"), warn = FALSE)) {
    if (startsWith(line, "#")) {
      specs <- c(specs, substring(line, 2))
      want[[length(want) + 1L]] <- character(0)
    } else {
      want[[length(want)]] <- c(want[[length(want)]], line)
    }
  }
  expect_gt(length(specs), 100)
  for (i in seq_along(specs)) {
    s <- decode_spec(specs[i])
    col$ok(identical(write_list(s$values, s$kinds), want[[i]]), specs[i])
  }
  expect_identical(col$bad(), character(0))
})

test_that("unformatted fixtures agree and round-trip", {
  for (v in list(list("m4le", 4L, "little"), list("m8le", 8L, "little"),
                 list("m4be", 4L, "big"), list("m8be", 8L, "big"))) {
    table <- list()
    for (line in fixture_lines(sprintf("unfmt_%s.out", v[[1]]))) {
      parts <- strsplit(line, " ", fixed = TRUE)[[1]]
      key <- paste(parts[1], parts[2])
      table[[key]] <- c(table[[key]], if (length(parts) > 2) hex_raw(parts[3]) else raw(0))
    }
    seq_file <- table[["FILE SEQ"]]
    recs <- read_records(seq_file, v[[2]], v[[3]])
    expect_length(recs, 6)
    for (i in 1:6) {
      expect_true(is.raw(recs[[i]]))
      expect_identical(recs[[i]], table[[paste("DATA", paste0("S", i))]], info = v[[1]])
    }
    expect_identical(read_records(write_records(recs, v[[2]], v[[3]]), v[[2]], v[[3]]), recs, info = v[[1]])
  }
})

test_that("listin fixture agrees on status", {
  col <- collector()
  lines <- fixture_lines("listin.out")
  expect_gt(length(lines), 400)
  kinds_of <- list(R8 = rep("r8", 3), R8D = rep("r8", 3), R4 = rep("r4", 3), I4 = rep("i4", 3),
                   L = rep("l", 3), A = rep("a8", 3), C8 = rep("c8", 2), C4 = rep("c4", 2))
  for (line in lines) {
    p <- strsplit(line, "|", fixed = TRUE)[[1]]
    text <- paste(sprintf("%-40s", strsplit(p[1], "~", fixed = TRUE)[[1]]), collapse = "\n")
    comma <- p[2] == "R8D"
    got <- try(read_list(text, kinds_of[[p[2]]], decimal_comma = comma), silent = TRUE)
    col$ok(inherits(got, "try-error") == (p[3] != "OK"), line)
  }
  expect_identical(col$bad(), character(0))
})
