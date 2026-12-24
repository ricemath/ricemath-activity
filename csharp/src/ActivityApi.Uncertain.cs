// Copyright (c) 2026 Kevin J. Rice
using System;

namespace RiceMath.Activity;

public static unsafe partial class ActivityApi
{
    /// <summary>The lower-level form of <c>MargulesLnGamma</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult[] MargulesLnGammaPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(3, 2, Uncertain.Pos3Names, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_margules_ln_gamma_propagate(v, s, c, ov, os, nt, gr, d));

    /// <summary>The uncertain form of <c>MargulesLnGamma</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult[] MargulesLnGamma(Measured a12, Measured a21, Measured x1) =>
        MargulesLnGammaPropagate(Uncertain.Pair(a12.Value, a21.Value, x1.Value), Uncertain.Pair(a12.StdDev, a21.StdDev, x1.StdDev), default);

    /// <summary>The lower-level form of <c>MargulesGibbsExcess</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult MargulesGibbsExcessPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(3, 1, Uncertain.Pos3Names, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_margules_gibbs_excess_propagate(v, s, c, ov, os, nt, gr, d))[0];

    /// <summary>The uncertain form of <c>MargulesGibbsExcess</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult MargulesGibbsExcess(Measured a12, Measured a21, Measured x1) =>
        MargulesGibbsExcessPropagate(Uncertain.Pair(a12.Value, a21.Value, x1.Value), Uncertain.Pair(a12.StdDev, a21.StdDev, x1.StdDev), default);

    /// <summary>The lower-level form of <c>MargulesLnGammaDx</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult[] MargulesLnGammaDxPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(3, 2, Uncertain.Pos3Names, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_margules_ln_gamma_dx_propagate(v, s, c, ov, os, nt, gr, d));

    /// <summary>The uncertain form of <c>MargulesLnGammaDx</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult[] MargulesLnGammaDx(Measured a12, Measured a21, Measured x1) =>
        MargulesLnGammaDxPropagate(Uncertain.Pair(a12.Value, a21.Value, x1.Value), Uncertain.Pair(a12.StdDev, a21.StdDev, x1.StdDev), default);

    /// <summary>The lower-level form of <c>MargulesStability</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult MargulesStabilityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(3, 1, Uncertain.Pos3Names, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_margules_stability_propagate(v, s, c, ov, os, nt, gr, d))[0];

    /// <summary>The uncertain form of <c>MargulesStability</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult MargulesStability(Measured a12, Measured a21, Measured x1) =>
        MargulesStabilityPropagate(Uncertain.Pair(a12.Value, a21.Value, x1.Value), Uncertain.Pair(a12.StdDev, a21.StdDev, x1.StdDev), default);

    /// <summary>The lower-level form of <c>VanLaarLnGamma</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult[] VanLaarLnGammaPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(3, 2, Uncertain.Pos3Names, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_van_laar_ln_gamma_propagate(v, s, c, ov, os, nt, gr, d));

    /// <summary>The uncertain form of <c>VanLaarLnGamma</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult[] VanLaarLnGamma(Measured a12, Measured a21, Measured x1) =>
        VanLaarLnGammaPropagate(Uncertain.Pair(a12.Value, a21.Value, x1.Value), Uncertain.Pair(a12.StdDev, a21.StdDev, x1.StdDev), default);

    /// <summary>The lower-level form of <c>VanLaarGibbsExcess</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult VanLaarGibbsExcessPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(3, 1, Uncertain.Pos3Names, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_van_laar_gibbs_excess_propagate(v, s, c, ov, os, nt, gr, d))[0];

    /// <summary>The uncertain form of <c>VanLaarGibbsExcess</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult VanLaarGibbsExcess(Measured a12, Measured a21, Measured x1) =>
        VanLaarGibbsExcessPropagate(Uncertain.Pair(a12.Value, a21.Value, x1.Value), Uncertain.Pair(a12.StdDev, a21.StdDev, x1.StdDev), default);

    /// <summary>The lower-level form of <c>VanLaarLnGammaDx</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult[] VanLaarLnGammaDxPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(3, 2, Uncertain.Pos3Names, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_van_laar_ln_gamma_dx_propagate(v, s, c, ov, os, nt, gr, d));

    /// <summary>The uncertain form of <c>VanLaarLnGammaDx</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult[] VanLaarLnGammaDx(Measured a12, Measured a21, Measured x1) =>
        VanLaarLnGammaDxPropagate(Uncertain.Pair(a12.Value, a21.Value, x1.Value), Uncertain.Pair(a12.StdDev, a21.StdDev, x1.StdDev), default);

    /// <summary>The lower-level form of <c>VanLaarStability</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult VanLaarStabilityPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(3, 1, Uncertain.Pos3Names, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_van_laar_stability_propagate(v, s, c, ov, os, nt, gr, d))[0];

    /// <summary>The uncertain form of <c>VanLaarStability</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult VanLaarStability(Measured a12, Measured a21, Measured x1) =>
        VanLaarStabilityPropagate(Uncertain.Pair(a12.Value, a21.Value, x1.Value), Uncertain.Pair(a12.StdDev, a21.StdDev, x1.StdDev), default);

    /// <summary>The lower-level form of <c>DhllLnGamma</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult DhllLnGammaPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, double zPlus, double zMinus, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(2, 1, Uncertain.DhNames, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_dhll_ln_gamma_propagate(v, s, zPlus, zMinus, c, ov, os, nt, gr, d))[0];

    /// <summary>The uncertain form of <c>DhllLnGamma</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult DhllLnGamma(Measured a, double zPlus, double zMinus, Measured ionicStrength) =>
        DhllLnGammaPropagate(Uncertain.Pair(a.Value, ionicStrength.Value), Uncertain.Pair(a.StdDev, ionicStrength.StdDev), zPlus, zMinus, default);

    /// <summary>The lower-level form of <c>DaviesLnGamma</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult DaviesLnGammaPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, double zPlus, double zMinus, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(2, 1, Uncertain.DhNames, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_davies_ln_gamma_propagate(v, s, zPlus, zMinus, c, ov, os, nt, gr, d))[0];

    /// <summary>The uncertain form of <c>DaviesLnGamma</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult DaviesLnGamma(Measured a, double zPlus, double zMinus, Measured ionicStrength) =>
        DaviesLnGammaPropagate(Uncertain.Pair(a.Value, ionicStrength.Value), Uncertain.Pair(a.StdDev, ionicStrength.StdDev), zPlus, zMinus, default);

    /// <summary>The lower-level form of <c>EdhLnGamma</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult EdhLnGammaPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, double zPlus, double zMinus, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(3, 1, Uncertain.EdhNames, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_edh_ln_gamma_propagate(v, s, zPlus, zMinus, c, ov, os, nt, gr, d))[0];

    /// <summary>The uncertain form of <c>EdhLnGamma</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult EdhLnGamma(Measured a, Measured ba, double zPlus, double zMinus, Measured ionicStrength) =>
        EdhLnGammaPropagate(Uncertain.Pair(a.Value, ba.Value, ionicStrength.Value), Uncertain.Pair(a.StdDev, ba.StdDev, ionicStrength.StdDev), zPlus, zMinus, default);

    /// <summary>The lower-level form of <c>PitzerLnGamma</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult PitzerLnGammaPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, double zM, double zX, double nuM, double nuX, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(6, 1, Uncertain.PitzerNames, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_pitzer_ln_gamma_propagate(v, s, zM, zX, nuM, nuX, c, ov, os, nt, gr, d))[0];

    /// <summary>The uncertain form of <c>PitzerLnGamma</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult PitzerLnGamma(Measured aPhi, Measured beta0, Measured beta1, Measured cPhi, Measured alpha, double zM, double zX, double nuM, double nuX, Measured molality) =>
        PitzerLnGammaPropagate(Uncertain.Pair(aPhi.Value, beta0.Value, beta1.Value, cPhi.Value, alpha.Value, molality.Value), Uncertain.Pair(aPhi.StdDev, beta0.StdDev, beta1.StdDev, cPhi.StdDev, alpha.StdDev, molality.StdDev), zM, zX, nuM, nuX, default);

    /// <summary>The lower-level form of <c>PitzerOsmoticCoefficient</c>: values and standard deviations of the real inputs in spans, in the order of the plain function, and an optional row-major correlation matrix (empty for independent inputs).</summary>
    public static UncertainResult PitzerOsmoticCoefficientPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, double zM, double zX, double nuM, double nuX, ReadOnlySpan<double> corr = default) =>
        Uncertain.Run(6, 1, Uncertain.PitzerNames, value, stdDev, corr, (v, s, c, ov, os, nt, gr, d) => Native.rm_activity_pitzer_osmotic_coefficient_propagate(v, s, zM, zX, nuM, nuX, c, ov, os, nt, gr, d))[0];

    /// <summary>The uncertain form of <c>PitzerOsmoticCoefficient</c>: one <see cref="Measured"/> for each real input, in the order of the plain function. The value has the same bits as the plain result.</summary>
    public static UncertainResult PitzerOsmoticCoefficient(Measured aPhi, Measured beta0, Measured beta1, Measured cPhi, Measured alpha, double zM, double zX, double nuM, double nuX, Measured molality) =>
        PitzerOsmoticCoefficientPropagate(Uncertain.Pair(aPhi.Value, beta0.Value, beta1.Value, cPhi.Value, alpha.Value, molality.Value), Uncertain.Pair(aPhi.StdDev, beta0.StdDev, beta1.StdDev, cPhi.StdDev, alpha.StdDev, molality.StdDev), zM, zX, nuM, nuX, default);
}
