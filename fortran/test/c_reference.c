/* The C results of the functions that have no fixture rows. */
#include "ricemath_activity.h"

void reference_values(double *values, int32_t *codes);
void reference_values_f32(double *values, int32_t *codes);

void reference_values(double *values, int32_t *codes)
{
    static double a[4] = {0, -0.25, 0.5, 0};
    static double b[4] = {0, -100, -200, 0};
    static double alpha[4] = {0, 0.25, 0.25, 0};
    static double r[2] = {2.5, 1}, q[2] = {2, 1.5};
    static double v[2] = {0.0001, 0.0002}, delta[2] = {18000, 16000};
    static double x[2] = {0.25, 0.75};
    rm_activity_interaction tau = {2, a, 4, b, 4, 0, 0, 0, 0};
    rm_activity_nrtl nrtl = {tau, alpha, 4};
    rm_activity_uniquac uniquac = {tau, r, 2, q, 2};
    rm_activity_regular regular = {v, 2, delta, 2};
    double work[64];
    double out[4];
    int k = 0;
    codes[k / 4] = rm_activity_margules_ln_gamma_dx(1.5, 0.5, 0.25, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 2 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_margules_stability(1.5, 0.5, 0.25, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_van_laar_ln_gamma_dx(1.5, 0.5, 0.25, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 2 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_van_laar_stability(1.5, 0.5, 0.25, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_nrtl_ln_gamma_dn(&nrtl, 300, x, 2, work, 64, out, 4, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 4 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_regular_ln_gamma_dn(&regular, 300, x, 2, out, 4, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 4 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_regular_flory_huggins_ln_gamma_dn(&regular, 300, x, 2, out, 4, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 4 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_uniquac_ln_gamma_dn(&uniquac, 300, x, 2, work, 64, out, 4, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 4 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_dhll_ln_gamma(0.5, 1, 2, 0.25, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_edh_ln_gamma(0.5, 1.5, 1, 2, 0.25, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_davies_ln_gamma(0.5, 1, 2, 0.25, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_pitzer_ln_gamma(0.375, 0.125, 0.25, 0.0, 2, 1, 1, 1, 1, 0.5, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_pitzer_osmotic_coefficient(0.375, 0.125, 0.25, 0.0, 2, 1, 1, 1, 1, 0.5, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
}

void reference_values_f32(double *values, int32_t *codes)
{
    static float a[4] = {0, -0.25f, 0.5f, 0};
    static float b[4] = {0, -100, -200, 0};
    static float alpha[4] = {0, 0.25f, 0.25f, 0};
    static float r[2] = {2.5f, 1}, q[2] = {2, 1.5f};
    static float v[2] = {0.0001f, 0.0002f}, delta[2] = {18000, 16000};
    static float x[2] = {0.25f, 0.75f};
    rm_activity_interaction_f32 tau = {2, a, 4, b, 4, 0, 0, 0, 0};
    rm_activity_nrtl_f32 nrtl = {tau, alpha, 4};
    rm_activity_uniquac_f32 uniquac = {tau, r, 2, q, 2};
    rm_activity_regular_f32 regular = {v, 2, delta, 2};
    double work[64];
    float out[4];
    int k = 0;
    codes[k / 4] = rm_activity_margules_ln_gamma_dx_f32(1.5f, 0.5f, 0.25f, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 2 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_margules_stability_f32(1.5f, 0.5f, 0.25f, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_van_laar_ln_gamma_dx_f32(1.5f, 0.5f, 0.25f, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 2 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_van_laar_stability_f32(1.5f, 0.5f, 0.25f, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_nrtl_ln_gamma_dn_f32(&nrtl, 300, x, 2, work, 64, out, 4, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 4 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_regular_ln_gamma_dn_f32(&regular, 300, x, 2, out, 4, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 4 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_regular_flory_huggins_ln_gamma_dn_f32(&regular, 300, x, 2, out, 4, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 4 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_uniquac_ln_gamma_dn_f32(&uniquac, 300, x, 2, work, 64, out, 4, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 4 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_dhll_ln_gamma_f32(0.5f, 1, 2, 0.25f, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_edh_ln_gamma_f32(0.5f, 1.5f, 1, 2, 0.25f, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_davies_ln_gamma_f32(0.5f, 1, 2, 0.25f, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_pitzer_ln_gamma_f32(0.375f, 0.125f, 0.25f, 0.0f, 2, 1, 1, 1, 1, 0.5f, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
    codes[k / 4] = rm_activity_pitzer_osmotic_coefficient_f32(0.375f, 0.125f, 0.25f, 0.0f, 2, 1, 1, 1, 1, 0.5f, out, 0);
    for (int i = 0; i < 4; i++) values[k + i] = i < 1 ? (double)out[i] : 0;
    k += 4;
}
