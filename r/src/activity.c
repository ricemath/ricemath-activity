/* Copyright (c) 2026 Kevin J. Rice
 * .Call wrappers over the C library of ricemath-activity (ricemath_activity.h).
 * Every wrapper returns list(values, error); error is NULL on success.
 * The R code checks types; these wrappers check again before they read memory. */
#include <math.h>
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_activity.h"
#include "ricemath_activity_uncertain.h"

#define MAX_COUNT 1048576.0

static size_t whole(double v, const char *name) {
  if (!R_FINITE(v) || v < 0.0 || v > MAX_COUNT || v != floor(v)) {
    Rf_error("%s must be a whole number from 0 to 1048576", name);
  }
  return (size_t)v;
}

static SEXP element(SEXP list, const char *name) {
  SEXP names = Rf_getAttrib(list, R_NamesSymbol);
  if (TYPEOF(list) == VECSXP && TYPEOF(names) == STRSXP) {
    for (R_xlen_t i = 0; i < XLENGTH(list); i++) {
      if (strcmp(CHAR(STRING_ELT(names, i)), name) == 0) {
        return VECTOR_ELT(list, i);
      }
    }
  }
  Rf_error("the model has no element %s", name);
  return R_NilValue;
}

static const double *reals(SEXP v, const char *name, size_t *len) {
  if (TYPEOF(v) != REALSXP) {
    Rf_error("%s must be a double vector", name);
  }
  *len = (size_t)XLENGTH(v);
  return REAL(v);
}

static double one(SEXP v, const char *name) {
  size_t len = 0;
  const double *p = reals(v, name, &len);
  if (len != 1) {
    Rf_error("%s must be one number", name);
  }
  return p[0];
}

/* R_alloc(0, ..) gives NULL and the library refuses NULL, so take one slot. */
static void *room(size_t count, size_t size) {
  return R_alloc(count == 0 ? 1 : count, (int)size);
}

static float *narrow(const double *p, size_t len) {
  float *out = (float *)room(len, sizeof(float));
  for (size_t i = 0; i < len; i++) {
    out[i] = (float)p[i];
  }
  return out;
}

static const size_t *indices(SEXP list, const char *name, size_t *len) {
  const double *p = reals(element(list, name), name, len);
  size_t *out = (size_t *)room(*len, sizeof(size_t));
  for (size_t i = 0; i < *len; i++) {
    out[i] = whole(p[i], name);
  }
  return out;
}

static SEXP text(const char *s, size_t max) {
  size_t len = 0;
  while (len < max && s[len] != '\0') {
    len++;
  }
  return Rf_ScalarString(Rf_mkCharLenCE(s, (int)len, CE_UTF8));
}

static SEXP failure(int32_t code, const rm_activity_error_detail *d) {
  static const char *names[] = {"status", "kind", "kind_name", "field", "reason",
                                "expected", "found", "index", "expected_value",
                                "found_value", ""};
  int32_t kind = rm_activity_error_kind(code);
  const char *kind_name = rm_activity_error_kind_name(kind);
  SEXP e = PROTECT(Rf_mkNamed(VECSXP, names));
  SET_VECTOR_ELT(e, 0, Rf_ScalarInteger(code));
  SET_VECTOR_ELT(e, 1, Rf_ScalarInteger(kind));
  SET_VECTOR_ELT(e, 2, Rf_mkString(kind_name));
  SET_VECTOR_ELT(e, 3, text(d->field, sizeof d->field));
  SET_VECTOR_ELT(e, 4, text(d->reason, sizeof d->reason));
  if (d->set & RM_ACTIVITY_DETAIL_EXPECTED) {
    SET_VECTOR_ELT(e, 5, Rf_ScalarReal((double)d->expected));
  }
  if (d->set & RM_ACTIVITY_DETAIL_FOUND) {
    SET_VECTOR_ELT(e, 6, Rf_ScalarReal((double)d->found));
  }
  if (d->set & RM_ACTIVITY_DETAIL_INDEX) {
    SET_VECTOR_ELT(e, 7, Rf_ScalarReal((double)d->index));
  }
  if (d->set & RM_ACTIVITY_DETAIL_EXPECTED_VALUE) {
    SET_VECTOR_ELT(e, 8, Rf_ScalarReal(d->expected_value));
  }
  if (d->set & RM_ACTIVITY_DETAIL_FOUND_VALUE) {
    SET_VECTOR_ELT(e, 9, Rf_ScalarReal(d->found_value));
  }
  UNPROTECT(1);
  return e;
}

/* list(values, error) from a result of either width. */
static SEXP result(int32_t code, const rm_activity_error_detail *d,
                   const double *wide, const float *small, size_t len) {
  SEXP out = PROTECT(Rf_allocVector(VECSXP, 2));
  if (code == RM_ACTIVITY_OK) {
    SEXP values = Rf_allocVector(REALSXP, (R_xlen_t)len);
    SET_VECTOR_ELT(out, 0, values);
    for (size_t i = 0; i < len; i++) {
      REAL(values)[i] = small != NULL ? (double)small[i] : wide[i];
    }
  } else {
    SET_VECTOR_ELT(out, 1, failure(code, d));
  }
  UNPROTECT(1);
  return out;
}

/* Functions of scalars only. The ids are those of .scalar_args in R. */
static SEXP C_scalar(SEXP id_, SEXP f32_, SEXP args) {
  int id = Rf_asInteger(id_);
  int f32 = Rf_asLogical(f32_);
  size_t n = 0;
  const double *a = reals(args, "arguments", &n);
  static const size_t arity[] = {3, 3, 3, 3, 3, 3, 3, 3, 4, 5, 4, 10, 10};
  if (id < 0 || id > 12 || n != arity[id]) {
    Rf_error("wrong arguments");
  }
  const float *s = narrow(a, n);
  rm_activity_error_detail d;
  double out[2] = {0.0, 0.0};
  float small[2] = {0.0f, 0.0f};
  int32_t code = 0;
  size_t len = (id == 0 || id == 2 || id == 4 || id == 6) ? 2 : 1;
#define SCALAR3(fn)                                                  \
  code = f32 ? fn##_f32(s[0], s[1], s[2], small, &d)                 \
             : fn(a[0], a[1], a[2], out, &d)
#define SCALAR10(fn)                                                 \
  code = f32 ? fn##_f32(s[0], s[1], s[2], s[3], s[4], s[5], s[6],    \
                        s[7], s[8], s[9], small, &d)                 \
             : fn(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7],    \
                  a[8], a[9], out, &d)
  switch (id) {
  case 0: SCALAR3(rm_activity_margules_ln_gamma); break;
  case 1: SCALAR3(rm_activity_margules_gibbs_excess); break;
  case 2: SCALAR3(rm_activity_van_laar_ln_gamma); break;
  case 3: SCALAR3(rm_activity_van_laar_gibbs_excess); break;
  case 4: SCALAR3(rm_activity_margules_ln_gamma_dx); break;
  case 5: SCALAR3(rm_activity_margules_stability); break;
  case 6: SCALAR3(rm_activity_van_laar_ln_gamma_dx); break;
  case 7: SCALAR3(rm_activity_van_laar_stability); break;
  case 8:
    code = f32 ? rm_activity_dhll_ln_gamma_f32(s[0], s[1], s[2], s[3], small, &d)
               : rm_activity_dhll_ln_gamma(a[0], a[1], a[2], a[3], out, &d);
    break;
  case 9:
    code = f32 ? rm_activity_edh_ln_gamma_f32(s[0], s[1], s[2], s[3], s[4], small, &d)
               : rm_activity_edh_ln_gamma(a[0], a[1], a[2], a[3], a[4], out, &d);
    break;
  case 10:
    code = f32 ? rm_activity_davies_ln_gamma_f32(s[0], s[1], s[2], s[3], small, &d)
               : rm_activity_davies_ln_gamma(a[0], a[1], a[2], a[3], out, &d);
    break;
  case 11: SCALAR10(rm_activity_pitzer_ln_gamma); break;
  default: SCALAR10(rm_activity_pitzer_osmotic_coefficient); break;
  }
  return result(code, &d, out, f32 ? small : NULL, len);
}

static rm_activity_interaction table(SEXP list) {
  rm_activity_interaction t;
  t.n = whole(one(element(list, "n"), "n"), "n");
  t.a = reals(element(list, "a"), "a", &t.a_len);
  t.b = reals(element(list, "b"), "b", &t.b_len);
  t.e = reals(element(list, "e"), "e", &t.e_len);
  t.f = reals(element(list, "f"), "f", &t.f_len);
  return t;
}

static rm_activity_interaction_f32 table_f32(const rm_activity_interaction *t) {
  rm_activity_interaction_f32 s;
  s.n = t->n;
  s.a = narrow(t->a, t->a_len);
  s.a_len = t->a_len;
  s.b = narrow(t->b, t->b_len);
  s.b_len = t->b_len;
  s.e = narrow(t->e, t->e_len);
  s.e_len = t->e_len;
  s.f = narrow(t->f, t->f_len);
  s.f_len = t->f_len;
  return s;
}

/* The operation of a model function. */
enum { LN_GAMMA = 0, GIBBS = 1, DN = 2, DT = 3, ENTHALPY = 4 };

#define OUTPUTS(n, op) \
  ((op) == LN_GAMMA || (op) == DT ? (n) : (op) == DN ? (n) * (n) : 1)

static double *output(size_t count) {
  if ((double)count > MAX_COUNT) {
    Rf_error("the mixture is too large");
  }
  return (double *)room(count, sizeof(double));
}

/* The call shapes: with work and out_len, with out_len only, with a single out. */
#define WITH_WORK(fn, m, tt, xx, o) fn(&m, tt, xx, x_len, work, work_len, o, len, &d)
#define NO_WORK(fn, m, tt, xx, o) fn(&m, tt, xx, x_len, o, len, &d)
#define SINGLE(fn, m, tt, xx, o) fn(&m, tt, xx, x_len, o, &d)
#define WORK_ONE(fn, m, tt, xx, o) fn(&m, tt, xx, x_len, work, work_len, o, &d)
#define BOTH(shape, fn, m, ms)                                       \
  code = f32 ? shape(fn##_f32, ms, (float)t, xs, small)              \
             : shape(fn, m, t, x, out)

/* kind: 0 Wilson, 1 NRTL, 2 UNIQUAC, 3 regular, 4 Flory-Huggins,
 * 5 UNIFAC, 6 Dortmund UNIFAC. */
static SEXP C_model(SEXP kind_, SEXP op_, SEXP f32_, SEXP model, SEXP t_, SEXP x_) {
  int kind = Rf_asInteger(kind_);
  int op = Rf_asInteger(op_);
  int f32 = Rf_asLogical(f32_);
  double t = one(t_, "t");
  size_t x_len = 0;
  const double *x = reals(x_, "x", &x_len);
  const float *xs = narrow(x, x_len);
  rm_activity_error_detail d;
  int32_t code = 0;
  size_t len = 1;
  double *out = NULL;
  float *small = NULL;
#define PREPARE(n)                                                   \
  len = OUTPUTS((size_t)(n), op);                                    \
  out = output(len);                                                 \
  small = (float *)room(len, sizeof(float))

  if (kind == 0) {
    rm_activity_interaction m = table(model);
    rm_activity_interaction_f32 s = table_f32(&m);
    size_t work_len = (op >= DN ? 4 : RM_ACTIVITY_WILSON_WORK) * m.n;
    double *work = output(work_len);
    PREPARE(m.n);
    if (op == LN_GAMMA) {
      BOTH(WITH_WORK, rm_activity_wilson_ln_gamma, m, s);
    } else if (op == DN) {
      BOTH(WITH_WORK, rm_activity_wilson_ln_gamma_dn, m, s);
    } else if (op == DT) {
      BOTH(WITH_WORK, rm_activity_wilson_ln_gamma_dt, m, s);
    } else if (op == ENTHALPY) {
      BOTH(WORK_ONE, rm_activity_wilson_excess_enthalpy, m, s);
    } else {
      BOTH(SINGLE, rm_activity_wilson_gibbs_excess, m, s);
    }
  } else if (kind == 1) {
    rm_activity_nrtl m;
    rm_activity_nrtl_f32 s;
    m.tau = table(element(model, "tau"));
    m.alpha = reals(element(model, "alpha"), "alpha", &m.alpha_len);
    s.tau = table_f32(&m.tau);
    s.alpha = narrow(m.alpha, m.alpha_len);
    s.alpha_len = m.alpha_len;
    size_t work_len = (op >= DT ? 4 : RM_ACTIVITY_NRTL_WORK) * m.tau.n;
    double *work = output(work_len);
    size_t adt_len = 0;
    const double *adt = op >= DT ? reals(element(model, "alpha_dt"), "alpha_dt", &adt_len) : NULL;
    const float *adts = narrow(adt, adt_len);
    PREPARE(m.tau.n);
    if (op == DT) {
      code = f32 ? rm_activity_nrtl_ln_gamma_dt_f32(&s, (float)t, xs, x_len, adts, adt_len, work, work_len, small, len, &d)
                 : rm_activity_nrtl_ln_gamma_dt(&m, t, x, x_len, adt, adt_len, work, work_len, out, len, &d);
    } else if (op == ENTHALPY) {
      code = f32 ? rm_activity_nrtl_excess_enthalpy_f32(&s, (float)t, xs, x_len, adts, adt_len, work, work_len, small, &d)
                 : rm_activity_nrtl_excess_enthalpy(&m, t, x, x_len, adt, adt_len, work, work_len, out, &d);
    } else if (op == LN_GAMMA) {
      BOTH(WITH_WORK, rm_activity_nrtl_ln_gamma, m, s);
    } else if (op == GIBBS) {
      BOTH(SINGLE, rm_activity_nrtl_gibbs_excess, m, s);
    } else {
      BOTH(WITH_WORK, rm_activity_nrtl_ln_gamma_dn, m, s);
    }
  } else if (kind == 2) {
    rm_activity_uniquac m;
    rm_activity_uniquac_f32 s;
    m.tau = table(element(model, "tau"));
    m.r = reals(element(model, "r"), "r", &m.r_len);
    m.q = reals(element(model, "q"), "q", &m.q_len);
    s.tau = table_f32(&m.tau);
    s.r = narrow(m.r, m.r_len);
    s.r_len = m.r_len;
    s.q = narrow(m.q, m.q_len);
    s.q_len = m.q_len;
    size_t work_len = (op >= DT ? 4 : RM_ACTIVITY_UNIQUAC_WORK) * m.tau.n;
    double *work = output(work_len);
    PREPARE(m.tau.n);
    if (op == DT) {
      BOTH(WITH_WORK, rm_activity_uniquac_ln_gamma_dt, m, s);
    } else if (op == ENTHALPY) {
      BOTH(WORK_ONE, rm_activity_uniquac_excess_enthalpy, m, s);
    } else if (op == LN_GAMMA) {
      BOTH(WITH_WORK, rm_activity_uniquac_ln_gamma, m, s);
    } else if (op == GIBBS) {
      BOTH(SINGLE, rm_activity_uniquac_gibbs_excess, m, s);
    } else {
      BOTH(WITH_WORK, rm_activity_uniquac_ln_gamma_dn, m, s);
    }
  } else if (kind == 3 || kind == 4) {
    rm_activity_regular m;
    rm_activity_regular_f32 s;
    m.v = reals(element(model, "v"), "v", &m.v_len);
    m.delta = reals(element(model, "delta"), "delta", &m.delta_len);
    s.v = narrow(m.v, m.v_len);
    s.v_len = m.v_len;
    s.delta = narrow(m.delta, m.delta_len);
    s.delta_len = m.delta_len;
    PREPARE(m.v_len);
    if (kind == 3 && op == LN_GAMMA) {
      BOTH(NO_WORK, rm_activity_regular_ln_gamma, m, s);
    } else if (kind == 3 && op == GIBBS) {
      BOTH(SINGLE, rm_activity_regular_gibbs_excess, m, s);
    } else if (kind == 3) {
      BOTH(NO_WORK, rm_activity_regular_ln_gamma_dn, m, s);
    } else if (op == LN_GAMMA) {
      BOTH(NO_WORK, rm_activity_regular_flory_huggins_ln_gamma, m, s);
    } else if (op == GIBBS) {
      BOTH(SINGLE, rm_activity_regular_flory_huggins_gibbs_excess, m, s);
    } else {
      BOTH(NO_WORK, rm_activity_regular_flory_huggins_ln_gamma_dn, m, s);
    }
  } else if (kind == 5 || kind == 6) {
    rm_activity_unifac m;
    rm_activity_unifac_f32 s;
    SEXP g = element(model, "groups");
    m.groups.n = whole(one(element(g, "n"), "n"), "n");
    m.groups.m = whole(one(element(g, "m"), "m"), "m");
    m.groups.r = reals(element(g, "r"), "r", &m.groups.r_len);
    m.groups.q = reals(element(g, "q"), "q", &m.groups.q_len);
    m.groups.main = indices(g, "main", &m.groups.main_len);
    m.groups.nu = reals(element(g, "nu"), "nu", &m.groups.nu_len);
    m.psi = table(element(model, "psi"));
    s.groups.n = m.groups.n;
    s.groups.m = m.groups.m;
    s.groups.r = narrow(m.groups.r, m.groups.r_len);
    s.groups.r_len = m.groups.r_len;
    s.groups.q = narrow(m.groups.q, m.groups.q_len);
    s.groups.q_len = m.groups.q_len;
    s.groups.main = m.groups.main;
    s.groups.main_len = m.groups.main_len;
    s.groups.nu = narrow(m.groups.nu, m.groups.nu_len);
    s.groups.nu_len = m.groups.nu_len;
    s.psi = table_f32(&m.psi);
    size_t work_len = 0;
    int32_t work_code;
    if (op == DN) {
      work_code = rm_activity_unifac_dn_work_len(m.groups.r_len, &work_len, &d);
    } else if (op == DT || op == ENTHALPY) {
      work_code = rm_activity_unifac_dt_work_len(m.groups.r_len, &work_len, &d);
    } else {
      work_code = rm_activity_unifac_work_len(m.groups.n, m.groups.r_len, &work_len, &d);
    }
    if (work_code != RM_ACTIVITY_OK) {
      return result(work_code, &d, NULL, NULL, 0);
    }
    double *work = output(work_len);
    PREPARE(m.groups.n);
    if (kind == 5 && op == DN) {
      BOTH(WITH_WORK, rm_activity_unifac_ln_gamma_dn, m, s);
    } else if (kind == 5 && op == DT) {
      BOTH(WITH_WORK, rm_activity_unifac_ln_gamma_dt, m, s);
    } else if (kind == 5 && op == ENTHALPY) {
      BOTH(WORK_ONE, rm_activity_unifac_excess_enthalpy, m, s);
    } else if (kind == 6 && op == DN) {
      BOTH(WITH_WORK, rm_activity_unifac_dortmund_ln_gamma_dn, m, s);
    } else if (kind == 6 && op == DT) {
      BOTH(WITH_WORK, rm_activity_unifac_dortmund_ln_gamma_dt, m, s);
    } else if (kind == 6 && op == ENTHALPY) {
      BOTH(WORK_ONE, rm_activity_unifac_dortmund_excess_enthalpy, m, s);
    } else if (kind == 5 && op == LN_GAMMA) {
      BOTH(WITH_WORK, rm_activity_unifac_ln_gamma, m, s);
    } else if (kind == 5) {
      code = f32 ? rm_activity_unifac_gibbs_excess_f32(&s, (float)t, xs, x_len, work, work_len, small, &d)
                 : rm_activity_unifac_gibbs_excess(&m, t, x, x_len, work, work_len, out, &d);
    } else if (op == LN_GAMMA) {
      BOTH(WITH_WORK, rm_activity_unifac_dortmund_ln_gamma, m, s);
    } else {
      code = f32 ? rm_activity_unifac_dortmund_gibbs_excess_f32(&s, (float)t, xs, x_len, work, work_len, small, &d)
                 : rm_activity_unifac_dortmund_gibbs_excess(&m, t, x, x_len, work, work_len, out, &d);
    }
  } else {
    Rf_error("unknown model");
  }
  return result(code, &d, out, f32 ? small : NULL, len);
}

static SEXP C_work_len(SEXP n, SEXP g) {
  rm_activity_error_detail d;
  size_t len = 0;
  int32_t code = rm_activity_unifac_work_len(whole(one(n, "n"), "n"), whole(one(g, "g"), "g"), &len, &d);
  double value = (double)len;
  return result(code, &d, &value, NULL, 1);
}

static SEXP C_derivative_work_len(SEXP op_, SEXP g) {
  rm_activity_error_detail d;
  size_t len = 0;
  size_t count = whole(one(g, "g"), "g");
  int32_t code = Rf_asInteger(op_) == DN
      ? rm_activity_unifac_dn_work_len(count, &len, &d)
      : rm_activity_unifac_dt_work_len(count, &len, &d);
  double value = (double)len;
  return result(code, &d, &value, NULL, 1);
}

/* The R function of the running pressure call. R is single threaded; each
 * call saves and restores it, so ln_gamma may call a pressure function. */
static SEXP host = NULL;

typedef struct {
  const double *wide;
  const float *small;
  size_t n;
  double *out_wide;
  float *out_small;
  int ok;
} host_call;

static void run_host(void *data) {
  host_call *c = (host_call *)data;
  SEXP x = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)c->n));
  for (size_t i = 0; i < c->n; i++) {
    REAL(x)[i] = c->small != NULL ? (double)c->small[i] : c->wide[i];
  }
  SEXP call = PROTECT(Rf_lang2(host, x));
  SEXP value = PROTECT(Rf_eval(call, R_GlobalEnv));
  if (TYPEOF(value) == REALSXP && (size_t)XLENGTH(value) == c->n) {
    for (size_t i = 0; i < c->n; i++) {
      if (c->out_small != NULL) {
        c->out_small[i] = (float)REAL(value)[i];
      } else {
        c->out_wide[i] = REAL(value)[i];
      }
    }
    c->ok = 1;
  }
  UNPROTECT(3);
}

/* R_ToplevelExec stops any R error here, so it never jumps through the library. */
static double host_ln_gamma(const double *x, size_t n, double *out) {
  host_call c = {x, NULL, n, out, NULL, 0};
  return R_ToplevelExec(run_host, &c) && c.ok ? 0.0 : R_NaN;
}

static float host_ln_gamma_f32(const float *x, size_t n, float *out) {
  host_call c = {NULL, x, n, NULL, out, 0};
  return R_ToplevelExec(run_host, &c) && c.ok ? 0.0f : (float)R_NaN;
}

/* values: the pressure, then the fractions of the other phase. */
static SEXP C_pressure(SEXP dew_, SEXP f32_, SEXP psat_, SEXP z_, SEXP ln_gamma) {
  int dew = Rf_asLogical(dew_);
  int f32 = Rf_asLogical(f32_);
  size_t n = 0;
  size_t z_len = 0;
  const double *psat = reals(psat_, "psat", &n);
  const double *z = reals(z_, dew ? "y" : "x", &z_len);
  if (!Rf_isFunction(ln_gamma)) {
    Rf_error("ln_gamma must be a function");
  }
  double *values = output(n + 1);
  float *small = (float *)room(n + 1, sizeof(float));
  rm_activity_error_detail d;
  int32_t code = 0;
  SEXP saved = host;
  host = ln_gamma;
  if (f32) {
    const float *p = narrow(psat, n);
    const float *s = narrow(z, z_len);
    float *work = (float *)room(n, sizeof(float));
    code = dew ? rm_activity_dew_pressure_f32(p, n, s, z_len, host_ln_gamma_f32, work, n, small + 1, n, small, &d)
               : rm_activity_bubble_pressure_f32(p, n, s, z_len, host_ln_gamma_f32, small + 1, n, small, &d);
  } else {
    double *work = output(n);
    code = dew ? rm_activity_dew_pressure(psat, n, z, z_len, host_ln_gamma, work, n, values + 1, n, values, &d)
               : rm_activity_bubble_pressure(psat, n, z, z_len, host_ln_gamma, values + 1, n, values, &d);
  }
  host = saved;
  return result(code, &d, values, f32 ? small : NULL, n + 1);
}


/* Numbers with an uncertainty: list(value, std_dev, note, gradient, error). Same ids as C_scalar.
 * value, std_dev and corr (or NULL) hold the real inputs; exact holds the whole-number inputs. */
#define UNP(...) __VA_ARGS__
#define PROP(fn, X32, X64)                                                     \
  code = f32 ? fn##_f32_propagate(sv, ss, UNP X32 scorr, sov, sos, note, sgrad, &d) \
             : fn##_propagate(v, sd, UNP X64 corr, ov, os, note, grad, &d)

static SEXP C_propagate(SEXP id_, SEXP f32_, SEXP value_, SEXP std_, SEXP exact_, SEXP corr_) {
  int id = Rf_asInteger(id_);
  int f32 = Rf_asLogical(f32_);
  size_t n = 0, m = 0, e = 0, c = 0;
  const double *v = reals(value_, "value", &n);
  const double *sd = reals(std_, "std_dev", &m);
  const double *x = reals(exact_, "exact", &e);
  static const size_t inputs[] = {3, 3, 3, 3, 3, 3, 3, 3, 2, 3, 2, 6, 6};
  static const size_t whole_count[] = {0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 4, 4};
  if (id < 0 || id > 12 || n != inputs[id] || m != n || e != whole_count[id]) {
    Rf_error("wrong arguments");
  }
  const double *corr = NULL;
  if (corr_ != R_NilValue) {
    corr = reals(corr_, "corr", &c);
    if (c != n * n) {
      Rf_error("corr must have %d numbers", (int)(n * n));
    }
  }
  size_t rows = (id == 0 || id == 2 || id == 4 || id == 6) ? 2 : 1;
  double ov[2] = {0, 0}, os[2] = {0, 0}, grad[12];
  float sov[2] = {0, 0}, sos[2] = {0, 0}, sgrad[12];
  int32_t note[2] = {0, 0};
  for (size_t i = 0; i < 12; i++) {
    grad[i] = 0.0;
    sgrad[i] = 0.0f;
  }
  const float *sv = narrow(v, n);
  const float *ss = narrow(sd, n);
  const float *scorr = corr != NULL ? narrow(corr, c) : NULL;
  double z0 = e > 0 ? x[0] : 0.0, z1 = e > 1 ? x[1] : 0.0, z2 = e > 2 ? x[2] : 0.0, z3 = e > 3 ? x[3] : 0.0;
  float t0 = (float)z0, t1 = (float)z1, t2 = (float)z2, t3 = (float)z3;
  rm_activity_error_detail d;
  int32_t code = 0;
  switch (id) {
  case 0: PROP(rm_activity_margules_ln_gamma, (), ()); break;
  case 1: PROP(rm_activity_margules_gibbs_excess, (), ()); break;
  case 2: PROP(rm_activity_van_laar_ln_gamma, (), ()); break;
  case 3: PROP(rm_activity_van_laar_gibbs_excess, (), ()); break;
  case 4: PROP(rm_activity_margules_ln_gamma_dx, (), ()); break;
  case 5: PROP(rm_activity_margules_stability, (), ()); break;
  case 6: PROP(rm_activity_van_laar_ln_gamma_dx, (), ()); break;
  case 7: PROP(rm_activity_van_laar_stability, (), ()); break;
  case 8: PROP(rm_activity_dhll_ln_gamma, (t0, t1,), (z0, z1,)); break;
  case 9: PROP(rm_activity_edh_ln_gamma, (t0, t1,), (z0, z1,)); break;
  case 10: PROP(rm_activity_davies_ln_gamma, (t0, t1,), (z0, z1,)); break;
  case 11:
    PROP(rm_activity_pitzer_ln_gamma, (t0, t1, t2, t3,), (z0, z1, z2, z3,));
    break;
  default:
    PROP(rm_activity_pitzer_osmotic_coefficient, (t0, t1, t2, t3,), (z0, z1, z2, z3,));
    break;
  }
  SEXP out = PROTECT(Rf_allocVector(VECSXP, 5));
  if (code == RM_ACTIVITY_OK) {
    SEXP val = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)rows));
    SEXP std = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)rows));
    SEXP nts = PROTECT(Rf_allocVector(INTSXP, (R_xlen_t)rows));
    SEXP gr = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(rows * n)));
    for (size_t k = 0; k < rows; k++) {
      REAL(val)[k] = f32 ? (double)sov[k] : ov[k];
      REAL(std)[k] = f32 ? (double)sos[k] : os[k];
      INTEGER(nts)[k] = note[k];
    }
    for (size_t k = 0; k < rows * n; k++) {
      REAL(gr)[k] = f32 ? (double)sgrad[k] : grad[k];
    }
    SET_VECTOR_ELT(out, 0, val);
    SET_VECTOR_ELT(out, 1, std);
    SET_VECTOR_ELT(out, 2, nts);
    SET_VECTOR_ELT(out, 3, gr);
    UNPROTECT(4);
  } else {
    SET_VECTOR_ELT(out, 4, failure(code, &d));
  }
  UNPROTECT(1);
  return out;
}

static SEXP C_note_text(SEXP note) { return Rf_mkString(rm_activity_note_text(Rf_asInteger(note))); }

static SEXP C_version(void) { return Rf_mkString(rm_activity_version()); }

static const R_CallMethodDef calls[] = {
    {"C_scalar", (DL_FUNC)&C_scalar, 3},
    {"C_model", (DL_FUNC)&C_model, 6},
    {"C_work_len", (DL_FUNC)&C_work_len, 2},
    {"C_derivative_work_len", (DL_FUNC)&C_derivative_work_len, 2},
    {"C_pressure", (DL_FUNC)&C_pressure, 5},
    {"C_propagate", (DL_FUNC)&C_propagate, 6},
    {"C_note_text", (DL_FUNC)&C_note_text, 1},
    {"C_version", (DL_FUNC)&C_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathactivity(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
