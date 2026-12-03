#include "ricemath_activity.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static unsigned failures;

static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) {
        ++failures;
        printf("FAIL: %s\n", name);
    }
}

static int32_t at(int32_t kind, int32_t position)
{
    return kind + 256 * (position + 1);
}

#define CHECK(expr) check((expr), #expr)
#define OFFSET(type, field, value) CHECK(offsetof(type, field) == (value))
#define F64(value) value
#define F32(value) value##f

/* Given either C numeric type, verify every model field on a 64-bit host. */
#define SMOKE(S, T, C, TOL) \
static void layouts##S(void) \
{ \
    if (sizeof(void *) == 8 && sizeof(size_t) == 8) { \
        CHECK(sizeof(rm_activity_interaction##S) == 72); \
        OFFSET(rm_activity_interaction##S, n, 0); \
        OFFSET(rm_activity_interaction##S, a, 8); \
        OFFSET(rm_activity_interaction##S, a_len, 16); \
        OFFSET(rm_activity_interaction##S, b, 24); \
        OFFSET(rm_activity_interaction##S, b_len, 32); \
        OFFSET(rm_activity_interaction##S, e, 40); \
        OFFSET(rm_activity_interaction##S, e_len, 48); \
        OFFSET(rm_activity_interaction##S, f, 56); \
        OFFSET(rm_activity_interaction##S, f_len, 64); \
        CHECK(sizeof(rm_activity_nrtl##S) == 88); \
        OFFSET(rm_activity_nrtl##S, tau, 0); \
        OFFSET(rm_activity_nrtl##S, alpha, 72); \
        OFFSET(rm_activity_nrtl##S, alpha_len, 80); \
        CHECK(sizeof(rm_activity_uniquac##S) == 104); \
        OFFSET(rm_activity_uniquac##S, tau, 0); \
        OFFSET(rm_activity_uniquac##S, r, 72); \
        OFFSET(rm_activity_uniquac##S, r_len, 80); \
        OFFSET(rm_activity_uniquac##S, q, 88); \
        OFFSET(rm_activity_uniquac##S, q_len, 96); \
        CHECK(sizeof(rm_activity_regular##S) == 32); \
        OFFSET(rm_activity_regular##S, v, 0); \
        OFFSET(rm_activity_regular##S, v_len, 8); \
        OFFSET(rm_activity_regular##S, delta, 16); \
        OFFSET(rm_activity_regular##S, delta_len, 24); \
        CHECK(sizeof(rm_activity_groups##S) == 80); \
        OFFSET(rm_activity_groups##S, n, 0); \
        OFFSET(rm_activity_groups##S, m, 8); \
        OFFSET(rm_activity_groups##S, r, 16); \
        OFFSET(rm_activity_groups##S, r_len, 24); \
        OFFSET(rm_activity_groups##S, q, 32); \
        OFFSET(rm_activity_groups##S, q_len, 40); \
        OFFSET(rm_activity_groups##S, main, 48); \
        OFFSET(rm_activity_groups##S, main_len, 56); \
        OFFSET(rm_activity_groups##S, nu, 64); \
        OFFSET(rm_activity_groups##S, nu_len, 72); \
        CHECK(sizeof(rm_activity_unifac##S) == 152); \
        OFFSET(rm_activity_unifac##S, groups, 0); \
        OFFSET(rm_activity_unifac##S, psi, 80); \
    } \
} \
static void binary##S(void) \
{ \
    T out[2] = {C(42.0), C(42.0)}; \
    T energy = C(42.0); \
    CHECK(rm_activity_margules_ln_gamma##S(C(1.2), C(0.8), C(0.0), out, NULL) == 0); \
    CHECK(out[0] == C(1.2) && out[1] == C(0.0)); \
    CHECK(rm_activity_margules_gibbs_excess##S(C(1.2), C(0.8), C(0.0), &energy, NULL) == 0); \
    CHECK(energy == C(0.0)); \
    CHECK(rm_activity_van_laar_ln_gamma##S(C(0.0), C(0.0), C(0.5), out, NULL) == 0); \
    CHECK(out[0] == C(0.0) && out[1] == C(0.0)); \
    CHECK(rm_activity_van_laar_gibbs_excess##S(C(0.0), C(0.0), C(0.5), &energy, NULL) == 0); \
    CHECK(energy == C(0.0)); \
    CHECK(rm_activity_margules_ln_gamma_dx##S(C(1.2), C(0.8), C(0.4), out, NULL) == 0); \
    CHECK(rm_activity_van_laar_ln_gamma_dx##S(C(1.2), C(0.8), C(0.4), out, NULL) == 0); \
    CHECK(rm_activity_margules_stability##S(C(1.2), C(0.8), C(0.4), &energy, NULL) == 0); \
    CHECK(rm_activity_van_laar_stability##S(C(1.2), C(0.8), C(0.4), &energy, NULL) == 0); \
} \
static void mean##S(const T *out, T energy, const char *name) \
{ \
    check(isfinite((double)out[0]) && isfinite((double)out[1]) && \
          isfinite((double)energy), name); \
    check(fabs(0.4 * (double)out[0] + 0.6 * (double)out[1] - (double)energy) <= (TOL), name); \
} \
typedef T scalar##S; \
static scalar##S ideal##S(const scalar##S *x, size_t n, scalar##S *out) \
{ \
    (void)x; \
    for (size_t i = 0; i < n; ++i) out[i] = C(0.0); \
    return C(0.0); \
} \
static void models##S(void) \
{ \
    const T a[] = {C(0.0), C(-0.3), C(0.2), C(0.0)}; \
    const T b[] = {C(0.0), C(-150.0), C(-420.0), C(0.0)}; \
    const T alpha[] = {C(0.0), C(0.3), C(0.3), C(0.0)}; \
    const T r[] = {C(2.1), C(0.92)}; \
    const T q[] = {C(1.97), C(1.4)}; \
    const T v[] = {C(1e-4), C(2e-4)}; \
    const T delta[] = {C(20000.0), C(15000.0)}; \
    const T x[] = {C(0.4), C(0.6)}; \
    const rm_activity_interaction##S lambda = {.n = 2, .a = a, .a_len = 4, .b = b, .b_len = 4}; \
    const rm_activity_nrtl##S nrtl = {lambda, alpha, 4}; \
    const rm_activity_uniquac##S uniquac = {lambda, r, 2, q, 2}; \
    const rm_activity_regular##S regular = {v, 2, delta, 2}; \
    T out[2] = {C(0.0), C(0.0)}; \
    T matrix[4] = {0}; \
    T energy = C(0.0); \
    T scratch[2] = {0}; \
    const T psat[2] = {C(20.0), C(80.0)}; \
    CHECK(rm_activity_bubble_pressure##S(psat, 2, x, 2, ideal##S, out, 2, &energy, NULL) == 0); \
    CHECK(rm_activity_dew_pressure##S(psat, 2, x, 2, ideal##S, scratch, 2, out, 2, &energy, NULL) == 0); \
    double work[17] = {0}; \
    CHECK(rm_activity_uniquac_ln_gamma_dn##S(&uniquac, C(350.0), x, 2, work, 17, matrix, 4, NULL) == 0); \
    CHECK(rm_activity_nrtl_ln_gamma_dn##S(&nrtl, C(350.0), x, 2, work, 17, matrix, 4, NULL) == 0); \
    CHECK(rm_activity_regular_ln_gamma_dn##S(&regular, C(350.0), x, 2, matrix, 4, NULL) == 0); \
    CHECK(rm_activity_regular_flory_huggins_ln_gamma_dn##S(&regular, C(350.0), x, 2, matrix, 4, NULL) == 0); \
    CHECK(rm_activity_wilson_ln_gamma##S(&lambda, C(350.0), x, 2, work, 17, out, 2, NULL) == 0); \
    CHECK(rm_activity_wilson_gibbs_excess##S(&lambda, C(350.0), x, 2, &energy, NULL) == 0); \
    mean##S(out, energy, "Wilson" #S); \
    CHECK(rm_activity_nrtl_ln_gamma##S(&nrtl, C(350.0), x, 2, work, 17, out, 2, NULL) == 0); \
    CHECK(rm_activity_nrtl_gibbs_excess##S(&nrtl, C(350.0), x, 2, &energy, NULL) == 0); \
    mean##S(out, energy, "NRTL" #S); \
    CHECK(rm_activity_uniquac_ln_gamma##S(&uniquac, C(350.0), x, 2, work, 17, out, 2, NULL) == 0); \
    CHECK(rm_activity_uniquac_gibbs_excess##S(&uniquac, C(350.0), x, 2, &energy, NULL) == 0); \
    mean##S(out, energy, "UNIQUAC" #S); \
    CHECK(rm_activity_regular_ln_gamma##S(&regular, C(300.0), x, 2, out, 2, NULL) == 0); \
    CHECK(rm_activity_regular_gibbs_excess##S(&regular, C(300.0), x, 2, &energy, NULL) == 0); \
    mean##S(out, energy, "regular" #S); \
    CHECK(rm_activity_regular_flory_huggins_ln_gamma##S(&regular, C(300.0), x, 2, out, 2, NULL) == 0); \
    CHECK(rm_activity_regular_flory_huggins_gibbs_excess##S(&regular, C(300.0), x, 2, &energy, NULL) == 0); \
    mean##S(out, energy, "Flory-Huggins" #S); \
} \
static void groups##S(void) \
{ \
    /* Input arrays generated from case 301 by Python; no reference outputs. */ \
    const T r[] = {C(0.8999999761581421), C(0.6700000166893005), C(1.2000000476837158), C(1.0), C(0.9200000166893005)}; \
    const T q[] = {C(0.8500000238418579), C(0.5400000214576721), C(1.100000023841858), C(1.2000000476837158), C(1.399999976158142)}; \
    const T nu[] = {C(2.0), C(4.0), C(0.0), C(0.0), C(0.0), C(1.0), C(1.0), C(0.0), C(1.0), C(0.0)}; \
    const T b[] = {C(0.0), C(-61.0), C(-990.0), C(-1300.0), C(35.0), C(0.0), C(-640.0), C(-470.0), C(-160.0), C(25.0), C(0.0), C(230.0), C(-300.0), C(-210.0), C(-290.0), C(0.0)}; \
    const size_t main_groups[] = {0, 0, 1, 2, 3}; \
    const T x[] = {C(0.4), C(0.6)}; \
    const rm_activity_groups##S groups = {2, 4, r, 5, q, 5, main_groups, 5, nu, 10}; \
    const rm_activity_interaction##S psi = {.n = 4, .b = b, .b_len = 16}; \
    const rm_activity_unifac##S model = {groups, psi}; \
    double work[17] = {0}; \
    T out[2] = {C(0.0), C(0.0)}; \
    T energy = C(0.0); \
    CHECK(rm_activity_unifac_ln_gamma##S(&model, C(330.0), x, 2, work, 17, out, 2, NULL) == 0); \
    CHECK(rm_activity_unifac_gibbs_excess##S(&model, C(330.0), x, 2, work, 17, &energy, NULL) == 0); \
    mean##S(out, energy, "UNIFAC" #S); \
    CHECK(rm_activity_unifac_dortmund_ln_gamma##S(&model, C(330.0), x, 2, work, 17, out, 2, NULL) == 0); \
    CHECK(rm_activity_unifac_dortmund_gibbs_excess##S(&model, C(330.0), x, 2, work, 17, &energy, NULL) == 0); \
    mean##S(out, energy, "Dortmund" #S); \
} \
static void errors##S(void) \
{ \
    const T a[] = {C(0.0), C(-0.3), C(0.2), C(0.0)}; \
    const T b[] = {C(0.0), C(-150.0), C(-420.0), C(0.0)}; \
    const T overflow[] = {C(0.0), C(800.0), C(0.0), C(0.0)}; \
    const T x[] = {C(0.4), C(0.6)}; \
    const T half[] = {C(0.5), C(0.5)}; \
    rm_activity_interaction##S lambda = {.n = 2, .a = a, .a_len = 4, .b = b, .b_len = 4}; \
    T out[2] = {C(42.0), C(42.0)}; \
    double work[2] = {0}; \
    int32_t code = rm_activity_margules_ln_gamma##S(NAN, C(0.8), C(0.3), out, NULL); \
    CHECK(code == 257); \
    CHECK(code == at(RM_ACTIVITY_INVALID_INPUT, 0)); \
    CHECK(out[0] == C(42.0) && out[1] == C(42.0)); \
    CHECK(rm_activity_wilson_ln_gamma##S(&lambda, C(0.0), x, 2, work, 2, out, 2, NULL) == at(RM_ACTIVITY_INVALID_INPUT, 1)); \
    lambda.a_len = 3; \
    CHECK(rm_activity_wilson_ln_gamma##S(&lambda, C(300.0), x, 2, work, 2, out, 2, NULL) == at(RM_ACTIVITY_INVALID_INPUT, 0)); \
    lambda.a_len = 4; \
    CHECK(rm_activity_nrtl_ln_gamma##S(NULL, C(300.0), x, 2, work, 2, out, 2, NULL) == at(RM_ACTIVITY_NULL_POINTER, 0)); \
    CHECK(rm_activity_wilson_ln_gamma##S(&lambda, C(300.0), NULL, 2, work, 2, out, 2, NULL) == at(RM_ACTIVITY_NULL_POINTER, 2)); \
    CHECK(rm_activity_wilson_ln_gamma##S(&lambda, C(300.0), x, 2, work, 2, NULL, 2, NULL) == at(RM_ACTIVITY_NULL_POINTER, 6)); \
    lambda.a = overflow; \
    lambda.b = NULL; \
    lambda.b_len = 0; \
    CHECK(rm_activity_wilson_ln_gamma##S(&lambda, C(300.0), half, 2, work, 2, out, 2, NULL) == RM_ACTIVITY_NO_VALUE); \
}

SMOKE(, double, F64, 1e-12)
SMOKE(_f32, float, F32, 1e-5)

static void details(void)
{
    rm_activity_error_detail d;
    const rm_activity_error_detail zero = {0};
    double out[2] = {0};
    double work[2] = {0};
    const rm_activity_interaction lambda = {.n = 2};
    CHECK(sizeof(rm_activity_error_detail) == 208);
    OFFSET(rm_activity_error_detail, code, 0);
    OFFSET(rm_activity_error_detail, set, 4);
    OFFSET(rm_activity_error_detail, expected, 8);
    OFFSET(rm_activity_error_detail, found, 16);
    OFFSET(rm_activity_error_detail, index, 24);
    OFFSET(rm_activity_error_detail, expected_value, 32);
    OFFSET(rm_activity_error_detail, found_value, 40);
    OFFSET(rm_activity_error_detail, field, 48);
    OFFSET(rm_activity_error_detail, reason, 80);
    CHECK(RM_ACTIVITY_DETAIL_EXPECTED == 1 && RM_ACTIVITY_DETAIL_FOUND == 2);
    CHECK(RM_ACTIVITY_DETAIL_INDEX == 4 && RM_ACTIVITY_DETAIL_EXPECTED_VALUE == 8);
    CHECK(RM_ACTIVITY_DETAIL_FOUND_VALUE == 16);
    CHECK(rm_activity_margules_ln_gamma(NAN, 0.8, 0.3, out, &d) == 257);
    CHECK(d.code == 257 && strcmp(d.field, "a12") == 0);
    CHECK(strcmp(d.reason, "must be finite") == 0 && d.set == 0);
    CHECK(rm_activity_wilson_ln_gamma(&lambda, 300.0, NULL, 2, work, 2, out, 2, &d) == 772);
    CHECK(d.code == 772 && strcmp(d.field, "x") == 0);
    CHECK(strcmp(d.reason, "the pointer is null") == 0);
    memset(&d, 0x5a, sizeof d);
    CHECK(rm_activity_margules_ln_gamma(1.2, 0.8, 0.0, out, &d) == 0);
    CHECK(memcmp((const unsigned char *)&d, (const unsigned char *)&zero, sizeof d) == 0);
}

static void metadata(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "no_value", "not_converged",
        "null_pointer", "panic", "unknown_error"
    };
    int32_t kind;
    size_t length = 0;
    CHECK(rm_activity_unifac_work_len(2, 3, &length, NULL) == 0);
    CHECK(length == 11);
    for (kind = 0; kind <= 6; ++kind) {
        CHECK(rm_activity_error_kind(kind) == kind);
        CHECK(strcmp(rm_activity_error_kind_name(kind), names[kind]) == 0);
    }
    CHECK(rm_activity_error_kind(at(RM_ACTIVITY_NULL_POINTER, 2)) == RM_ACTIVITY_NULL_POINTER);
    CHECK(strcmp(rm_activity_error_kind_name(rm_activity_error_kind(at(RM_ACTIVITY_NULL_POINTER, 2))), "null_pointer") == 0);
    CHECK(strcmp(rm_activity_error_kind_name(99), "unknown") == 0);
    CHECK(rm_activity_version()[0] != '\0');
}

int main(void)
{
    layouts();
    layouts_f32();
    if (failures != 0) {
        printf("%u checks, %u failures\n", checks, failures);
        return 1;
    }
    binary();
    binary_f32();
    models();
    models_f32();
    groups();
    groups_f32();
    errors();
    errors_f32();
    details();
    metadata();
    printf("%u checks, %u failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
