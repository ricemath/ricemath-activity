# Electrolyte functions against the C results table, errors and callbacks.

test_that("the electrolyte functions agree with the table of the Rust test", {
  path <- file.path(Sys.getenv("RICEMATH_ACTIVITY_DATA"), "electrolyte.tsv")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")]
  rows <- strsplit(lines[-1], "\t")
  seen <- character()
  for (row in rows) {
    fn <- getExportedValue("ricemathactivity", row[1])
    args <- as.list(as.double(strsplit(row[2], "[ ,]+")[[1]]))
    want <- as.double(row[3])
    # A Pitzer row of the table also lists b, which the C functions fix.
    if (length(args) == 11) args <- args[-6]
    got <- do.call(fn, args)
    expect_lte(abs(got - want), 1e-12 * max(abs(want), 1))
    narrow <- getExportedValue("ricemathactivity", paste0(row[1], "_f32"))
    expect_lte(abs(do.call(narrow, args) - want), 1e-3 * max(abs(want), 1))
    seen <- union(seen, row[1])
  }
  expect_length(seen, 5)
})

test_that("rejected input is an R error and R goes on", {
  e <- expect_error(
    margules_ln_gamma(1, 1, 2),
    class = "ricemath_activity_invalid_input"
  )
  expect_identical(e$field, "x1")
  expect_error(dhll_ln_gamma(-1, 1, 1, 0.1), class = "ricemath_activity_error")
  expect_error(margules_ln_gamma("a", 1, 0.5), "a12 must be numeric")
  expect_error(margules_ln_gamma(c(1, 2), 1, 0.5), "a12 must be one number")
  expect_error(
    wilson_ln_gamma(interaction_table(-1, 0, 0), 300, 1),
    "whole number"
  )
  expect_error(wilson_ln_gamma(list(), 300, 1), "no element")
  expect_length(margules_ln_gamma(1, 1, 0.5), 2)
})

test_that("the pressure functions use the R function and pass on its error", {
  ideal <- function(x) numeric(length(x))
  bubble <- bubble_pressure(c(2, 4), c(0.5, 0.5), ideal)
  expect_equal(bubble$pressure, 3)
  expect_equal(bubble$y, c(1, 2) / 3)
  dew <- dew_pressure(c(2, 4), bubble$y, ideal)
  expect_equal(dew$pressure, 3)
  expect_equal(dew$x, c(0.5, 0.5))
  expect_error(bubble_pressure(1, 1, function(x) stop("mine")), "mine")
  expect_error(
    bubble_pressure(1, 1, function(x) numeric()),
    class = "ricemath_activity_error"
  )
})

test_that("a matrix is read row after row and the version is text", {
  a <- matrix(c(0, 2, 1, 0), 2, byrow = TRUE)
  expect_identical(interaction_table(2, a, a)$a, c(0, 2, 1, 0))
  expect_match(library_version(), "^[0-9]+\\.")
})
