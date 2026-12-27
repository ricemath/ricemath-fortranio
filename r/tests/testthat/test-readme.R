test_that("the examples of the page run in order in one environment", {
  page <- Sys.getenv("RICEMATH_FORTRANIO_README", unset = "../../README.md")
  expect_true(file.exists(page), info = paste("page not found:", page))
  skip_if_not(file.exists(page))
  lines <- readLines(page, warn = FALSE)
  starts <- which(lines == "```r")
  ends <- vapply(starts, function(s) {
    e <- which(lines[seq.int(s + 1L, length(lines))] == "```")
    s + e[1L]
  }, integer(1))
  blocks <- lapply(seq_along(starts), function(i) lines[seq.int(starts[i] + 1L, ends[i] - 1L)])
  # Leave out the blocks that show a printed error (lines with `#>`): they stop by design.
  examples <- Filter(function(b) !any(startsWith(b, "#>")), blocks)
  expect_gt(length(examples), 0L)
  env <- new.env(parent = globalenv())
  for (code in examples) {
    expect_no_error(eval(parse(text = code), envir = env))
  }
})
