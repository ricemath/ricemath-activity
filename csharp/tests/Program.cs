// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;

namespace RiceMath.Activity.Tests;

/// <summary>Reads the numbers of one reference call.</summary>
/// <typeparam name="T">double or float.</typeparam>
internal sealed class Cursor<T>(double[] values)
    where T : unmanaged, System.Numerics.IFloatingPointIeee754<T>
{
    private int position;

    internal double Next() => values[position++];

    internal T S() => T.CreateTruncating(Next());

    internal T[] Array()
    {
        var length = (int)Next();
        var result = new T[length];
        for (var i = 0; i < length; i++)
        {
            result[i] = T.CreateTruncating(Next());
        }

        return result;
    }

    internal T[] Rest()
    {
        var result = new T[values.Length - position];
        for (var i = 0; i < result.Length; i++)
        {
            result[i] = T.CreateTruncating(Next());
        }

        return result;
    }

    internal bool Done() => position == values.Length;

    internal Interaction<T> Interaction() => new((int)Next(), Array(), Array(), Array(), Array());

    internal Nrtl<T> Nrtl()
    {
        var tau = Interaction();
        return new Nrtl<T>(tau, Array());
    }

    internal Uniquac<T> Uniquac()
    {
        var r = Array();
        var q = Array();
        return new Uniquac<T>(Interaction(), r, q);
    }

    internal Regular<T> Regular()
    {
        var v = Array();
        return new Regular<T>(v, Array());
    }

    internal Unifac<T> Unifac()
    {
        var n = (int)Next();
        var m = (int)Next();
        var r = Array();
        var q = Array();
        var mainCount = (int)Next();
        var main = new nuint[mainCount];
        for (var i = 0; i < mainCount; i++)
        {
            main[i] = (nuint)Next();
        }

        var groups = new Groups<T>(n, m, r, q, main, Array());
        return new Unifac<T>(groups, Interaction());
    }
}

internal static class Program
{
    private static readonly string[] Names =
    [
        "margulesLnGamma", "margulesGibbsExcess", "vanLaarLnGamma", "vanLaarGibbsExcess",
        "wilsonLnGamma", "wilsonGibbsExcess", "nrtlLnGamma", "nrtlGibbsExcess",
        "uniquacLnGamma", "uniquacGibbsExcess", "regularLnGamma", "regularGibbsExcess",
        "regularFloryHugginsLnGamma", "regularFloryHugginsGibbsExcess", "unifacLnGamma",
        "unifacGibbsExcess", "unifacDortmundLnGamma", "unifacDortmundGibbsExcess",
        "unifacWorkLen", "margulesLnGammaDx", "margulesStability", "vanLaarLnGammaDx",
        "vanLaarStability", "nrtlLnGammaDn", "regularLnGammaDn", "regularFloryHugginsLnGammaDn",
        "uniquacLnGammaDn", "bubblePressure", "dewPressure", "dhllLnGamma", "edhLnGamma",
        "daviesLnGamma", "pitzerLnGamma", "pitzerOsmoticCoefficient",
    ];

    private static readonly string[] NoMethod = ["rm_activity_error_kind"];

    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--loader-child")
        {
            return LoaderChild();
        }

        if (args.Length != 3)
        {
            Console.Error.WriteLine("usage: tests <fixture_results.tsv> <ricemath_activity.h> <csharp/README.md>");
            return 2;
        }

        var tests = new (string Name, Action Run)[]
        {
            ("coverage", () => Coverage(args[1], args[2])),
            ("replay", () => Replay(args[0])),
            ("unifac-derivatives", () => UnifacDerivatives(args[2])),
            ("uncertain-plain", UncertainTests.PlainCallsUnchanged),
            ("uncertain-replay", () => UncertainTests.Replay(Path.Combine(Path.GetDirectoryName(Path.GetFullPath(args[2]))!, "..", "tests", "data", "uncertain_reference.tsv"))),
            ("uncertain-edges", UncertainTests.Edges),
            ("uncertain-readme", () => UncertainTests.ReadmeExample(args[2])),
            ("errors", Errors),
            ("callback", CallbackBehavior),
            ("threads", Threads),
            ("loader", Loader),
        };
        var failed = 0;
        foreach (var (name, run) in tests)
        {
            try
            {
                var watch = Stopwatch.StartNew();
                run();
                Console.WriteLine($"PASS {name} ({watch.ElapsedMilliseconds} ms)");
            }
            catch (Exception ex)
            {
                failed++;
                Console.WriteLine($"FAIL {name}: {ex}");
            }
        }

        Console.WriteLine(failed == 0 ? "C# tests PASS" : $"C# tests FAIL: {failed}");
        return failed == 0 ? 0 : 1;
    }

    private static double[] Numbers(string text) =>
        text == "-" ? [] : text.Split(',').Select(v => double.Parse(v.Replace("inf", "Infinity").Replace("nan", "NaN"), System.Globalization.CultureInfo.InvariantCulture)).ToArray();

    // Given the UNIFAC derivative references, when each function is called, then it agrees at the Rust tolerance and an invalid temperature throws.
    private static void UnifacDerivatives(string readme)
    {
        var root = Path.Combine(Path.GetDirectoryName(Path.GetFullPath(readme))!, "..");
        var cases = new Dictionary<string, Dictionary<string, double[]>>();
        foreach (var line in File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "cases.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("case", StringComparison.Ordinal))
            {
                continue;
            }

            var row = line.Split('\t');
            if (!cases.TryGetValue(row[0], out var fields))
            {
                cases[row[0]] = fields = [];
            }

            fields[row[1]] = Numbers(row[2]);
        }

        var seen = new HashSet<string>();
        foreach (var line in File.ReadAllLines(Path.Combine(root, "tests", "data", "unifac_derivatives.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            var row = line.Split('\t');
            var c = cases[row[1]];
            var wanted = Numbers(row[4]);
            var bound = double.Parse(row[5], System.Globalization.CultureInfo.InvariantCulture) * double.Parse(row[6], System.Globalization.CultureInfo.InvariantCulture);
            var x = Numbers(row[3]);
            var t = double.Parse(row[2], System.Globalization.CultureInfo.InvariantCulture);
            var got = UnifacCall<double>(row[0], c, t, x);
            Check(got.Length == wanted.Length, "length " + line);
            for (var i = 0; i < got.Length; i++)
            {
                Check(Math.Abs(got[i] - wanted[i]) <= bound * 2.220446049250313e-16, line);
            }

            var single = UnifacCall<float>(row[0], c, (float)t, x);
            for (var i = 0; i < single.Length; i++)
            {
                Check(Math.Abs(single[i] - wanted[i]) <= bound * 1.1920928955078125e-7, "f32 " + line);
            }

            Check(Throws(() => UnifacCall<double>(row[0], c, 0.0, x)), "invalid input " + line);
            seen.Add(row[0]);
        }

        Check(seen.Count == 6, "functions seen: " + seen.Count);
    }

    private static bool Throws(Action action)
    {
        try
        {
            action();
        }
        catch (ActivityException)
        {
            return true;
        }

        return false;
    }

    private static double[] UnifacCall<T>(string name, Dictionary<string, double[]> c, T t, double[] x)
        where T : unmanaged, System.Numerics.IFloatingPointIeee754<T>
    {
        T[] V(double[]? values) => (values ?? []).Select(v => T.CreateTruncating(v)).ToArray();
        var m = (int)c["m"][0];
        var groups = new Groups<T>((int)c["n"][0], m, V(c["R"]), V(c["Q"]), c["main"].Select(v => (nuint)v).ToArray(), V(c["nu"]));
        var psi = new Interaction<T>(m, V(c.GetValueOrDefault("a")), V(c.GetValueOrDefault("b")), V(c.GetValueOrDefault("e")), V(c.GetValueOrDefault("f")));
        var model = new Unifac<T>(groups, psi);
        var amounts = V(x);
        if (typeof(T) == typeof(double))
        {
            var d = (Unifac<double>)(object)model;
            var td = (double)(object)t;
            var ad = (double[])(object)amounts;
            return name switch
            {
                "unifac_ln_gamma_dt" => ActivityApi.UnifacLnGammaDt(d, td, ad),
                "unifac_ln_gamma_dn" => ActivityApi.UnifacLnGammaDn(d, td, ad),
                "unifac_excess_enthalpy" => [ActivityApi.UnifacExcessEnthalpy(d, td, ad)],
                "unifac_dortmund_ln_gamma_dt" => ActivityApi.UnifacDortmundLnGammaDt(d, td, ad),
                "unifac_dortmund_ln_gamma_dn" => ActivityApi.UnifacDortmundLnGammaDn(d, td, ad),
                "unifac_dortmund_excess_enthalpy" => [ActivityApi.UnifacDortmundExcessEnthalpy(d, td, ad)],
                _ => throw new InvalidOperationException(name),
            };
        }

        var f = (Unifac<float>)(object)model;
        var tf = (float)(object)t;
        var af = (float[])(object)amounts;
        return (name switch
        {
            "unifac_ln_gamma_dt" => ActivityApi.UnifacLnGammaDt(f, tf, af),
            "unifac_ln_gamma_dn" => ActivityApi.UnifacLnGammaDn(f, tf, af),
            "unifac_excess_enthalpy" => [ActivityApi.UnifacExcessEnthalpy(f, tf, af)],
            "unifac_dortmund_ln_gamma_dt" => ActivityApi.UnifacDortmundLnGammaDt(f, tf, af),
            "unifac_dortmund_ln_gamma_dn" => ActivityApi.UnifacDortmundLnGammaDn(f, tf, af),
            "unifac_dortmund_excess_enthalpy" => [ActivityApi.UnifacDortmundExcessEnthalpy(f, tf, af)],
            _ => throw new InvalidOperationException(name),
        }).Select(v => (double)v).ToArray();
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    // Given each function of the header, when the coverage test runs, then it has a method or a named reason in the README.
    private static void Coverage(string header, string readme)
    {
        var methods = typeof(ActivityApi).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        var page = File.ReadAllText(readme);
        var functions = Regex.Matches(File.ReadAllText(header), @"rm_activity_(\w+)\(")
            .Select(m => m.Groups[1].Value).Distinct().ToList();
        Check(functions.Count > 60, "header functions not found");
        foreach (var f in functions)
        {
            if (f.EndsWith("_ratio", StringComparison.Ordinal) || f.EndsWith("_i64", StringComparison.Ordinal))
            {
                var ending = f.EndsWith("_ratio", StringComparison.Ordinal) ? "ratio" : "i64";
                Check(File.ReadAllText("docs/language-coverage.md").Contains("| csharp | *_" + ending + " |", StringComparison.Ordinal), "no number form omission reason for " + f);
                continue;
            }

            var bare = f.EndsWith("_f32", StringComparison.Ordinal) ? f[..^4] : f;
            var pascal = string.Concat(bare.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
            if (methods.Contains(pascal))
            {
                continue;
            }

            Check(NoMethod.Contains("rm_activity_" + f) && page.Contains("rm_activity_" + f, StringComparison.Ordinal),
                "no method and no named reason for " + f);
        }
    }

    // Given the reference calls, when they are replayed, then each result agrees bit for bit and each error agrees.
    private static void Replay(string path)
    {
        var lines = File.ReadAllLines(path);
        var covered = new HashSet<string>();
        var count = 0;
        foreach (var line in lines)
        {
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                continue;
            }

            var row = line.Split('\t');
            Check(row.Length == 8 && row[0] == "R", "bad reference row");
            var single = row[1] == "f32";
            var number = int.Parse(row[2]);
            var wanted = int.Parse(row[6]);
            var values = Decode(row[4]);
            try
            {
                double[] got;
                if (single)
                {
                    var cursor = new Cursor<float>(values);
                    got = Dispatch.F32(number, cursor);
                    Check(cursor.Done(), "unused input slots");
                }
                else
                {
                    var cursor = new Cursor<double>(values);
                    got = Dispatch.F64(number, cursor);
                    Check(cursor.Done(), "unused input slots");
                }

                var expected = Decode(row[5]);
                Check(wanted == 0 && got.Length == expected.Length, $"{Names[number]} status or shape");
                for (var i = 0; i < got.Length; i++)
                {
                    Check(BitConverter.DoubleToInt64Bits(got[i]) == BitConverter.DoubleToInt64Bits(expected[i]),
                        $"{Names[number]} {row[1]} case {row[3]} index {i}: {got[i]} != {expected[i]}");
                }
            }
            catch (ActivityException ex)
            {
                var field = ex.Field.Length == 0 ? "-" : ex.Field;
                Check((int)ex.Kind == wanted && field == row[7], $"{Names[number]} case {row[3]}: {ex}");
            }

            covered.Add(row[1] + ":" + number);
            count++;
        }

        Check(lines[^1] == "END " + count, "reference count");
        for (var i = 0; i < Names.Length; i++)
        {
            Check(covered.Contains("f64:" + i) && (i >= 29 || covered.Contains("f32:" + i)), "uncovered reference function " + Names[i]);
        }

        Console.WriteLine($"  replay: {count} calls");
    }

    private static double[] Decode(string text) =>
        text == "-" ? [] : text.Split(',').Select(s => BitConverter.Int64BitsToDouble((long)Convert.ToUInt64(s, 16))).ToArray();

    // Given input that the library rejects, when a method is called, then an exception names the kind and fields.
    private static void Errors()
    {
        var ex = Assert<ActivityException>(() => ActivityApi.MargulesLnGamma(1.0, 1.0, 2.0));
        Check(ex.Kind == ErrorKind.InvalidInput, "kind " + ex.Kind);
        Check(ex.Position == 2, "position " + ex.Position);
        Check(ex.Message.Contains("InvalidInput", StringComparison.Ordinal), "message " + ex.Message);
        var single = Assert<ActivityException>(() => ActivityApi.MargulesLnGamma(1.0f, 1.0f, 2.0f));
        Check(single.Kind == ErrorKind.InvalidInput, "f32 kind");
        var shape = Assert<ActivityException>(() => ActivityApi.WilsonLnGamma(
            new Interaction<double>(2, new double[4], new double[4], default, default), 300.0, new double[3]));
        Check(shape.Kind == ErrorKind.InvalidInput, "shape kind " + shape.Kind);
        Check(ActivityApi.ErrorKindName(ErrorKind.InvalidInput).Length > 0, "kind name");
        Check(ActivityApi.Version().Length > 0, "version");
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

    // Given a callback that throws, when a solver calls it, then the same exception comes out of the C# method.
    private static void CallbackBehavior()
    {
        var thrown = Assert<InvalidOperationException>(() =>
            ActivityApi.BubblePressure([1.0, 2.0], [0.5, 0.5], (x, o) => throw new InvalidOperationException("from callback")));
        Check(thrown.Message == "from callback", "callback exception message");
        var ok = ActivityApi.BubblePressure([1.0, 2.0], [0.5, 0.5], (x, o) => o.Clear());
        Check(Math.Abs(ok.Pressure - 1.5) < 1e-12, "ideal bubble pressure " + ok.Pressure);
        var dew = ActivityApi.DewPressure([1.0f, 2.0f], [0.5f, 0.5f], (x, o) => o.Clear());
        Check(Math.Abs(dew.Pressure - (1.0f / 0.75f)) < 1e-5, "ideal dew pressure " + dew.Pressure);
    }

    // Given 4 threads, when each calls the library many times, then every result equals the single thread result.
    private static void Threads()
    {
        var model = new Interaction<double>(2, new double[] { 0, 0.3, 0.2, 0 }, new double[] { 0, 100, 50, 0 }, default, default);
        var x = new double[] { 0.4, 0.6 };
        var want = ActivityApi.WilsonLnGamma(model, 320.0, x);
        var bad = 0;
        var workers = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (var i = 0; i < 2000; i++)
            {
                var got = ActivityApi.WilsonLnGamma(model, 320.0, x);
                if (got[0] != want[0] || got[1] != want[1] || ActivityApi.MargulesGibbsExcess(1.0, 2.0, 0.5) != 0.375)
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        workers.ForEach(w => w.Start());
        workers.ForEach(w => w.Join());
        Check(bad == 0, "thread results differ: " + bad);
    }

    // Given a missing library file, when the first call is made, then the message names the variable and the file.
    private static void Loader()
    {
        var info = new ProcessStartInfo(Environment.ProcessPath ?? "dotnet")
        {
            RedirectStandardOutput = true,
            RedirectStandardError = true,
        };
        info.ArgumentList.Add(typeof(Program).Assembly.Location);
        info.ArgumentList.Add("--loader-child");
        info.Environment[NativeLoader.VariableName] = Path.Combine(Path.GetTempPath(), "no-such-dir", NativeLoader.ExpectedFileName());
        using var process = Process.Start(info) ?? throw new InvalidOperationException("no child");
        var output = process.StandardOutput.ReadToEnd() + process.StandardError.ReadToEnd();
        process.WaitForExit();
        Check(process.ExitCode == 0, "loader child failed: " + output);
    }

    private static int LoaderChild()
    {
        try
        {
            _ = ActivityApi.Version();
            return 1;
        }
        catch (DllNotFoundException ex)
        {
            var named = ex.Message.Contains(NativeLoader.VariableName, StringComparison.Ordinal)
                && ex.Message.Contains(NativeLoader.ExpectedFileName(), StringComparison.Ordinal);
            return named ? 0 : 3;
        }
        catch (TypeInitializationException ex) when (ex.InnerException is DllNotFoundException inner)
        {
            var named = inner.Message.Contains(NativeLoader.VariableName, StringComparison.Ordinal)
                && inner.Message.Contains(NativeLoader.ExpectedFileName(), StringComparison.Ordinal);
            return named ? 0 : 4;
        }
    }
}
