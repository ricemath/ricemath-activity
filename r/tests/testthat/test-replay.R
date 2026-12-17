# Replays every native call of the Rust fixture results through the R functions.

# Wire order of wasm/src/lib.rs.
functions <- c(
  "margules_ln_gamma", "margules_gibbs_excess", "van_laar_ln_gamma",
  "van_laar_gibbs_excess", "wilson_ln_gamma", "wilson_gibbs_excess",
  "nrtl_ln_gamma", "nrtl_gibbs_excess", "uniquac_ln_gamma",
  "uniquac_gibbs_excess", "regular_ln_gamma", "regular_gibbs_excess",
  "regular_flory_huggins_ln_gamma", "regular_flory_huggins_gibbs_excess",
  "unifac_ln_gamma", "unifac_gibbs_excess", "unifac_dortmund_ln_gamma",
  "unifac_dortmund_gibbs_excess", "unifac_work_len", "margules_ln_gamma_dx",
  "margules_stability", "van_laar_ln_gamma_dx", "van_laar_stability",
  "nrtl_ln_gamma_dn", "regular_ln_gamma_dn",
  "regular_flory_huggins_ln_gamma_dn", "uniquac_ln_gamma_dn",
  "bubble_pressure", "dew_pressure"
)

from_hex <- function(text) {
  if (text == "-") {
    return(numeric())
  }
  vapply(strsplit(text, ",")[[1]], function(h) {
    bytes <- strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L)
    readBin(as.raw(bytes), "double", size = 8, endian = "big")
  }, double(1), USE.NAMES = FALSE)
}

arguments <- function(name, slots) {
  pos <- 0
  take <- function(count = 1) {
    out <- slots[seq_len(count) + pos]
    pos <<- pos + count
    out
  }
  vec <- function() {
    count <- take()
    take(count)
  }
  table <- function() {
    n <- take()
    interaction_table(n, vec(), vec(), vec(), vec())
  }
  if (name == "unifac_work_len" || grepl("^(margules|van_laar)", name)) {
    return(as.list(slots))
  }
  if (grepl("pressure$", name)) {
    psat <- vec()
    phase <- vec()
    return(list(psat, phase, function(x) rep(NaN, length(x))))
  }
  if (startsWith(name, "unifac")) {
    n <- take()
    m <- take()
    r <- vec()
    q <- vec()
    main <- vec()
    groups <- unifac_groups(n, m, r, q, main, vec())
    model <- list(groups, table())
  } else if (startsWith(name, "regular")) {
    v <- vec()
    model <- list(v, vec())
  } else if (startsWith(name, "uniquac")) {
    r <- vec()
    q <- vec()
    model <- list(r, q, table())
  } else if (startsWith(name, "nrtl")) {
    tau <- table()
    model <- list(tau, vec())
  } else {
    model <- list(table())
  }
  t <- take()
  c(model, list(t, take(length(slots) - pos)))
}

# NULL when the R call has the status, field and result bits of the Rust call.
compare <- function(row) {
  name <- functions[as.integer(row[3]) + 1L]
  full <- paste0(name, if (row[2] == "f32") "_f32" else "")
  status <- 0L
  field <- "-"
  values <- numeric()
  tryCatch(
    {
      fn <- getExportedValue("ricemathactivity", full)
      out <- do.call(fn, arguments(name, from_hex(row[5])))
      if (is.matrix(out)) out <- t(out)
      values <- as.double(unlist(out, use.names = FALSE))
    },
    ricemath_activity_error = function(e) {
      status <<- e$kind
      if (!is.null(e$field)) field <<- e$field
    }
  )
  wanted <- from_hex(row[6])
  same <- status == as.integer(row[7]) && field == row[8] &&
    identical(values, wanted, single.NA = FALSE, num.eq = FALSE)
  if (same) NULL else paste(full, "case", row[4], "status", status, field)
}

results <- function() {
  path <- Sys.getenv("RICEMATH_ACTIVITY_RESULTS")
  if (!nzchar(path)) {
    stop("RICEMATH_ACTIVITY_RESULTS must name the Rust fixture_results.tsv")
  }
  lines <- readLines(path)
  end <- lines[length(lines)]
  stopifnot(startsWith(end, "END "))
  list(
    rows = strsplit(lines[-length(lines)], "\t"),
    end = as.integer(substring(end, 5))
  )
}

test_that("every native row has equal status, field and result bits", {
  data <- results()
  differences <- unlist(lapply(data$rows, compare))
  expect_equal(head(differences, 10), NULL)
  expect_length(data$rows, data$end)
})

test_that("both widths of every function of the table are replayed", {
  seen <- vapply(results()$rows, function(r) paste(r[2], r[3]), "")
  wanted <- outer(c("f64", "f32"), seq_along(functions) - 1L, paste)
  expect_setequal(unique(seen), as.vector(wanted))
})

test_that("a changed reference is found", {
  rows <- results()$rows
  good <- Filter(function(r) r[7] == "0", rows)[[1]]
  good[7] <- "1"
  expect_false(is.null(compare(good)))
})
