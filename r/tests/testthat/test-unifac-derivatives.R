unifac_data <- Sys.getenv("RICEMATH_ACTIVITY_DATA")
unifac_root <- if (nzchar(unifac_data)) {
  dirname(dirname(normalizePath(unifac_data)))
} else {
  normalizePath(file.path("..", "..", ".."))
}
unifac_numbers <- function(text) {
  if (text == "-") numeric() else as.numeric(strsplit(text, ",")[[1]])
}
unifac_data_lines <- function(...) {
  lines <- readLines(file.path(unifac_root, ...))
  lines[!grepl("^(#|case\\t|function\\t)", lines)]
}
unifac_cases <- list()
for (line in unifac_data_lines("tests", "fixtures", "cases.tsv")) {
  p <- strsplit(line, "\t")[[1]]
  unifac_cases[[p[1]]][[p[2]]] <- unifac_numbers(p[3])
}

# Given generated UNIFAC references, when R calls each derivative, then the
# result has the core shape and matches the tolerance of the reference row.
unifac_names <- c(
  "unifac_ln_gamma_dt", "unifac_excess_enthalpy", "unifac_ln_gamma_dn",
  "unifac_dortmund_ln_gamma_dt", "unifac_dortmund_excess_enthalpy",
  "unifac_dortmund_ln_gamma_dn"
)
unifac_rows <- lapply(unifac_data_lines("tests", "data", "unifac_derivatives.tsv"),
                       function(line) strsplit(line, "\t")[[1]])

unifac_invoke <- function(row, temperature = as.numeric(row[3]), amounts = unifac_numbers(row[4])) {
  case <- unifac_cases[[row[2]]]
  groups <- unifac_groups(case$n, case$m, case$R, case$Q, case$main, case$nu)
  psi <- interaction_table(
    if (is.null(case$pm)) case$m else case$pm,
    if (is.null(case$a)) numeric() else case$a,
    if (is.null(case$b)) numeric() else case$b,
    if (is.null(case$e)) numeric() else case$e,
    if (is.null(case$f)) numeric() else case$f
  )
  get(row[1])(groups, psi, temperature, amounts)
}

test_that("UNIFAC derivatives replay every generated reference row", {
  expect_setequal(unique(vapply(unifac_rows, `[`, "", 1L)), unifac_names)
  for (row in unifac_rows) {
    got <- unifac_invoke(row)
    n <- length(unifac_numbers(row[4]))
    if (grepl("_dn$", row[1])) {
      expect_equal(dim(got), c(n, n))
      got <- as.vector(t(got))
    } else {
      expect_null(dim(got))
      expect_length(got, if (grepl("enthalpy$", row[1])) 1L else n)
    }
    want <- unifac_numbers(row[5])
    bound <- as.numeric(row[6]) * as.numeric(row[7]) * .Machine$double.eps
    expect_true(max(abs(got - want)) <= bound, info = paste(row[1:4], collapse = " "))
  }
})

test_that("UNIFAC derivatives preserve temperature and composition errors", {
  for (name in unifac_names) {
    row <- Filter(function(row) row[1] == name, unifac_rows)[[1L]]
    for (temperature in c(0, -1, Inf, NaN)) {
      error <- tryCatch(unifac_invoke(row, temperature), error = identity)
      expect_s3_class(error, "ricemath_activity_invalid_input")
      expect_identical(error$field, "t")
    }
    error <- tryCatch(unifac_invoke(row, amounts = numeric()), error = identity)
    expect_s3_class(error, "ricemath_activity_invalid_input")
    expect_identical(error$field, "x")
  }
})

test_that("UNIFAC derivative workspace helpers cover reference subgroup counts", {
  for (row in unifac_rows) {
    g <- length(unifac_cases[[row[2]]]$R)
    expect_equal(unifac_dt_work_len(g), 7 * g)
    expect_equal(unifac_dn_work_len(g), 6 * g)
  }
  expect_equal(unifac_dt_work_len(0), 0)
  expect_equal(unifac_dn_work_len(0), 0)
  for (f in list(unifac_dt_work_len, unifac_dn_work_len)) {
    for (g in c(-1, 0.5, Inf, NA_real_)) {
      expect_error(f(g), "g must be a whole number")
    }
    expect_error(f("3"), "g must be numeric")
    expect_error(f(c(1, 2)), "g must be one number")
  }
})
