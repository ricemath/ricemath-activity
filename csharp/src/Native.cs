// Copyright (c) 2026 Kevin J. Rice
using System.Runtime.InteropServices;

namespace RiceMath.Activity;

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_activity_capi";

    static Native() => NativeLoader.Install();

    [LibraryImport(Lib)]
    private static partial nint rm_activity_version();

    [LibraryImport(Lib)]
    private static partial nint rm_activity_error_kind_name(int kind);

    internal static string VersionText() => Marshal.PtrToStringUTF8(rm_activity_version()) ?? string.Empty;

    internal static string KindName(int kind) => Marshal.PtrToStringUTF8(rm_activity_error_kind_name(kind)) ?? string.Empty;

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_ln_gamma(double a12, double a21, double x1, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_ln_gamma_f32(float a12, float a21, float x1, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_gibbs_excess(double a12, double a21, double x1, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_gibbs_excess_f32(float a12, float a21, float x1, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_ln_gamma(double a12, double a21, double x1, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_ln_gamma_f32(float a12, float a21, float x1, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_gibbs_excess(double a12, double a21, double x1, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_gibbs_excess_f32(float a12, float a21, float x1, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_ln_gamma(NInteraction<double>* lambda, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_ln_gamma_f32(NInteraction<float>* lambda, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_gibbs_excess(NInteraction<double>* lambda, double t, double* x, nuint xLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_gibbs_excess_f32(NInteraction<float>* lambda, float t, float* x, nuint xLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_ln_gamma(NNrtl<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_ln_gamma_f32(NNrtl<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_gibbs_excess(NNrtl<double>* model, double t, double* x, nuint xLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_gibbs_excess_f32(NNrtl<float>* model, float t, float* x, nuint xLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_ln_gamma(NUniquac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_ln_gamma_f32(NUniquac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_gibbs_excess(NUniquac<double>* model, double t, double* x, nuint xLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_gibbs_excess_f32(NUniquac<float>* model, float t, float* x, nuint xLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_ln_gamma(NRegular<double>* model, double t, double* x, nuint xLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_ln_gamma_f32(NRegular<float>* model, float t, float* x, nuint xLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_gibbs_excess(NRegular<double>* model, double t, double* x, nuint xLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_gibbs_excess_f32(NRegular<float>* model, float t, float* x, nuint xLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_flory_huggins_ln_gamma(NRegular<double>* model, double t, double* x, nuint xLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_flory_huggins_ln_gamma_f32(NRegular<float>* model, float t, float* x, nuint xLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_flory_huggins_gibbs_excess(NRegular<double>* model, double t, double* x, nuint xLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_flory_huggins_gibbs_excess_f32(NRegular<float>* model, float t, float* x, nuint xLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_ln_gamma(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_ln_gamma_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_gibbs_excess(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_gibbs_excess_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_ln_gamma(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_ln_gamma_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_gibbs_excess(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_gibbs_excess_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_work_len(nuint n, nuint g, nuint* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_ln_gamma_dx(double a12, double a21, double x1, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_ln_gamma_dx_f32(float a12, float a21, float x1, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_stability(double a12, double a21, double x1, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_stability_f32(float a12, float a21, float x1, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_ln_gamma_dx(double a12, double a21, double x1, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_ln_gamma_dx_f32(float a12, float a21, float x1, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_stability(double a12, double a21, double x1, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_stability_f32(float a12, float a21, float x1, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_ln_gamma_dn(NNrtl<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_ln_gamma_dn_f32(NNrtl<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_ln_gamma_dn(NRegular<double>* model, double t, double* x, nuint xLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_ln_gamma_dn_f32(NRegular<float>* model, float t, float* x, nuint xLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_flory_huggins_ln_gamma_dn(NRegular<double>* model, double t, double* x, nuint xLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_regular_flory_huggins_ln_gamma_dn_f32(NRegular<float>* model, float t, float* x, nuint xLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_ln_gamma_dn(NUniquac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_ln_gamma_dn_f32(NUniquac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_bubble_pressure(double* psat, nuint psatLen, double* x, nuint xLen, nint lnGamma, double* y, nuint yLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_bubble_pressure_f32(float* psat, nuint psatLen, float* x, nuint xLen, nint lnGamma, float* y, nuint yLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_dew_pressure(double* psat, nuint psatLen, double* y, nuint yLen, nint lnGamma, double* work, nuint workLen, double* x, nuint xLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_dew_pressure_f32(float* psat, nuint psatLen, float* y, nuint yLen, nint lnGamma, float* work, nuint workLen, float* x, nuint xLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_dhll_ln_gamma(double a, double zPlus, double zMinus, double ionicStrength, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_dhll_ln_gamma_f32(float a, float zPlus, float zMinus, float ionicStrength, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_edh_ln_gamma(double a, double ba, double zPlus, double zMinus, double ionicStrength, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_edh_ln_gamma_f32(float a, float ba, float zPlus, float zMinus, float ionicStrength, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_davies_ln_gamma(double a, double zPlus, double zMinus, double ionicStrength, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_davies_ln_gamma_f32(float a, float zPlus, float zMinus, float ionicStrength, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_pitzer_ln_gamma(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_pitzer_ln_gamma_f32(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_pitzer_osmotic_coefficient(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_pitzer_osmotic_coefficient_f32(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_ln_gamma_dt(NInteraction<double>* lambda, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_ln_gamma_dt_f32(NInteraction<float>* lambda, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_excess_enthalpy(NInteraction<double>* lambda, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_excess_enthalpy_f32(NInteraction<float>* lambda, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_ln_gamma_dn(NInteraction<double>* lambda, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_wilson_ln_gamma_dn_f32(NInteraction<float>* lambda, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_ln_gamma_dt(NNrtl<double>* model, double t, double* x, nuint xLen, double* alphaDt, nuint alphaDtLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_ln_gamma_dt_f32(NNrtl<float>* model, float t, float* x, nuint xLen, float* alphaDt, nuint alphaDtLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_excess_enthalpy(NNrtl<double>* model, double t, double* x, nuint xLen, double* alphaDt, nuint alphaDtLen, double* work, nuint workLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_nrtl_excess_enthalpy_f32(NNrtl<float>* model, float t, float* x, nuint xLen, float* alphaDt, nuint alphaDtLen, double* work, nuint workLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_ln_gamma_dt(NUniquac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_ln_gamma_dt_f32(NUniquac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_excess_enthalpy(NUniquac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_uniquac_excess_enthalpy_f32(NUniquac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_ln_gamma_dt(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_ln_gamma_dt_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_excess_enthalpy(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_excess_enthalpy_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_ln_gamma_dn(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_ln_gamma_dn_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_ln_gamma_dt(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_ln_gamma_dt_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_excess_enthalpy(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_excess_enthalpy_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_ln_gamma_dn(NUnifac<double>* model, double t, double* x, nuint xLen, double* work, nuint workLen, double* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dortmund_ln_gamma_dn_f32(NUnifac<float>* model, float t, float* x, nuint xLen, double* work, nuint workLen, float* output, nuint outputLen, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dt_work_len(nuint g, nuint* output, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_unifac_dn_work_len(nuint g, nuint* output, NDetail* detail);
}
