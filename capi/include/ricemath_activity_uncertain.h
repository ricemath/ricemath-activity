/* Optional header: numbers with an uncertainty. It includes the plain header, which does not
 * change; a program without uncertainty never sees these names.
 *
 * Read note after every call. note 0: nothing to report. Otherwise note = kind + 256 * (input
 * position + 1), position counted in the parameter list of the plain function (zero-based).
 * kind 1 near_limit: the result is valid, an input is within 2 standard deviations of its
 * limit. kind 2 unavailable: value and std_dev are NaN. A call with a warning, or with some
 * outputs unavailable, returns status 0. rm_activity_note_text(note) gives a static text.
 *
 * New error kinds: 7 bad_std_dev (negative, infinite or NaN), 8 bad_correlation, 9 unavailable
 * (the only output, or every output, is unavailable). An error writes nothing to the outputs.
 *
 * The _propagate form: all real inputs in the arrays (in the order of the plain function),
 * integer-valued inputs (charges, counts) as plain numbers after std_dev; corr is n x n
 * row-major or NULL (independent inputs); out_grad (outputs x inputs, row-major) may be NULL and
 * holds the full partial derivative of every input, also of an exact input.
 */
#ifndef RICEMATH_ACTIVITY_UNCERTAIN_H
#define RICEMATH_ACTIVITY_UNCERTAIN_H
#include "ricemath_activity.h"
#ifdef __cplusplus
extern "C" {
#endif
/* The layout of these types is frozen (size and offsets are tested). Every ricemath library
 * defines the same types; the guard lets two headers share them in one program. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#define RM_ACTIVITY_BAD_STD_DEV 7
#define RM_ACTIVITY_BAD_CORRELATION 8
#define RM_ACTIVITY_UNAVAILABLE 9
#define RM_ACTIVITY_NOTE_NEAR_LIMIT 1
#define RM_ACTIVITY_NOTE_UNAVAILABLE 2
const char *rm_activity_note_text(int32_t note);
/* Uncertain Margules ln gamma. */
int32_t rm_activity_margules_ln_gamma_u(rm_measured a12, rm_measured a21, rm_measured x1, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_margules_ln_gamma_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain Margules ln gamma. */
int32_t rm_activity_margules_ln_gamma_f32_u(rm_measured_f32 a12, rm_measured_f32 a21, rm_measured_f32 x1, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_margules_ln_gamma_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain Margules excess Gibbs energy. */
int32_t rm_activity_margules_gibbs_excess_u(rm_measured a12, rm_measured a21, rm_measured x1, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_margules_gibbs_excess_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain Margules excess Gibbs energy. */
int32_t rm_activity_margules_gibbs_excess_f32_u(rm_measured_f32 a12, rm_measured_f32 a21, rm_measured_f32 x1, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_margules_gibbs_excess_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain Margules ln gamma derivative. */
int32_t rm_activity_margules_ln_gamma_dx_u(rm_measured a12, rm_measured a21, rm_measured x1, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_margules_ln_gamma_dx_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain Margules ln gamma derivative. */
int32_t rm_activity_margules_ln_gamma_dx_f32_u(rm_measured_f32 a12, rm_measured_f32 a21, rm_measured_f32 x1, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_margules_ln_gamma_dx_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain Margules stability. */
int32_t rm_activity_margules_stability_u(rm_measured a12, rm_measured a21, rm_measured x1, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_margules_stability_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain Margules stability. */
int32_t rm_activity_margules_stability_f32_u(rm_measured_f32 a12, rm_measured_f32 a21, rm_measured_f32 x1, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_margules_stability_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain van Laar ln gamma. */
int32_t rm_activity_van_laar_ln_gamma_u(rm_measured a12, rm_measured a21, rm_measured x1, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_van_laar_ln_gamma_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain van Laar ln gamma. */
int32_t rm_activity_van_laar_ln_gamma_f32_u(rm_measured_f32 a12, rm_measured_f32 a21, rm_measured_f32 x1, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_van_laar_ln_gamma_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain van Laar excess Gibbs energy. */
int32_t rm_activity_van_laar_gibbs_excess_u(rm_measured a12, rm_measured a21, rm_measured x1, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_van_laar_gibbs_excess_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain van Laar excess Gibbs energy. */
int32_t rm_activity_van_laar_gibbs_excess_f32_u(rm_measured_f32 a12, rm_measured_f32 a21, rm_measured_f32 x1, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_van_laar_gibbs_excess_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain van Laar ln gamma derivative. */
int32_t rm_activity_van_laar_ln_gamma_dx_u(rm_measured a12, rm_measured a21, rm_measured x1, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_van_laar_ln_gamma_dx_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain van Laar ln gamma derivative. */
int32_t rm_activity_van_laar_ln_gamma_dx_f32_u(rm_measured_f32 a12, rm_measured_f32 a21, rm_measured_f32 x1, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_van_laar_ln_gamma_dx_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain van Laar stability. */
int32_t rm_activity_van_laar_stability_u(rm_measured a12, rm_measured a21, rm_measured x1, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_van_laar_stability_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain van Laar stability. */
int32_t rm_activity_van_laar_stability_f32_u(rm_measured_f32 a12, rm_measured_f32 a21, rm_measured_f32 x1, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_van_laar_stability_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain Debye-Hueckel limiting law ln gamma. */
int32_t rm_activity_dhll_ln_gamma_u(rm_measured a, double z_plus, double z_minus, rm_measured ionic_strength, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_dhll_ln_gamma_propagate(const double *value, const double *std_dev, double z_plus, double z_minus, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain Debye-Hueckel limiting law ln gamma. */
int32_t rm_activity_dhll_ln_gamma_f32_u(rm_measured_f32 a, float z_plus, float z_minus, rm_measured_f32 ionic_strength, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_dhll_ln_gamma_f32_propagate(const float *value, const float *std_dev, float z_plus, float z_minus, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain Davies ln gamma. */
int32_t rm_activity_davies_ln_gamma_u(rm_measured a, double z_plus, double z_minus, rm_measured ionic_strength, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_davies_ln_gamma_propagate(const double *value, const double *std_dev, double z_plus, double z_minus, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain Davies ln gamma. */
int32_t rm_activity_davies_ln_gamma_f32_u(rm_measured_f32 a, float z_plus, float z_minus, rm_measured_f32 ionic_strength, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_davies_ln_gamma_f32_propagate(const float *value, const float *std_dev, float z_plus, float z_minus, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain extended Debye-Hueckel ln gamma. */
int32_t rm_activity_edh_ln_gamma_u(rm_measured a, rm_measured ba, double z_plus, double z_minus, rm_measured ionic_strength, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_edh_ln_gamma_propagate(const double *value, const double *std_dev, double z_plus, double z_minus, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain extended Debye-Hueckel ln gamma. */
int32_t rm_activity_edh_ln_gamma_f32_u(rm_measured_f32 a, rm_measured_f32 ba, float z_plus, float z_minus, rm_measured_f32 ionic_strength, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_edh_ln_gamma_f32_propagate(const float *value, const float *std_dev, float z_plus, float z_minus, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain Pitzer mean ionic ln gamma. */
int32_t rm_activity_pitzer_ln_gamma_u(rm_measured a_phi, rm_measured beta0, rm_measured beta1, rm_measured c_phi, rm_measured alpha, double z_m, double z_x, double nu_m, double nu_x, rm_measured molality, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_pitzer_ln_gamma_propagate(const double *value, const double *std_dev, double z_m, double z_x, double nu_m, double nu_x, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain Pitzer mean ionic ln gamma. */
int32_t rm_activity_pitzer_ln_gamma_f32_u(rm_measured_f32 a_phi, rm_measured_f32 beta0, rm_measured_f32 beta1, rm_measured_f32 c_phi, rm_measured_f32 alpha, float z_m, float z_x, float nu_m, float nu_x, rm_measured_f32 molality, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_pitzer_ln_gamma_f32_propagate(const float *value, const float *std_dev, float z_m, float z_x, float nu_m, float nu_x, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
/* Uncertain Pitzer osmotic coefficient. */
int32_t rm_activity_pitzer_osmotic_coefficient_u(rm_measured a_phi, rm_measured beta0, rm_measured beta1, rm_measured c_phi, rm_measured alpha, double z_m, double z_x, double nu_m, double nu_x, rm_measured molality, rm_measured_out *out, rm_activity_error_detail *detail);
int32_t rm_activity_pitzer_osmotic_coefficient_propagate(const double *value, const double *std_dev, double z_m, double z_x, double nu_m, double nu_x, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_activity_error_detail *detail);
/* Uncertain Pitzer osmotic coefficient. */
int32_t rm_activity_pitzer_osmotic_coefficient_f32_u(rm_measured_f32 a_phi, rm_measured_f32 beta0, rm_measured_f32 beta1, rm_measured_f32 c_phi, rm_measured_f32 alpha, float z_m, float z_x, float nu_m, float nu_x, rm_measured_f32 molality, rm_measured_out_f32 *out, rm_activity_error_detail *detail);
int32_t rm_activity_pitzer_osmotic_coefficient_f32_propagate(const float *value, const float *std_dev, float z_m, float z_x, float nu_m, float nu_x, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_activity_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
