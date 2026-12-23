// Copyright (c) 2026 Kevin J. Rice
using System;

namespace RiceMath.Activity.Tests;

internal static class Dispatch
{
    private static void Cb64(ReadOnlySpan<double> x, Span<double> o) => o.Fill(double.NaN);

    private static void Cb32(ReadOnlySpan<float> x, Span<float> o) => o.Fill(float.NaN);

    private static double[] Res(double v) => [v];

    private static double[] Res(float v) => [v];

    private static double[] Res(nuint v) => [v];

    private static double[] Res(double[] v) => v;

    private static double[] Res(float[] v) => Array.ConvertAll(v, e => (double)e);

    private static double[] Res(PhaseResult<double> v) => [v.Pressure, .. v.Fractions];

    private static double[] Res(PhaseResult<float> v) => [v.Pressure, .. Array.ConvertAll(v.Fractions, e => (double)e)];

    internal static double[] F64(int number, Cursor<double> c)
    {
        ActivityCallback cb = Cb64;
        return number switch
        {
            0 => Res(ActivityApi.MargulesLnGamma(c.S(), c.S(), c.S())),
            1 => Res(ActivityApi.MargulesGibbsExcess(c.S(), c.S(), c.S())),
            2 => Res(ActivityApi.VanLaarLnGamma(c.S(), c.S(), c.S())),
            3 => Res(ActivityApi.VanLaarGibbsExcess(c.S(), c.S(), c.S())),
            4 => Res(ActivityApi.WilsonLnGamma(c.Interaction(), c.S(), c.Rest())),
            5 => Res(ActivityApi.WilsonGibbsExcess(c.Interaction(), c.S(), c.Rest())),
            6 => Res(ActivityApi.NrtlLnGamma(c.Nrtl(), c.S(), c.Rest())),
            7 => Res(ActivityApi.NrtlGibbsExcess(c.Nrtl(), c.S(), c.Rest())),
            8 => Res(ActivityApi.UniquacLnGamma(c.Uniquac(), c.S(), c.Rest())),
            9 => Res(ActivityApi.UniquacGibbsExcess(c.Uniquac(), c.S(), c.Rest())),
            10 => Res(ActivityApi.RegularLnGamma(c.Regular(), c.S(), c.Rest())),
            11 => Res(ActivityApi.RegularGibbsExcess(c.Regular(), c.S(), c.Rest())),
            12 => Res(ActivityApi.RegularFloryHugginsLnGamma(c.Regular(), c.S(), c.Rest())),
            13 => Res(ActivityApi.RegularFloryHugginsGibbsExcess(c.Regular(), c.S(), c.Rest())),
            14 => Res(ActivityApi.UnifacLnGamma(c.Unifac(), c.S(), c.Rest())),
            15 => Res(ActivityApi.UnifacGibbsExcess(c.Unifac(), c.S(), c.Rest())),
            16 => Res(ActivityApi.UnifacDortmundLnGamma(c.Unifac(), c.S(), c.Rest())),
            17 => Res(ActivityApi.UnifacDortmundGibbsExcess(c.Unifac(), c.S(), c.Rest())),
            18 => Res(ActivityApi.UnifacWorkLen((nuint)c.Next(), (nuint)c.Next())),
            19 => Res(ActivityApi.MargulesLnGammaDx(c.S(), c.S(), c.S())),
            20 => Res(ActivityApi.MargulesStability(c.S(), c.S(), c.S())),
            21 => Res(ActivityApi.VanLaarLnGammaDx(c.S(), c.S(), c.S())),
            22 => Res(ActivityApi.VanLaarStability(c.S(), c.S(), c.S())),
            23 => Res(ActivityApi.NrtlLnGammaDn(c.Nrtl(), c.S(), c.Rest())),
            24 => Res(ActivityApi.RegularLnGammaDn(c.Regular(), c.S(), c.Rest())),
            25 => Res(ActivityApi.RegularFloryHugginsLnGammaDn(c.Regular(), c.S(), c.Rest())),
            26 => Res(ActivityApi.UniquacLnGammaDn(c.Uniquac(), c.S(), c.Rest())),
            27 => Res(ActivityApi.BubblePressure(c.Array(), c.Array(), cb)),
            28 => Res(ActivityApi.DewPressure(c.Array(), c.Array(), cb)),
            29 => Res(ActivityApi.DhllLnGamma(c.S(), c.S(), c.S(), c.S())),
            30 => Res(ActivityApi.EdhLnGamma(c.S(), c.S(), c.S(), c.S(), c.S())),
            31 => Res(ActivityApi.DaviesLnGamma(c.S(), c.S(), c.S(), c.S())),
            32 => Res(ActivityApi.PitzerLnGamma(c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S())),
            33 => Res(ActivityApi.PitzerOsmoticCoefficient(c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S())),
            _ => throw new InvalidOperationException("Unknown function number"),
        };
    }

    internal static double[] F32(int number, Cursor<float> c)
    {
        ActivityCallbackF32 cb = Cb32;
        return number switch
        {
            0 => Res(ActivityApi.MargulesLnGamma(c.S(), c.S(), c.S())),
            1 => Res(ActivityApi.MargulesGibbsExcess(c.S(), c.S(), c.S())),
            2 => Res(ActivityApi.VanLaarLnGamma(c.S(), c.S(), c.S())),
            3 => Res(ActivityApi.VanLaarGibbsExcess(c.S(), c.S(), c.S())),
            4 => Res(ActivityApi.WilsonLnGamma(c.Interaction(), c.S(), c.Rest())),
            5 => Res(ActivityApi.WilsonGibbsExcess(c.Interaction(), c.S(), c.Rest())),
            6 => Res(ActivityApi.NrtlLnGamma(c.Nrtl(), c.S(), c.Rest())),
            7 => Res(ActivityApi.NrtlGibbsExcess(c.Nrtl(), c.S(), c.Rest())),
            8 => Res(ActivityApi.UniquacLnGamma(c.Uniquac(), c.S(), c.Rest())),
            9 => Res(ActivityApi.UniquacGibbsExcess(c.Uniquac(), c.S(), c.Rest())),
            10 => Res(ActivityApi.RegularLnGamma(c.Regular(), c.S(), c.Rest())),
            11 => Res(ActivityApi.RegularGibbsExcess(c.Regular(), c.S(), c.Rest())),
            12 => Res(ActivityApi.RegularFloryHugginsLnGamma(c.Regular(), c.S(), c.Rest())),
            13 => Res(ActivityApi.RegularFloryHugginsGibbsExcess(c.Regular(), c.S(), c.Rest())),
            14 => Res(ActivityApi.UnifacLnGamma(c.Unifac(), c.S(), c.Rest())),
            15 => Res(ActivityApi.UnifacGibbsExcess(c.Unifac(), c.S(), c.Rest())),
            16 => Res(ActivityApi.UnifacDortmundLnGamma(c.Unifac(), c.S(), c.Rest())),
            17 => Res(ActivityApi.UnifacDortmundGibbsExcess(c.Unifac(), c.S(), c.Rest())),
            18 => Res(ActivityApi.UnifacWorkLen((nuint)c.Next(), (nuint)c.Next())),
            19 => Res(ActivityApi.MargulesLnGammaDx(c.S(), c.S(), c.S())),
            20 => Res(ActivityApi.MargulesStability(c.S(), c.S(), c.S())),
            21 => Res(ActivityApi.VanLaarLnGammaDx(c.S(), c.S(), c.S())),
            22 => Res(ActivityApi.VanLaarStability(c.S(), c.S(), c.S())),
            23 => Res(ActivityApi.NrtlLnGammaDn(c.Nrtl(), c.S(), c.Rest())),
            24 => Res(ActivityApi.RegularLnGammaDn(c.Regular(), c.S(), c.Rest())),
            25 => Res(ActivityApi.RegularFloryHugginsLnGammaDn(c.Regular(), c.S(), c.Rest())),
            26 => Res(ActivityApi.UniquacLnGammaDn(c.Uniquac(), c.S(), c.Rest())),
            27 => Res(ActivityApi.BubblePressure(c.Array(), c.Array(), cb)),
            28 => Res(ActivityApi.DewPressure(c.Array(), c.Array(), cb)),
            29 => Res(ActivityApi.DhllLnGamma(c.S(), c.S(), c.S(), c.S())),
            30 => Res(ActivityApi.EdhLnGamma(c.S(), c.S(), c.S(), c.S(), c.S())),
            31 => Res(ActivityApi.DaviesLnGamma(c.S(), c.S(), c.S(), c.S())),
            32 => Res(ActivityApi.PitzerLnGamma(c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S())),
            33 => Res(ActivityApi.PitzerOsmoticCoefficient(c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S(), c.S())),
            _ => throw new InvalidOperationException("Unknown function number"),
        };
    }
}
