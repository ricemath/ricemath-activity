# Copyright (c) 2026 Kevin J. Rice
# Numbers with an uncertainty, through the S3 class `uncertain` of the caller.
# The package knows only the class name and the accessors nominal() and std_dev();
# it takes no dependency on the package that defines them. The plain path never gets here
# unless an argument is not a plain number.

.is_uncertain <- function(x) !is.numeric(x) && inherits(x, "uncertain")

.accessor <- function(name, env) {
  f <- get0(name, envir = env, mode = "function", inherits = TRUE)
  if (is.null(f)) f <- get0(name, envir = globalenv(), mode = "function", inherits = TRUE)
  if (is.null(f)) stop("no function ", name, " for the class uncertain", call. = FALSE)
  f
}

# Inputs that are whole numbers; they take no uncertainty.
.exact_names <- c("z_plus", "z_minus", "z_m", "z_x", "nu_m", "nu_x")

.fields <- function(id) {
  switch(as.character(id),
    "0" = c("ln_gamma_1", "ln_gamma_2"),
    "2" = c("ln_gamma_1", "ln_gamma_2"),
    "4" = c("ln_gamma_dx_1", "ln_gamma_dx_2"),
    "6" = c("ln_gamma_dx_1", "ln_gamma_dx_2"),
    "1" = "gibbs_excess", "3" = "gibbs_excess",
    "5" = "stability", "7" = "stability",
    "12" = "osmotic_coefficient",
    "ln_gamma"
  )
}

.correlation <- function(a, b, sa, sb, env) {
  if (identical(a, b)) return(1)
  cov <- get0("covariance", envir = env, mode = "function", inherits = TRUE)
  if (is.null(cov)) return(0)
  r <- tryCatch(as.double(cov(a, b)), error = function(e) NA_real_)
  if (length(r) != 1L || is.na(r)) return(0)
  max(-1, min(1, r / (sa * sb)))
}

.near_limit <- function(input) {
  text <- sprintf(
    "near_limit: input %s is within 2 standard deviations of its limit", input
  )
  warning(structure(
    class = c("ricemath_activity_near_limit", "warning", "condition"),
    list(message = text, call = NULL, input = input)
  ))
}

.uncertain_call <- function(id, f32, args, env) {
  nominal <- .accessor("nominal", env)
  std_dev <- .accessor("std_dev", env)
  params <- names(args)
  is_exact <- params %in% .exact_names
  is_obj <- vapply(args, .is_uncertain, NA)
  if (any(is_obj & is_exact)) {
    bad <- params[is_obj & is_exact][1L]
    stop(bad, " is an exact input and takes no uncertainty", call. = FALSE)
  }
  measured <- params[!is_exact]
  value <- vapply(measured, function(p) {
    .one(if (is_obj[[p]]) nominal(args[[p]]) else args[[p]], p)
  }, double(1))
  spread <- vapply(measured, function(p) {
    if (is_obj[[p]]) .one(std_dev(args[[p]]), "std_dev") else 0
  }, double(1))
  exact <- vapply(params[is_exact], function(p) .one(args[[p]], p), double(1))
  n <- length(measured)
  cells <- diag(n)
  for (i in seq_len(n)) for (j in seq_len(i - 1L)) {
    p <- measured[i]
    q <- measured[j]
    if (is_obj[[p]] && is_obj[[q]] && spread[i] > 0 && spread[j] > 0) {
      cells[i, j] <- cells[j, i] <-
        .correlation(args[[q]], args[[p]], spread[j], spread[i], env)
    }
  }
  corr <- if (any(cells[row(cells) != col(cells)] != 0)) as.double(t(cells)) else NULL
  r <- .Call(C_propagate, id, f32, unname(value), unname(spread), unname(exact), corr)
  if (!is.null(r[[5L]])) stop(.error(r[[5L]]))
  fields <- .fields(id)
  gone <- list()
  near <- character()
  for (k in seq_along(fields)) {
    note <- r[[3L]][k]
    kind <- bitwAnd(note, 255L)
    position <- bitwShiftR(note, 8L)
    if (kind == 1L && position >= 1L && position <= length(params)) {
      near <- union(near, params[position])
    } else if (kind == 2L) {
      gone[[fields[k]]] <- .Call(C_note_text, note)
    }
  }
  for (p in near) .near_limit(p)
  # The operators of the caller's class are found from the caller's environment.
  step <- function(total, g, x, centre) total + g * (x - centre)
  environment(step) <- env
  values <- vector("list", length(fields))
  for (k in seq_along(fields)) {
    if (!is.null(gone[[fields[k]]])) {
      values[[k]] <- NA_real_
      next
    }
    total <- r[[1L]][k]
    for (i in seq_len(n)) {
      g <- r[[4L]][(k - 1L) * n + i]
      p <- measured[i]
      if (is_obj[[p]] && g != 0) total <- step(total, g, args[[p]], nominal(args[[p]]))
    }
    values[[k]] <- total
  }
  if (length(fields) == 1L) return(values[[1L]])
  structure(
    values,
    names = fields, unavailable = gone, class = "ricemath_activity_uncertain_result"
  )
}

print.ricemath_activity_uncertain_result <- function(x, ...) {
  for (f in names(x)) {
    cat(f, ": ", sep = "")
    reason <- attr(x, "unavailable")[[f]]
    if (!is.null(reason)) {
      cat("unavailable (", reason, ")\n", sep = "")
    } else {
      print(unclass(x)[[f]])
    }
  }
  invisible(x)
}
