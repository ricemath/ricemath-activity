// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace RiceMath.Activity.Tests;

/// <summary>Tests of the overloads that take numbers with an uncertainty.</summary>
internal static class UncertainTests
{
    private const double Sd = 0.01;

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static bool Near(double a, double b) => Math.Abs(a - b) <= 1e-9 * Math.Abs(b) + 1e-13;

    // Given plain calls with double and float arguments, when they are compiled and run, then they compile without a cast and give the same bits as the uncertain form.
    internal static void PlainCallsUnchanged()
    {
        double[] d = ActivityApi.MargulesLnGamma(1.3, 0.7, 0.35);
        float[] f = ActivityApi.MargulesLnGamma(1.3f, 0.7f, 0.35f);
        double g = ActivityApi.MargulesGibbsExcess(1.3, 0.7, 0.35);
        float gf = ActivityApi.MargulesGibbsExcess(1.3f, 0.7f, 0.35f);
        double h = ActivityApi.DhllLnGamma(1.17, 1.0, 1.0, 0.3);
        float hf = ActivityApi.DhllLnGamma(1.17f, 1.0f, 1.0f, 0.3f);
        Check(d.Length == 2 && f.Length == 2 && float.IsFinite(gf) && float.IsFinite(hf), "float calls");
        var u = ActivityApi.MargulesLnGamma(Measured.Exact(1.3), Measured.Exact(0.7), Measured.Exact(0.35));
        Check(BitConverter.DoubleToInt64Bits(u[0].Value) == BitConverter.DoubleToInt64Bits(d[0]), "ln gamma value bits");
        Check(BitConverter.DoubleToInt64Bits(u[1].Value) == BitConverter.DoubleToInt64Bits(d[1]), "ln gamma value bits 1");
        Check(u[0].StdDev == 0.0 && u[1].StdDev == 0.0, "exact inputs give std_dev 0");
        var ug = ActivityApi.MargulesGibbsExcess(new Measured(1.3, Sd), new Measured(0.7, Sd), new Measured(0.35, Sd));
        Check(BitConverter.DoubleToInt64Bits(ug.Value) == BitConverter.DoubleToInt64Bits(g), "gibbs value bits");
        var uh = ActivityApi.DhllLnGamma(new Measured(1.17, Sd), 1.0, 1.0, new Measured(0.3, Sd));
        Check(BitConverter.DoubleToInt64Bits(uh.Value) == BitConverter.DoubleToInt64Bits(h), "dhll value bits");
    }

    private static UncertainResult[] Call(string name, double[] pt, double[] ints)
    {
        var m = pt.Select(x => new Measured(x, Sd)).ToArray();
        switch (name)
        {
            case "margules_ln_gamma": return ActivityApi.MargulesLnGamma(m[0], m[1], m[2]);
            case "margules_ln_gamma_dx": return ActivityApi.MargulesLnGammaDx(m[0], m[1], m[2]);
            case "van_laar_ln_gamma": return ActivityApi.VanLaarLnGamma(m[0], m[1], m[2]);
            case "van_laar_ln_gamma_dx": return ActivityApi.VanLaarLnGammaDx(m[0], m[1], m[2]);
            case "margules_gibbs_excess": return [ActivityApi.MargulesGibbsExcess(m[0], m[1], m[2])];
            case "margules_stability": return [ActivityApi.MargulesStability(m[0], m[1], m[2])];
            case "van_laar_gibbs_excess": return [ActivityApi.VanLaarGibbsExcess(m[0], m[1], m[2])];
            case "van_laar_stability": return [ActivityApi.VanLaarStability(m[0], m[1], m[2])];
            case "dhll_ln_gamma": return [ActivityApi.DhllLnGamma(m[0], ints[0], ints[1], m[1])];
            case "davies_ln_gamma": return [ActivityApi.DaviesLnGamma(m[0], ints[0], ints[1], m[1])];
            case "edh_ln_gamma": return [ActivityApi.EdhLnGamma(m[0], m[1], ints[0], ints[1], m[2])];
            case "pitzer_ln_gamma":
                return [ActivityApi.PitzerLnGamma(m[0], m[1], m[2], m[3], m[4], ints[0], ints[1], ints[2], ints[3], m[5])];
            case "pitzer_osmotic_coefficient":
                return [ActivityApi.PitzerOsmoticCoefficient(m[0], m[1], m[2], m[3], m[4], ints[0], ints[1], ints[2], ints[3], m[5])];
            default: throw new InvalidOperationException("unknown function " + name);
        }
    }

    // Given the reference table, when the overloads run, then Value, StdDev and gradient agree with it.
    internal static void Replay(string path)
    {
        var seen = new HashSet<string>();
        foreach (var line in File.ReadAllLines(path).Where(l => !l.StartsWith('#') && l.Length > 0))
        {
            var c = line.Split('\t');
            var k = int.Parse(c[1]);
            var ints = c[2].Length == 0 ? [] : c[2].Split(',').Select(double.Parse).ToArray();
            var pt = c[3].Split(',').Select(double.Parse).ToArray();
            var value = double.Parse(c[4]);
            var grad = c[5].Split(',').Select(double.Parse).ToArray();
            var r = Call(c[0], pt, ints)[k];
            Check(r.IsAvailable && r.Warnings.Count == 0, c[0] + " available without warning");
            Check(Near(r.Value, value), c[0] + " value");
            var variance = 0.0;
            for (var i = 0; i < grad.Length; i++)
            {
                Check(Near(r.Gradient[i], grad[i]), c[0] + " gradient " + i);
                variance += grad[i] * Sd * grad[i] * Sd;
            }

            Check(Near(r.StdDev, Math.Sqrt(variance)), c[0] + " std_dev");
            seen.Add(c[0]);
        }

        Check(seen.Count == 13, "all 13 functions are in the table");
    }

    // Given bad std_dev, shape or a limit, when an overload runs, then the error names std_dev and the warning names the input.
    internal static void Edges()
    {
        foreach (var bad in new[] { -0.1, double.PositiveInfinity, double.NaN })
        {
            var ex = Assert<ActivityException>(() => ActivityApi.MargulesGibbsExcess(new Measured(1.3, bad), Measured.Exact(0.7), Measured.Exact(0.35)));
            Check(ex.Kind == ErrorKind.BadStdDev && ex.Field == "std_dev", "bad std_dev error");
        }

        var near = ActivityApi.MargulesGibbsExcess(Measured.Exact(1.3), Measured.Exact(0.7), new Measured(0.995, 0.005));
        Check(near.Warnings.Count == 1 && near.Warnings[0].Contains("x1", StringComparison.Ordinal), "near_limit names x1");
        Check(near.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");
        var outside = Assert<ActivityException>(() => ActivityApi.MargulesGibbsExcess(Measured.Exact(1.3), Measured.Exact(0.7), new Measured(1.5, 0.01)));
        Check(outside.Kind == ErrorKind.InvalidInput, "nominal outside the range is an error");
        var wrong = Assert<ArgumentException>(() => ActivityApi.MargulesGibbsExcessPropagate([1.3, 0.7], [0.0, 0.0], default));
        Check(wrong.Message.Length > 0, "wrong span length");
        var correlated = ActivityApi.MargulesGibbsExcessPropagate([1.3, 0.7, 0.35], [Sd, Sd, Sd], [1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        var independent = ActivityApi.MargulesGibbsExcessPropagate([1.3, 0.7, 0.35], [Sd, Sd, Sd], default);
        Check(correlated.StdDev > independent.StdDev, "positive correlation raises std_dev");
    }

    /// <summary>The lines of the README example, made by the same calls as the page shows.</summary>
    internal static string[] ExampleLines()
    {
        var plain = ActivityApi.MargulesLnGamma(1.3, 0.7, 0.35);
        var uncertain = ActivityApi.MargulesLnGamma(new Measured(1.3, 0.01), new Measured(0.7, 0.01), new Measured(0.35, 0.01));
        var edge = ActivityApi.MargulesLnGamma(new Measured(1.3, 0.01), new Measured(0.7, 0.01), new Measured(0.995, 0.005));
        return
        [
            "plain: " + plain[0].ToString("G6", System.Globalization.CultureInfo.InvariantCulture),
            "uncertain: " + uncertain[0],
            "near limit: " + edge[0],
        ];
    }

    // Given csharp/README.md, when the gate runs its examples, then the output is equal to the page.
    internal static void ReadmeExample(string readme)
    {
        var page = File.ReadAllText(readme);
        foreach (var line in ExampleLines())
        {
            Check(page.Contains(line, StringComparison.Ordinal), "README lacks the example line: " + line + " (all: " + string.Join(" | ", ExampleLines()) + ")");
        }

        Check(page.Contains("Plain calls do not change.", StringComparison.Ordinal), "README states that plain calls do not change");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T ex)
        {
            return ex;
        }

        throw new InvalidOperationException("no " + typeof(T).Name);
    }
}
