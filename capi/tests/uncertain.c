/* C99 test of the uncertain forms. Every expected number comes from the plain call or from
 * the other form, never from a typed value. */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_activity_uncertain.h"
/* A second header with the same guarded types must not clash. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
typedef struct { float value, std_dev; } rm_measured_f32;
#endif

static int fails;
#define CHECK(c) do { if (!(c)) { fprintf(stderr, "FAIL line %d: %s\n", __LINE__, #c); fails++; } } while (0)

static int same_out(const rm_measured_out *a, const rm_measured_out *b, size_t n) {
    size_t k;
    for (k = 0; k < n; k++) {
        if (a[k].value != b[k].value || a[k].std_dev != b[k].std_dev || a[k].note != b[k].note) {
            return 0;
        }
    }
    return 1;
}

int main(void) {
    static const char frozen_size_in[1 - 2 * (sizeof(rm_measured) != 16)] = {0};
    static const char frozen_size_out[1 - 2 * (sizeof(rm_measured_out) != 24)] = {0};
    static const char frozen_off[1 - 2 * (offsetof(rm_measured_out, note) != 16)] = {0};
    static const char frozen_f32[1 - 2 * (sizeof(rm_measured_out_f32) != 12)] = {0};
    rm_activity_error_detail d;
    rm_measured a12 = {1.2, 0.05};
    rm_measured a21 = {0.8, 0.05};
    rm_measured x1 = {0.3, 0.01};
    rm_measured_out out[2];
    double plain[2];
    double v[3];
    double s[3];
    double ov[2];
    double os[2];
    double grad[6];
    double corr[9];
    int32_t on[2];
    int32_t st;
    size_t i;
    (void)frozen_size_in; (void)frozen_size_out; (void)frozen_off; (void)frozen_f32;
    v[0] = a12.value; v[1] = a21.value; v[2] = x1.value;
    s[0] = a12.std_dev; s[1] = a21.std_dev; s[2] = x1.std_dev;

    /* value bits equal the plain result, in both forms */
    CHECK(rm_activity_margules_ln_gamma(v[0], v[1], v[2], plain, &d) == 0);
    CHECK(rm_activity_margules_ln_gamma_u(a12, a21, x1, out, &d) == 0);
    CHECK(*out[0].value == *plain[0]);
    CHECK(*out[1].value == *plain[1]);
    CHECK(out[0].note == 0 && out[0].std_dev > 0.0);
    CHECK(rm_activity_margules_ln_gamma_propagate(v, s, NULL, ov, os, on, grad, &d) == 0);
    CHECK(*ov[0] == *plain[0]);
    CHECK(os[0] == out[0].std_dev && os[1] == out[1].std_dev);
    /* variance = sum g_i^2 s_i^2 for independent inputs */
    {
        double var = 0.0;
        for (i = 0; i < 3; i++) {
            var += grad[i] * grad[i] * s[i] * s[i];
        }
        CHECK(fabs(sqrt(var) - os[0]) <= 1e-12 * os[0]);
    }
    /* an identity matrix gives the same as NULL */
    memset(corr, 0, sizeof corr); corr[0] = corr[4] = corr[8] = 1.0;
    CHECK(rm_activity_margules_ln_gamma_propagate(v, s, corr, ov, os, on, NULL, &d) == 0);
    CHECK(os[0] == out[0].std_dev);
    /* exact inputs give std_dev 0 */
    {
        double z[3] = {0.0, 0.0, 0.0};
        CHECK(rm_activity_margules_ln_gamma_propagate(v, z, NULL, ov, os, on, NULL, &d) == 0);
        CHECK(os[0] == 0.0 && os[1] == 0.0);
    }
    /* near_limit: status 0, valid result, note kind 1 at the input position */
    {
        rm_measured edge = {0.99, 0.02};
        CHECK(rm_activity_margules_gibbs_excess_u(a12, a21, edge, out, &d) == 0);
        CHECK((out[0].note & 255) == RM_ACTIVITY_NOTE_NEAR_LIMIT);
        CHECK((out[0].note >> 8) == 3);
        CHECK(isfinite(out[0].value));
        CHECK(strlen(rm_activity_note_text(out[0].note)) > 0);
    }
    /* errors write nothing to the outputs */
    {
        rm_measured bad = {1.2, -1.0};
        rm_measured outside = {1.5, 0.0};
        rm_measured_out keep[2];
        memset(keep, 0x5a, sizeof keep); memcpy(out, keep, sizeof keep);
        st = rm_activity_margules_ln_gamma_u(bad, a21, x1, out, &d);
        CHECK((st & 255) == RM_ACTIVITY_BAD_STD_DEV && (st >> 8) == 1);
        CHECK(strcmp(d.field, "a12") == 0);
        CHECK(same_out(out, keep, 2));
        bad.value = 1.2; bad.std_dev = (double)NAN;
        st = rm_activity_margules_ln_gamma_u(a12, bad, x1, out, &d);
        CHECK((st & 255) == RM_ACTIVITY_BAD_STD_DEV && (st >> 8) == 2);
        st = rm_activity_margules_ln_gamma_u(a12, a21, outside, out, &d);
        CHECK((st & 255) == RM_ACTIVITY_INVALID_INPUT);
        CHECK(same_out(out, keep, 2));
        /* the plain call says the same */
        CHECK(rm_activity_margules_ln_gamma(1.2, 0.8, 1.5, plain, &d) == st);
    }
    /* NULL pointers */
    st = rm_activity_margules_ln_gamma_u(a12, a21, x1, NULL, &d);
    CHECK((st & 255) == RM_ACTIVITY_NULL_POINTER);
    st = rm_activity_margules_ln_gamma_propagate(NULL, s, NULL, ov, os, on, NULL, &d);
    CHECK((st & 255) == RM_ACTIVITY_NULL_POINTER);
    st = rm_activity_margules_ln_gamma_propagate(v, s, NULL, ov, os, on, NULL, NULL);
    CHECK(st == 0);
    /* electrolyte forms: integer inputs stay plain numbers */
    {
        rm_measured aa = {1.17, 0.01};
        rm_measured ion = {0.3, 0.02};
        double p1;
        CHECK(rm_activity_dhll_ln_gamma(aa.value, 1.0, 1.0, ion.value, &p1, &d) == 0);
        CHECK(rm_activity_dhll_ln_gamma_u(aa, 1.0, 1.0, ion, out, &d) == 0);
        CHECK(*out[0].value == *p1);
        st = rm_activity_dhll_ln_gamma_u(aa, 1.5, 1.0, ion, out, &d);
        CHECK((st & 255) == RM_ACTIVITY_INVALID_INPUT);
    }
    /* f32 forms */
    {
        rm_measured_f32 f1 = {1.2f, 0.05f};
        rm_measured_f32 f2 = {0.8f, 0.05f};
        rm_measured_f32 f3 = {0.3f, 0.01f};
        rm_measured_out_f32 fo[2];
        float pf[2];
        CHECK(rm_activity_margules_ln_gamma_f32(1.2f, 0.8f, 0.3f, pf, &d) == 0);
        CHECK(rm_activity_margules_ln_gamma_f32_u(f1, f2, f3, fo, &d) == 0);
        CHECK(*fo[0].value == *pf[0]);
    }
    if (fails == 0) {
        puts("uncertain C test passed");
    }
    return fails == 0 ? 0 : 1;
}
