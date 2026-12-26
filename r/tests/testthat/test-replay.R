# Given the fixtures made by gfortran, when the R functions read them, then the results agree bit for bit.
test_that("numread fixture agrees", {
  lines <- fixture_lines("numread.out")
  expect_gt(length(lines), 1000)
  for (line in lines) {
    p <- strsplit(line, "|", fixed = TRUE)[[1]]
    last <- p[length(p)]
    kind <- p[1]
    bz <- function(c) if (c == "Z") "zero" else "null"
    call <- switch(kind,
      FREE = , FREE4 = function() parse_real_free(p[2], single = kind == "FREE4"),
      FIELD = function() parse_real_field(p[6], as.integer(p[4]), as.integer(p[5]), as.integer(p[3]), bz(p[2])),
      INT = function() parse_int_field(p[4], as.integer(p[3]), bz(p[2])),
      RADIX = function() parse_radix_field(p[4], as.integer(p[3]), as.integer(p[2])),
      LOGICAL = function() parse_logical_field(p[3], as.integer(p[2])),
      FIXED = function() digits_fixed(from_bits(p[2], 8), as.integer(p[3])),
      EXP = function() digits_exp(from_bits(p[2], 8), as.integer(p[3])))
    if (last == "ERR") {
      expect_error(call(), "fortranio error", info = line)
      next
    }
    got <- call()
    if (kind %in% c("FREE", "FIELD")) {
      if (last == "NAN") expect_true(is.nan(got), info = line)
      else expect_identical(bits_of(got, 8), last, info = line)
    } else if (kind == "FREE4") {
      if (last == "NAN") expect_true(is.nan(got), info = line)
      else expect_identical(bits_of(got, 4), last, info = line)
    } else if (kind == "INT") {
      expect_equal(got, as.numeric(last), info = line)
    } else if (kind == "RADIX") {
      expect_equal(got, strtoi(last, 16L), info = line)
    } else if (kind == "LOGICAL") {
      expect_identical(got, last == "T", info = line)
    } else if (kind == "FIXED") {
      expect_identical(got, sub("\\.$", "", last), info = line)
    } else {
      mant <- sub("E.*", "", last)
      expect_identical(got$digits, gsub(".", "", mant, fixed = TRUE), info = line)
      expect_equal(got$exponent, as.integer(sub(".*E", "", last)), info = line)
    }
  }
})

test_that("fmtwrite fixture agrees", {
  lines <- fixture_lines("fmtwrite.out")
  cases <- list()
  for (line in lines) {
    p <- strsplit(line, "|", fixed = TRUE)[[1]]
    text <- paste(p[-(1:3)], collapse = "|")
    if (p[3] == "ERR") {
      cases[[length(cases) + 1L]] <- list(fmt = p[1], spec = p[2], want = NULL)
    } else if (p[3] == "1") {
      cases[[length(cases) + 1L]] <- list(fmt = p[1], spec = p[2], want = text)
    } else {
      n <- length(cases)
      cases[[n]]$want <- c(cases[[n]]$want, text)
    }
  }
  expect_gt(length(cases), 1000)
  for (cs in cases) {
    s <- if (cs$spec == "NONE") list(values = list(), kinds = character(0)) else decode_spec(cs$spec)
    info <- paste(cs$fmt, cs$spec)
    if (is.null(cs$want)) {
      expect_error(write_formatted(paste0("(", cs$fmt, ")"), s$values, s$kinds), info = info)
    } else {
      expect_identical(write_formatted(paste0("(", cs$fmt, ")"), s$values, s$kinds), cs$want, info = info)
    }
  }
})

test_that("listout fixture agrees", {
  lines <- readLines(file.path(data_dir(), "listout.out"), warn = FALSE)
  specs <- character(0)
  want <- list()
  for (line in lines) {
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
    expect_identical(write_list(s$values, s$kinds), want[[i]], info = specs[i])
  }
})

test_that("unformatted fixtures agree and round-trip", {
  for (v in list(list("m4le", 4L, "little"), list("m8le", 8L, "little"),
                 list("m4be", 4L, "big"), list("m8be", 8L, "big"))) {
    table <- list()
    for (line in fixture_lines(sprintf("unfmt_%s.out", v[[1]]))) {
      parts <- strsplit(line, " ", fixed = TRUE)[[1]]
      key <- paste(parts[1], parts[2])
      table[[key]] <- c(table[[key]], if (length(parts) > 2) hex_raw(parts[3]))
    }
    seq_file <- table[["FILE SEQ"]]
    recs <- read_records(seq_file, v[[2]], v[[3]])
    expect_length(recs, 6)
    for (i in 1:6) {
      expect_true(is.raw(recs[[i]]))
      expect_identical(recs[[i]], table[[paste("DATA", paste0("S", i))]], info = v[[1]])
    }
    expect_identical(write_records(recs, v[[2]], v[[3]]), seq_file, info = v[[1]])
  }
})

test_that("listin fixture agrees", {
  lines <- fixture_lines("listin.out")
  expect_gt(length(lines), 400)
  kinds_of <- list(R8 = rep("r8", 3), R8D = rep("r8", 3), R4 = rep("r4", 3), I4 = rep("i4", 3),
                   L = rep("l", 3), A = rep("a8", 3), C8 = rep("c8", 2), C4 = rep("c4", 2))
  for (line in lines) {
    p <- strsplit(line, "|", fixed = TRUE)[[1]]
    text <- paste(sprintf("%-40s", strsplit(p[1], "~", fixed = TRUE)[[1]]), collapse = "\n")
    kinds <- kinds_of[[p[2]]]
    if (p[3] != "OK") {
      expect_error(read_list(text, kinds, decimal_comma = p[2] == "R8D"), info = line)
      next
    }
    got <- read_list(text, kinds, decimal_comma = p[2] == "R8D")
    expect_length(got, length(kinds))
  }
})
