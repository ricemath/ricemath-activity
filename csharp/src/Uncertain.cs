// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.InteropServices;

namespace RiceMath.Activity;

/// <summary>A measured number: a value and its standard deviation (in the unit of the value).</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. Zero means an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An exact input: the standard deviation is zero.</summary>
    /// <param name="value">The exact value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Checks the standard deviation: it must be finite and not negative.</summary>
    /// <exception cref="ActivityException">Kind <see cref="ErrorKind.BadStdDev"/>, field std_dev.</exception>
    public void Check()
    {
        if (!(double.IsFinite(StdDev) && StdDev >= 0.0))
        {
            throw new ActivityException(ErrorKind.BadStdDev, -1, "std_dev", "std_dev is negative, infinite or NaN", null, null, null, null, StdDev);
        }
    }
}

/// <summary>One output of an uncertain call: value, standard deviation, the gradient and the warnings.</summary>
public sealed class UncertainResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string reason;

    internal UncertainResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        this.reason = reason;
    }

    /// <summary>False when this output has no valid value and standard deviation (a jump at a seam).</summary>
    public bool IsAvailable => reason.Length == 0;

    /// <summary>The value. Throws <see cref="ActivityException"/> (kind Unavailable) when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw Unavailable();

    /// <summary>The standard deviation of the value. Throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw Unavailable();

    /// <summary>The partial derivative of the value with respect to each real input. Throws when the output is unavailable.</summary>
    public IReadOnlyList<double> Gradient => IsAvailable ? gradient : throw Unavailable();

    /// <summary>The warnings of the call (near_limit). The list is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>The value, the standard deviation and the warnings as text.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return "unavailable: " + reason;
        }

        var text = value.ToString("G6", CultureInfo.InvariantCulture) + " +/- " + stdDev.ToString("G3", CultureInfo.InvariantCulture);
        foreach (var warning in Warnings)
        {
            text += " [" + warning + "]";
        }

        return text;
    }

    private ActivityException Unavailable() =>
        new(ErrorKind.Unavailable, -1, string.Empty, reason, null, null, null, null, null);
}

internal static unsafe class Uncertain
{
    internal static readonly string[] Pos3Names = ["a12", "a21", "x1"];
    internal static readonly string[] DhNames = ["a", "zPlus", "zMinus", "ionicStrength"];
    internal static readonly string[] EdhNames = ["a", "ba", "zPlus", "zMinus", "ionicStrength"];
    internal static readonly string[] PitzerNames = ["aPhi", "beta0", "beta1", "cPhi", "alpha", "zM", "zX", "nuM", "nuX", "molality"];

    internal delegate int Call(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    internal static double[] Pair(params double[] x) => x;

    internal static UncertainResult[] Run(int inputs, int outputs, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, Call call)
    {
        if (value.Length != inputs || stdDev.Length != inputs || (corr.Length != 0 && corr.Length != inputs * inputs))
        {
            throw new ArgumentException("value and stdDev need one number for each real input; corr is empty or inputs x inputs");
        }

        foreach (var s in stdDev)
        {
            new Measured(0.0, s).Check();
        }

        var ov = new double[outputs];
        var os = new double[outputs];
        var nt = new int[outputs];
        var gr = new double[outputs * inputs];
        NDetail detail = default;
        int code;
        fixed (double* pv = value, ps = stdDev, pc = corr, pov = ov, pos = os, pg = gr)
        fixed (int* pn = nt)
        {
            code = call(pv, ps, corr.IsEmpty ? null : pc, pov, pos, pn, pg, &detail);
        }

        Errors.Check(code, &detail);
        var result = new UncertainResult[outputs];
        for (var k = 0; k < outputs; k++)
        {
            var warnings = new List<string>();
            var reason = string.Empty;
            var kind = nt[k] & 255;
            if (kind == 1)
            {
                var position = (nt[k] >> 8) - 1;
                var name = position >= 0 && position < names.Length ? names[position] : "an input";
                warnings.Add("near_limit: " + name + " is within 2 standard deviations of its limit");
            }
            else if (kind == 2)
            {
                reason = Marshal.PtrToStringUTF8(Native.rm_activity_note_text(nt[k])) ?? "unavailable";
            }

            result[k] = new UncertainResult(ov[k], os[k], gr[(k * inputs)..((k + 1) * inputs)], warnings, reason);
        }

        return result;
    }
}
