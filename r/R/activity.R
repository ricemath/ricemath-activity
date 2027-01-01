# Copyright (c) 2026 Kevin J. Rice
# R functions over the C library of ricemath-activity.

.num <- function(x, name) {
  if (!is.numeric(x) && !(is.logical(x) && all(is.na(x)))) {
    stop(name, " must be numeric", call. = FALSE)
  }
  # A matrix is read row after row, as the library reads it.
  if (is.matrix(x)) x <- t(x)
  as.double(x)
}

.one <- function(x, name) {
  x <- .num(x, name)
  if (length(x) != 1L) stop(name, " must be one number", call. = FALSE)
  x
}

.error <- function(e) {
  field <- if (nzchar(e$field)) e$field else NULL
  message <- switch(e$kind_name,
    invalid_input = sprintf("invalid input %s: %s", e$field, e$reason),
    no_value = paste("no value:", e$reason),
    not_converged = sprintf("not converged after %.17g steps", e$found),
    paste("ricemath-activity:", e$kind_name)
  )
  e$field <- field
  structure(
    class = c(
      paste0("ricemath_activity_", e$kind_name), "ricemath_activity_error",
      "error", "condition"
    ),
    c(list(message = message, call = NULL), e)
  )
}

.value <- function(r) {
  if (!is.null(r[[2L]])) stop(.error(r[[2L]]))
  r[[1L]]
}

# Functions of scalars only.
.scalar <- function(id, f32, ...) {
  args <- list(...)
  if (!all(vapply(args, is.numeric, NA)) && any(vapply(args, .is_uncertain, NA))) {
    caller <- parent.frame(2L)
    return(.uncertain_call(id, f32, args, caller))
  }
  values <- vapply(names(args), function(n) .one(args[[n]], n), double(1))
  .value(.Call(C_scalar, id, f32, unname(values)))
}

.binary <- function(id, f32) {
  force(id)
  force(f32)
  function(a12, a21, x1) .scalar(id, f32, a12 = a12, a21 = a21, x1 = x1)
}

.ionic <- function(id, f32) {
  force(id)
  force(f32)
  function(a, z_plus, z_minus, ionic_strength) {
    .scalar(id, f32,
      a = a, z_plus = z_plus, z_minus = z_minus,
      ionic_strength = ionic_strength
    )
  }
}

.edh <- function(f32) {
  force(f32)
  function(a, ba, z_plus, z_minus, ionic_strength) {
    .scalar(9L, f32,
      a = a, ba = ba, z_plus = z_plus, z_minus = z_minus,
      ionic_strength = ionic_strength
    )
  }
}

.pitzer <- function(id, f32) {
  force(id)
  force(f32)
  function(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality) {
    .scalar(id, f32,
      a_phi = a_phi, beta0 = beta0, beta1 = beta1, c_phi = c_phi,
      alpha = alpha, z_m = z_m, z_x = z_x, nu_m = nu_m, nu_x = nu_x,
      molality = molality
    )
  }
}

interaction_table <- function(n, a, b, e = numeric(), f = numeric()) {
  list(
    n = .one(n, "n"), a = .num(a, "a"), b = .num(b, "b"),
    e = .num(e, "e"), f = .num(f, "f")
  )
}

unifac_groups <- function(n, m, r, q, main, nu) {
  list(
    n = .one(n, "n"), m = .one(m, "m"), r = .num(r, "r"), q = .num(q, "q"),
    main = .num(main, "main"), nu = .num(nu, "nu")
  )
}

# op: 0 ln gamma, 1 excess Gibbs energy, 2 derivatives.
.model <- function(kind, op, f32, model, t, x) {
  out <- .value(.Call(
    C_model, kind, op, f32, model, .one(t, "t"), .num(x, "x")
  ))
  if (op == 2L) {
    n <- as.integer(round(sqrt(length(out))))
    out <- matrix(out, n, n, byrow = TRUE)
  }
  out
}

.wilson <- function(op, f32) {
  force(op)
  force(f32)
  function(lambda, t, x) .model(0L, op, f32, lambda, t, x)
}

.nrtl <- function(op, f32) {
  force(op)
  force(f32)
  function(tau, alpha, t, x) {
    .model(1L, op, f32, list(tau = tau, alpha = .num(alpha, "alpha")), t, x)
  }
}

.nrtl_t <- function(op, f32) {
  force(op)
  force(f32)
  function(tau, alpha, t, x, alpha_dt) {
    model <- list(
      tau = tau, alpha = .num(alpha, "alpha"),
      alpha_dt = .num(alpha_dt, "alpha_dt")
    )
    .model(1L, op, f32, model, t, x)
  }
}

.uniquac <- function(op, f32) {
  force(op)
  force(f32)
  function(r, q, tau, t, x) {
    model <- list(r = .num(r, "r"), q = .num(q, "q"), tau = tau)
    .model(2L, op, f32, model, t, x)
  }
}

.regular <- function(kind, op, f32) {
  force(kind)
  force(op)
  force(f32)
  function(v, delta, t, x) {
    model <- list(v = .num(v, "v"), delta = .num(delta, "delta"))
    .model(kind, op, f32, model, t, x)
  }
}

.unifac <- function(kind, op, f32) {
  force(kind)
  force(op)
  force(f32)
  function(groups, psi, t, x) {
    .model(kind, op, f32, list(groups = groups, psi = psi), t, x)
  }
}

unifac_work_len <- function(n, g) {
  .value(.Call(C_work_len, .one(n, "n"), .one(g, "g")))
}
unifac_work_len_f32 <- unifac_work_len

unifac_dt_work_len <- function(g) {
  .value(.Call(C_derivative_work_len, 3L, .one(g, "g")))
}

unifac_dn_work_len <- function(g) {
  .value(.Call(C_derivative_work_len, 2L, .one(g, "g")))
}

# Runs ln_gamma for the library and keeps its error for the caller.
.pressure <- function(dew, f32, psat, z, ln_gamma) {
  if (!is.function(ln_gamma)) stop("ln_gamma must be a function", call. = FALSE)
  failed <- NULL
  host <- function(x) {
    tryCatch(as.double(ln_gamma(x)), error = function(e) {
      failed <<- e
      NULL
    })
  }
  r <- .Call(C_pressure, dew, f32, .num(psat, "psat"), z, host)
  if (!is.null(failed)) stop(failed)
  .value(r)
}

.bubble <- function(f32) {
  force(f32)
  function(psat, x, ln_gamma) {
    out <- .pressure(FALSE, f32, psat, .num(x, "x"), ln_gamma)
    list(pressure = out[1L], y = out[-1L])
  }
}

.dew <- function(f32) {
  force(f32)
  function(psat, y, ln_gamma) {
    out <- .pressure(TRUE, f32, psat, .num(y, "y"), ln_gamma)
    list(pressure = out[1L], x = out[-1L])
  }
}

library_version <- function() .Call(C_version)

margules_ln_gamma <- .binary(0L, FALSE)
margules_ln_gamma_f32 <- .binary(0L, TRUE)
margules_gibbs_excess <- .binary(1L, FALSE)
margules_gibbs_excess_f32 <- .binary(1L, TRUE)
van_laar_ln_gamma <- .binary(2L, FALSE)
van_laar_ln_gamma_f32 <- .binary(2L, TRUE)
van_laar_gibbs_excess <- .binary(3L, FALSE)
van_laar_gibbs_excess_f32 <- .binary(3L, TRUE)
margules_ln_gamma_dx <- .binary(4L, FALSE)
margules_ln_gamma_dx_f32 <- .binary(4L, TRUE)
margules_stability <- .binary(5L, FALSE)
margules_stability_f32 <- .binary(5L, TRUE)
van_laar_ln_gamma_dx <- .binary(6L, FALSE)
van_laar_ln_gamma_dx_f32 <- .binary(6L, TRUE)
van_laar_stability <- .binary(7L, FALSE)
van_laar_stability_f32 <- .binary(7L, TRUE)

dhll_ln_gamma <- .ionic(8L, FALSE)
dhll_ln_gamma_f32 <- .ionic(8L, TRUE)
edh_ln_gamma <- .edh(FALSE)
edh_ln_gamma_f32 <- .edh(TRUE)
davies_ln_gamma <- .ionic(10L, FALSE)
davies_ln_gamma_f32 <- .ionic(10L, TRUE)
pitzer_ln_gamma <- .pitzer(11L, FALSE)
pitzer_ln_gamma_f32 <- .pitzer(11L, TRUE)
pitzer_osmotic_coefficient <- .pitzer(12L, FALSE)
pitzer_osmotic_coefficient_f32 <- .pitzer(12L, TRUE)

wilson_ln_gamma <- .wilson(0L, FALSE)
wilson_ln_gamma_f32 <- .wilson(0L, TRUE)
wilson_gibbs_excess <- .wilson(1L, FALSE)
wilson_gibbs_excess_f32 <- .wilson(1L, TRUE)

nrtl_ln_gamma <- .nrtl(0L, FALSE)
nrtl_ln_gamma_f32 <- .nrtl(0L, TRUE)
nrtl_gibbs_excess <- .nrtl(1L, FALSE)
nrtl_gibbs_excess_f32 <- .nrtl(1L, TRUE)
nrtl_ln_gamma_dn <- .nrtl(2L, FALSE)
nrtl_ln_gamma_dn_f32 <- .nrtl(2L, TRUE)

uniquac_ln_gamma <- .uniquac(0L, FALSE)
uniquac_ln_gamma_f32 <- .uniquac(0L, TRUE)
uniquac_gibbs_excess <- .uniquac(1L, FALSE)
uniquac_gibbs_excess_f32 <- .uniquac(1L, TRUE)
uniquac_ln_gamma_dn <- .uniquac(2L, FALSE)
uniquac_ln_gamma_dn_f32 <- .uniquac(2L, TRUE)

wilson_ln_gamma_dn <- .wilson(2L, FALSE)
wilson_ln_gamma_dn_f32 <- .wilson(2L, TRUE)
wilson_ln_gamma_dt <- .wilson(3L, FALSE)
wilson_ln_gamma_dt_f32 <- .wilson(3L, TRUE)
wilson_excess_enthalpy <- .wilson(4L, FALSE)
wilson_excess_enthalpy_f32 <- .wilson(4L, TRUE)

nrtl_ln_gamma_dt <- .nrtl_t(3L, FALSE)
nrtl_ln_gamma_dt_f32 <- .nrtl_t(3L, TRUE)
nrtl_excess_enthalpy <- .nrtl_t(4L, FALSE)
nrtl_excess_enthalpy_f32 <- .nrtl_t(4L, TRUE)

uniquac_ln_gamma_dt <- .uniquac(3L, FALSE)
uniquac_ln_gamma_dt_f32 <- .uniquac(3L, TRUE)
uniquac_excess_enthalpy <- .uniquac(4L, FALSE)
uniquac_excess_enthalpy_f32 <- .uniquac(4L, TRUE)

regular_ln_gamma <- .regular(3L, 0L, FALSE)
regular_ln_gamma_f32 <- .regular(3L, 0L, TRUE)
regular_gibbs_excess <- .regular(3L, 1L, FALSE)
regular_gibbs_excess_f32 <- .regular(3L, 1L, TRUE)
regular_ln_gamma_dn <- .regular(3L, 2L, FALSE)
regular_ln_gamma_dn_f32 <- .regular(3L, 2L, TRUE)
regular_flory_huggins_ln_gamma <- .regular(4L, 0L, FALSE)
regular_flory_huggins_ln_gamma_f32 <- .regular(4L, 0L, TRUE)
regular_flory_huggins_gibbs_excess <- .regular(4L, 1L, FALSE)
regular_flory_huggins_gibbs_excess_f32 <- .regular(4L, 1L, TRUE)
regular_flory_huggins_ln_gamma_dn <- .regular(4L, 2L, FALSE)
regular_flory_huggins_ln_gamma_dn_f32 <- .regular(4L, 2L, TRUE)

unifac_ln_gamma <- .unifac(5L, 0L, FALSE)
unifac_ln_gamma_f32 <- .unifac(5L, 0L, TRUE)
unifac_gibbs_excess <- .unifac(5L, 1L, FALSE)
unifac_gibbs_excess_f32 <- .unifac(5L, 1L, TRUE)
unifac_dortmund_ln_gamma <- .unifac(6L, 0L, FALSE)
unifac_dortmund_ln_gamma_f32 <- .unifac(6L, 0L, TRUE)
unifac_dortmund_gibbs_excess <- .unifac(6L, 1L, FALSE)
unifac_dortmund_gibbs_excess_f32 <- .unifac(6L, 1L, TRUE)

unifac_ln_gamma_dn <- .unifac(5L, 2L, FALSE)
unifac_ln_gamma_dt <- .unifac(5L, 3L, FALSE)
unifac_excess_enthalpy <- .unifac(5L, 4L, FALSE)
unifac_dortmund_ln_gamma_dn <- .unifac(6L, 2L, FALSE)
unifac_dortmund_ln_gamma_dt <- .unifac(6L, 3L, FALSE)
unifac_dortmund_excess_enthalpy <- .unifac(6L, 4L, FALSE)

bubble_pressure <- .bubble(FALSE)
bubble_pressure_f32 <- .bubble(TRUE)
dew_pressure <- .dew(FALSE)
dew_pressure_f32 <- .dew(TRUE)
