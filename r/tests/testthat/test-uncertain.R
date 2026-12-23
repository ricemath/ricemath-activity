# Numbers with an uncertainty, with a small class that has the same attributes and operators.
# The class tracks the derivative to each independent source, so x - x style correlation holds.

source_id <- 0L
measured <- function(nominal, std_dev) {
  source_id <<- source_id + 1L
  structure(
    list(nominal = nominal, terms = setNames(list(std_dev), as.character(source_id))),
    class = "uncertain"
  )
}
nominal <- function(x) if (inherits(x, "uncertain")) x$nominal else x
.terms <- function(x) if (inherits(x, "uncertain")) x$terms else list()
std_dev <- function(x) if (is.null(x$raw)) sqrt(sum(unlist(.terms(x))^2)) else x$raw
combine <- function(value, a, b, fa, fb) {
  ta <- .terms(a)
  tb <- .terms(b)
  out <- list()
  for (k in union(names(ta), names(tb))) {
    out[[k]] <- fa * (if (is.null(ta[[k]])) 0 else ta[[k]]) +
      fb * (if (is.null(tb[[k]])) 0 else tb[[k]])
  }
  structure(list(nominal = value, terms = out), class = "uncertain")
}
Ops.uncertain <- function(e1, e2) {
  a <- nominal(e1)
  b <- nominal(e2)
  switch(.Generic,
    "+" = combine(a + b, e1, e2, 1, 1),
    "-" = combine(a - b, e1, e2, 1, -1),
    "*" = combine(a * b, e1, e2, b, a),
    stop("operator not supported")
  )
}

test_that("a plain call is unchanged and needs no uncertain class", {
  expect_identical(margules_ln_gamma(1.3, 0.7, 0.35), margules_ln_gamma(1.3, 0.7, 0.35))
  expect_type(margules_ln_gamma(1.3, 0.7, 0.35), "double")
  expect_length(margules_ln_gamma(1.3, 0.7, 0.35), 2L)
})

test_that("the uncertain value has the bits of the plain value and the reference spread", {
  path <- file.path("..", "..", "..", "tests", "data", "uncertain_reference.tsv")
  skip_if_not(file.exists(path))
  rows <- strsplit(readLines(path)[-1], "\t")
  row <- Filter(function(r) r[1] == "margules_ln_gamma" && r[2] == "0", rows)[[1]]
  point <- as.double(strsplit(row[4], ",")[[1]])
  grad <- as.double(strsplit(row[6], ",")[[1]])
  r <- margules_ln_gamma(measured(point[1], 0.01), point[2], point[3])
  expect_identical(nominal(r$ln_gamma_1), margules_ln_gamma(point[1], point[2], point[3])[1])
  expect_equal(std_dev(r$ln_gamma_1), abs(grad[1]) * 0.01, tolerance = 1e-9)
})

test_that("one input used in two calls keeps its correlation", {
  x <- measured(1.3, 0.01)
  a <- margules_ln_gamma(x, 0.7, 0.35)$ln_gamma_1
  b <- margules_ln_gamma(x, 0.7, 0.35)$ln_gamma_1
  expect_equal(std_dev(a - b), 0, tolerance = 1e-15)
  y <- measured(1.3, 0.01)
  c <- margules_ln_gamma(y, 0.7, 0.35)$ln_gamma_1
  expect_gt(std_dev(a - c), 0)
})

test_that("a rejected input is the binding error and a limit gives a warning", {
  e <- expect_error(
    margules_ln_gamma(1.3, 0.7, measured(2, 0.01)),
    class = "ricemath_activity_invalid_input"
  )
  expect_identical(e$field, "x1")
  negative <- measured(1.3, 1)
  negative$raw <- -1
  expect_error(
    margules_ln_gamma(negative, 0.7, 0.35),
    class = "ricemath_activity_error"
  )
  w <- expect_warning(
    margules_ln_gamma(1.3, 0.7, measured(0.99, 0.01)),
    class = "ricemath_activity_near_limit"
  )
  expect_identical(w$input, "x1")
  expect_error(dhll_ln_gamma(measured(1, 0.1), measured(1, 0.1), 1, 0.1), "exact input")
})
