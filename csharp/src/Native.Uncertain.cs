// Copyright (c) 2026 Kevin J. Rice
using System.Runtime.InteropServices;

namespace RiceMath.Activity;

internal static unsafe partial class Native
{
    [LibraryImport(Lib)]
    internal static partial nint rm_activity_note_text(int note);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_ln_gamma_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_gibbs_excess_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_ln_gamma_dx_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_margules_stability_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_ln_gamma_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_gibbs_excess_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_ln_gamma_dx_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_van_laar_stability_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_dhll_ln_gamma_propagate(double* value, double* stdDev, double zPlus, double zMinus, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_davies_ln_gamma_propagate(double* value, double* stdDev, double zPlus, double zMinus, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_edh_ln_gamma_propagate(double* value, double* stdDev, double zPlus, double zMinus, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_pitzer_ln_gamma_propagate(double* value, double* stdDev, double zM, double zX, double nuM, double nuX, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_activity_pitzer_osmotic_coefficient_propagate(double* value, double* stdDev, double zM, double zX, double nuM, double nuX, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);
}
