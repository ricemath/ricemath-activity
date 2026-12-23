# Given the repository reference files, the seven derivative functions match
# them at the tolerance of the Rust test.
data_dir <- Sys.getenv("RICEMATH_ACTIVITY_DATA")
root <- if (nzchar(data_dir)) {
  dirname(dirname(normalizePath(data_dir)))
} else {
  normalizePath(file.path("..", "..", ".."))
}
names7 <- c(
  "wilson_ln_gamma_dt", "wilson_excess_enthalpy", "wilson_ln_gamma_dn",
  "nrtl_ln_gamma_dt", "nrtl_excess_enthalpy", "uniquac_ln_gamma_dt",
  "uniquac_excess_enthalpy"
)

numbers <- function(text) {
  if (text == "-") numeric() else as.numeric(strsplit(text, ",")[[1]])
}

data_lines <- function(...) {
  lines <- readLines(file.path(root, ...))
  lines[!grepl("^(#|case\t|function\t)", lines)]
}

cases <- list()
for (line in data_lines("tests", "fixtures", "cases.tsv")) {
  p <- strsplit(line, "\t")[[1]]
  cases[[p[1]]][[p[2]]] <- numbers(p[3])
}

invoke <- function(name, case, t, x, f32 = FALSE) {
  tau <- interaction_table(
    case$n,
    if (is.null(case$a)) numeric() else case$a,
    if (is.null(case$b)) numeric() else case$b,
    if (is.null(case$e)) numeric() else case$e,
    if (is.null(case$f)) numeric() else case$f
  )
  alpha <- if (is.null(case$alpha)) numeric() else case$alpha
  f <- get(if (f32) paste0(name, "_f32") else name)
  if (grepl("^wilson", name)) {
    f(tau, t, x)
  } else if (grepl("^nrtl", name)) {
    f(tau, alpha, t, x, alpha / 1024)
  } else {
    f(case$r, case$q, tau, t, x)
  }
}

rows <- list()
for (file in c("derivatives_t.tsv", "derivatives_n.tsv")) {
  for (line in data_lines("tests", "data", file)) {
    p <- strsplit(line, "\t")[[1]]
    if (p[1] %in% names7) rows[[length(rows) + 1L]] <- p
  }
}

test_that("every reference row matches at the Rust tolerance", {
  expect_true(length(rows) > 0L)
  seen <- character()
  for (p in rows) {
    got <- as.vector(t(invoke(p[1], cases[[p[2]]], as.numeric(p[3]), numbers(p[4]))))
    want <- numbers(p[5])
    bound <- as.numeric(p[6]) * as.numeric(p[7]) * .Machine$double.eps
    expect_length(got, length(want))
    expect_true(max(abs(got - want)) <= bound, info = paste(p[1:4], collapse = " "))
    seen <- c(seen, p[1])
  }
  expect_setequal(unique(seen), names7)
})

test_that("an invalid temperature gives an invalid_input error", {
  for (name in names7) {
    p <- Filter(function(r) r[1] == name, rows)[[1L]]
    expect_error(
      invoke(name, cases[[p[2]]], -1, numbers(p[4])),
      class = "ricemath_activity_invalid_input"
    )
  }
})

test_that("the f32 forms exist", {
  for (name in names7) expect_true(is.function(get(paste0(name, "_f32"))))
})
