// Copyright (c) 2026 Kevin J. Rice
using System;

namespace RiceMath.Activity;

/// <summary>Activity coefficient models over the C library.</summary>
public static unsafe partial class ActivityApi
{
    /// <summary>The version text of the C library.</summary>
    public static string Version() => Native.VersionText();

    /// <summary>The name of an error kind as the C library spells it.</summary>
    public static string ErrorKindName(ErrorKind kind) => Native.KindName((int)kind);

    /// <summary>The C library function "margules ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] MargulesLnGamma(double a12, double a21, double x1)
    {
        var result = new double[2];
        NDetail detail = default;
        int code;
        fixed (double* o_out = result)
        {
            code = Native.rm_activity_margules_ln_gamma(a12, a21, x1, o_out, &detail);
        }
        Errors.Check(code, &detail);
        return result;
    }

    /// <summary>The C library function "margules ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] MargulesLnGamma(float a12, float a21, float x1)
    {
        var result = new float[2];
        NDetail detail = default;
        int code;
        fixed (float* o_out = result)
        {
            code = Native.rm_activity_margules_ln_gamma_f32(a12, a21, x1, o_out, &detail);
        }
        Errors.Check(code, &detail);
        return result;
    }

    /// <summary>The C library function "margules gibbs excess" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double MargulesGibbsExcess(double a12, double a21, double x1)
    {
        double o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_margules_gibbs_excess(a12, a21, x1, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "margules gibbs excess" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float MargulesGibbsExcess(float a12, float a21, float x1)
    {
        float o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_margules_gibbs_excess_f32(a12, a21, x1, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "van laar ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] VanLaarLnGamma(double a12, double a21, double x1)
    {
        var result = new double[2];
        NDetail detail = default;
        int code;
        fixed (double* o_out = result)
        {
            code = Native.rm_activity_van_laar_ln_gamma(a12, a21, x1, o_out, &detail);
        }
        Errors.Check(code, &detail);
        return result;
    }

    /// <summary>The C library function "van laar ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] VanLaarLnGamma(float a12, float a21, float x1)
    {
        var result = new float[2];
        NDetail detail = default;
        int code;
        fixed (float* o_out = result)
        {
            code = Native.rm_activity_van_laar_ln_gamma_f32(a12, a21, x1, o_out, &detail);
        }
        Errors.Check(code, &detail);
        return result;
    }

    /// <summary>The C library function "van laar gibbs excess" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double VanLaarGibbsExcess(double a12, double a21, double x1)
    {
        double o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_van_laar_gibbs_excess(a12, a21, x1, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "van laar gibbs excess" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float VanLaarGibbsExcess(float a12, float a21, float x1)
    {
        float o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_van_laar_gibbs_excess_f32(a12, a21, x1, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "wilson ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] WilsonLnGamma(Interaction<double> lambda, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        var o_work = new double[Math.Max(1, x.Length)];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_wilson_ln_gamma(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "wilson ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] WilsonLnGamma(Interaction<float> lambda, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        var o_work = new double[Math.Max(1, x.Length)];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_wilson_ln_gamma_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "wilson gibbs excess" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double WilsonGibbsExcess(Interaction<double> lambda, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        fixed (double* p_x = x)
        {
            Errors.Check(Native.rm_activity_wilson_gibbs_excess(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "wilson gibbs excess" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float WilsonGibbsExcess(Interaction<float> lambda, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        fixed (float* p_x = x)
        {
            Errors.Check(Native.rm_activity_wilson_gibbs_excess_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "nrtl ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] NrtlLnGamma(Nrtl<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_nrtl_ln_gamma(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "nrtl ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] NrtlLnGamma(Nrtl<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_nrtl_ln_gamma_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "nrtl gibbs excess" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double NrtlGibbsExcess(Nrtl<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        fixed (double* p_x = x)
        {
            Errors.Check(Native.rm_activity_nrtl_gibbs_excess(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "nrtl gibbs excess" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float NrtlGibbsExcess(Nrtl<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        fixed (float* p_x = x)
        {
            Errors.Check(Native.rm_activity_nrtl_gibbs_excess_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] UniquacLnGamma(Uniquac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length)];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_uniquac_ln_gamma(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] UniquacLnGamma(Uniquac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length)];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_uniquac_ln_gamma_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac gibbs excess" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double UniquacGibbsExcess(Uniquac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        fixed (double* p_x = x)
        {
            Errors.Check(Native.rm_activity_uniquac_gibbs_excess(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac gibbs excess" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float UniquacGibbsExcess(Uniquac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        fixed (float* p_x = x)
        {
            Errors.Check(Native.rm_activity_uniquac_gibbs_excess_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] RegularLnGamma(Regular<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_regular_ln_gamma(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] RegularLnGamma(Regular<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_regular_ln_gamma_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular gibbs excess" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double RegularGibbsExcess(Regular<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        fixed (double* p_x = x)
        {
            Errors.Check(Native.rm_activity_regular_gibbs_excess(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular gibbs excess" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float RegularGibbsExcess(Regular<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        fixed (float* p_x = x)
        {
            Errors.Check(Native.rm_activity_regular_gibbs_excess_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular flory huggins ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] RegularFloryHugginsLnGamma(Regular<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_regular_flory_huggins_ln_gamma(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular flory huggins ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] RegularFloryHugginsLnGamma(Regular<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_regular_flory_huggins_ln_gamma_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular flory huggins gibbs excess" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double RegularFloryHugginsGibbsExcess(Regular<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        fixed (double* p_x = x)
        {
            Errors.Check(Native.rm_activity_regular_flory_huggins_gibbs_excess(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular flory huggins gibbs excess" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float RegularFloryHugginsGibbsExcess(Regular<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        fixed (float* p_x = x)
        {
            Errors.Check(Native.rm_activity_regular_flory_huggins_gibbs_excess_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] UnifacLnGamma(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length + (3 * model.Groups.R.Length))];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_ln_gamma(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] UnifacLnGamma(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length + (3 * model.Groups.R.Length))];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_ln_gamma_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac gibbs excess" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double UnifacGibbsExcess(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length + (3 * model.Groups.R.Length))];
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_unifac_gibbs_excess(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac gibbs excess" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float UnifacGibbsExcess(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length + (3 * model.Groups.R.Length))];
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_unifac_gibbs_excess_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] UnifacDortmundLnGamma(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length + (3 * model.Groups.R.Length))];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_ln_gamma(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] UnifacDortmundLnGamma(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length + (3 * model.Groups.R.Length))];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_ln_gamma_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund gibbs excess" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double UnifacDortmundGibbsExcess(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length + (3 * model.Groups.R.Length))];
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_gibbs_excess(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund gibbs excess" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float UnifacDortmundGibbsExcess(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length + (3 * model.Groups.R.Length))];
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_gibbs_excess_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac work len" (the size of a work buffer). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe nuint UnifacWorkLen(nuint n, nuint g)
    {
        nuint o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_unifac_work_len(n, g, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "margules ln gamma dx" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] MargulesLnGammaDx(double a12, double a21, double x1)
    {
        var result = new double[2];
        NDetail detail = default;
        int code;
        fixed (double* o_out = result)
        {
            code = Native.rm_activity_margules_ln_gamma_dx(a12, a21, x1, o_out, &detail);
        }
        Errors.Check(code, &detail);
        return result;
    }

    /// <summary>The C library function "margules ln gamma dx" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] MargulesLnGammaDx(float a12, float a21, float x1)
    {
        var result = new float[2];
        NDetail detail = default;
        int code;
        fixed (float* o_out = result)
        {
            code = Native.rm_activity_margules_ln_gamma_dx_f32(a12, a21, x1, o_out, &detail);
        }
        Errors.Check(code, &detail);
        return result;
    }

    /// <summary>The C library function "margules stability" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double MargulesStability(double a12, double a21, double x1)
    {
        double o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_margules_stability(a12, a21, x1, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "margules stability" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float MargulesStability(float a12, float a21, float x1)
    {
        float o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_margules_stability_f32(a12, a21, x1, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "van laar ln gamma dx" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] VanLaarLnGammaDx(double a12, double a21, double x1)
    {
        var result = new double[2];
        NDetail detail = default;
        int code;
        fixed (double* o_out = result)
        {
            code = Native.rm_activity_van_laar_ln_gamma_dx(a12, a21, x1, o_out, &detail);
        }
        Errors.Check(code, &detail);
        return result;
    }

    /// <summary>The C library function "van laar ln gamma dx" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] VanLaarLnGammaDx(float a12, float a21, float x1)
    {
        var result = new float[2];
        NDetail detail = default;
        int code;
        fixed (float* o_out = result)
        {
            code = Native.rm_activity_van_laar_ln_gamma_dx_f32(a12, a21, x1, o_out, &detail);
        }
        Errors.Check(code, &detail);
        return result;
    }

    /// <summary>The C library function "van laar stability" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double VanLaarStability(double a12, double a21, double x1)
    {
        double o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_van_laar_stability(a12, a21, x1, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "van laar stability" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float VanLaarStability(float a12, float a21, float x1)
    {
        float o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_van_laar_stability_f32(a12, a21, x1, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "nrtl ln gamma dn" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] NrtlLnGammaDn(Nrtl<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        var o_out = new double[x.Length * x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_nrtl_ln_gamma_dn(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "nrtl ln gamma dn" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] NrtlLnGammaDn(Nrtl<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        var o_out = new float[x.Length * x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_nrtl_ln_gamma_dn_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular ln gamma dn" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] RegularLnGammaDn(Regular<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_out = new double[x.Length * x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_regular_ln_gamma_dn(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular ln gamma dn" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] RegularLnGammaDn(Regular<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_out = new float[x.Length * x.Length];
        NDetail detail = default;
        float d_p_x = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_regular_ln_gamma_dn_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular flory huggins ln gamma dn" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] RegularFloryHugginsLnGammaDn(Regular<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_out = new double[x.Length * x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_regular_flory_huggins_ln_gamma_dn(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "regular flory huggins ln gamma dn" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] RegularFloryHugginsLnGammaDn(Regular<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_out = new float[x.Length * x.Length];
        NDetail detail = default;
        float d_p_x = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_regular_flory_huggins_ln_gamma_dn_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac ln gamma dn" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] UniquacLnGammaDn(Uniquac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length)];
        var o_out = new double[x.Length * x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_uniquac_ln_gamma_dn(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac ln gamma dn" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] UniquacLnGammaDn(Uniquac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, x.Length)];
        var o_out = new float[x.Length * x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_uniquac_ln_gamma_dn_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "bubble pressure" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe PhaseResult<double> BubblePressure(ReadOnlySpan<double> psat, ReadOnlySpan<double> x, ActivityCallback lnGamma)
    {
        var box = new CallbackBox64(lnGamma);
        var o_y = new double[psat.Length];
        double o_out = default;
        NDetail detail = default;
        double d_p_psat = default;
        double d_p_x = default;
        double d_p_o_y = default;
        fixed (double* p_psat = psat)
        fixed (double* p_x = x)
        fixed (double* p_o_y = o_y)
        {
            int code = Native.rm_activity_bubble_pressure((p_psat == null ? &d_p_psat : p_psat), (nuint)psat.Length, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, box.Pointer, (p_o_y == null ? &d_p_o_y : p_o_y), (nuint)o_y.Length, &o_out, &detail);
            box.Rethrow();
            Errors.Check(code, &detail);
        }
        GC.KeepAlive(box);
        return new PhaseResult<double>(o_out, o_y);
    }

    /// <summary>The C library function "bubble pressure" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe PhaseResult<float> BubblePressure(ReadOnlySpan<float> psat, ReadOnlySpan<float> x, ActivityCallbackF32 lnGamma)
    {
        var box = new CallbackBox32(lnGamma);
        var o_y = new float[psat.Length];
        float o_out = default;
        NDetail detail = default;
        float d_p_psat = default;
        float d_p_x = default;
        float d_p_o_y = default;
        fixed (float* p_psat = psat)
        fixed (float* p_x = x)
        fixed (float* p_o_y = o_y)
        {
            int code = Native.rm_activity_bubble_pressure_f32((p_psat == null ? &d_p_psat : p_psat), (nuint)psat.Length, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, box.Pointer, (p_o_y == null ? &d_p_o_y : p_o_y), (nuint)o_y.Length, &o_out, &detail);
            box.Rethrow();
            Errors.Check(code, &detail);
        }
        GC.KeepAlive(box);
        return new PhaseResult<float>(o_out, o_y);
    }

    /// <summary>The C library function "dew pressure" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe PhaseResult<double> DewPressure(ReadOnlySpan<double> psat, ReadOnlySpan<double> y, ActivityCallback lnGamma)
    {
        var box = new CallbackBox64(lnGamma);
        var o_work = new double[Math.Max(1, psat.Length)];
        var o_x = new double[psat.Length];
        double o_out = default;
        NDetail detail = default;
        double d_p_psat = default;
        double d_p_y = default;
        double d_p_o_work = default;
        double d_p_o_x = default;
        fixed (double* p_psat = psat)
        fixed (double* p_y = y)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_x = o_x)
        {
            int code = Native.rm_activity_dew_pressure((p_psat == null ? &d_p_psat : p_psat), (nuint)psat.Length, (p_y == null ? &d_p_y : p_y), (nuint)y.Length, box.Pointer, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_x == null ? &d_p_o_x : p_o_x), (nuint)o_x.Length, &o_out, &detail);
            box.Rethrow();
            Errors.Check(code, &detail);
        }
        GC.KeepAlive(box);
        return new PhaseResult<double>(o_out, o_x);
    }

    /// <summary>The C library function "dew pressure" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe PhaseResult<float> DewPressure(ReadOnlySpan<float> psat, ReadOnlySpan<float> y, ActivityCallbackF32 lnGamma)
    {
        var box = new CallbackBox32(lnGamma);
        var o_work = new float[Math.Max(1, psat.Length)];
        var o_x = new float[psat.Length];
        float o_out = default;
        NDetail detail = default;
        float d_p_psat = default;
        float d_p_y = default;
        float d_p_o_work = default;
        float d_p_o_x = default;
        fixed (float* p_psat = psat)
        fixed (float* p_y = y)
        fixed (float* p_o_work = o_work)
        fixed (float* p_o_x = o_x)
        {
            int code = Native.rm_activity_dew_pressure_f32((p_psat == null ? &d_p_psat : p_psat), (nuint)psat.Length, (p_y == null ? &d_p_y : p_y), (nuint)y.Length, box.Pointer, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_x == null ? &d_p_o_x : p_o_x), (nuint)o_x.Length, &o_out, &detail);
            box.Rethrow();
            Errors.Check(code, &detail);
        }
        GC.KeepAlive(box);
        return new PhaseResult<float>(o_out, o_x);
    }

    /// <summary>The C library function "dhll ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double DhllLnGamma(double a, double zPlus, double zMinus, double ionicStrength)
    {
        double o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_dhll_ln_gamma(a, zPlus, zMinus, ionicStrength, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "dhll ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float DhllLnGamma(float a, float zPlus, float zMinus, float ionicStrength)
    {
        float o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_dhll_ln_gamma_f32(a, zPlus, zMinus, ionicStrength, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "edh ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double EdhLnGamma(double a, double ba, double zPlus, double zMinus, double ionicStrength)
    {
        double o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_edh_ln_gamma(a, ba, zPlus, zMinus, ionicStrength, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "edh ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float EdhLnGamma(float a, float ba, float zPlus, float zMinus, float ionicStrength)
    {
        float o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_edh_ln_gamma_f32(a, ba, zPlus, zMinus, ionicStrength, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "davies ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double DaviesLnGamma(double a, double zPlus, double zMinus, double ionicStrength)
    {
        double o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_davies_ln_gamma(a, zPlus, zMinus, ionicStrength, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "davies ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float DaviesLnGamma(float a, float zPlus, float zMinus, float ionicStrength)
    {
        float o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_davies_ln_gamma_f32(a, zPlus, zMinus, ionicStrength, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "pitzer ln gamma" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double PitzerLnGamma(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality)
    {
        double o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_pitzer_ln_gamma(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "pitzer ln gamma" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float PitzerLnGamma(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality)
    {
        float o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_pitzer_ln_gamma_f32(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "pitzer osmotic coefficient" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double PitzerOsmoticCoefficient(double aPhi, double beta0, double beta1, double cPhi, double alpha, double zM, double zX, double nuM, double nuX, double molality)
    {
        double o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_pitzer_osmotic_coefficient(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "pitzer osmotic coefficient" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float PitzerOsmoticCoefficient(float aPhi, float beta0, float beta1, float cPhi, float alpha, float zM, float zX, float nuM, float nuX, float molality)
    {
        float o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_pitzer_osmotic_coefficient_f32(aPhi, beta0, beta1, cPhi, alpha, zM, zX, nuM, nuX, molality, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "wilson ln gamma dt" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] WilsonLnGammaDt(Interaction<double> lambda, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_wilson_ln_gamma_dt(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "wilson ln gamma dt" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] WilsonLnGammaDt(Interaction<float> lambda, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_wilson_ln_gamma_dt_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "wilson excess enthalpy" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double WilsonExcessEnthalpy(Interaction<double> lambda, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_wilson_excess_enthalpy(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "wilson excess enthalpy" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float WilsonExcessEnthalpy(Interaction<float> lambda, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_wilson_excess_enthalpy_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "wilson ln gamma dn" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] WilsonLnGammaDn(Interaction<double> lambda, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        var o_work = new double[Math.Max(1, x.Length)];
        var o_out = new double[x.Length * x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_wilson_ln_gamma_dn(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "wilson ln gamma dn" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] WilsonLnGammaDn(Interaction<float> lambda, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(lambda, pins);
        var o_work = new double[Math.Max(1, x.Length)];
        var o_out = new float[x.Length * x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_wilson_ln_gamma_dn_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "nrtl ln gamma dt" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] NrtlLnGammaDt(Nrtl<double> model, double t, ReadOnlySpan<double> x, ReadOnlySpan<double> alphaDt)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 4 * x.Length)];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_alphaDt = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_alphaDt = alphaDt)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_nrtl_ln_gamma_dt(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_alphaDt == null ? &d_p_alphaDt : p_alphaDt), (nuint)alphaDt.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "nrtl ln gamma dt" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] NrtlLnGammaDt(Nrtl<float> model, float t, ReadOnlySpan<float> x, ReadOnlySpan<float> alphaDt)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 4 * x.Length)];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        float d_p_alphaDt = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (float* p_alphaDt = alphaDt)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_nrtl_ln_gamma_dt_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_alphaDt == null ? &d_p_alphaDt : p_alphaDt), (nuint)alphaDt.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "nrtl excess enthalpy" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double NrtlExcessEnthalpy(Nrtl<double> model, double t, ReadOnlySpan<double> x, ReadOnlySpan<double> alphaDt)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 4 * x.Length)];
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        double d_p_alphaDt = default;
        double d_p_o_work = default;
        fixed (double* p_x = x)
        fixed (double* p_alphaDt = alphaDt)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_nrtl_excess_enthalpy(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_alphaDt == null ? &d_p_alphaDt : p_alphaDt), (nuint)alphaDt.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "nrtl excess enthalpy" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float NrtlExcessEnthalpy(Nrtl<float> model, float t, ReadOnlySpan<float> x, ReadOnlySpan<float> alphaDt)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 4 * x.Length)];
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        float d_p_alphaDt = default;
        double d_p_o_work = default;
        fixed (float* p_x = x)
        fixed (float* p_alphaDt = alphaDt)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_nrtl_excess_enthalpy_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_alphaDt == null ? &d_p_alphaDt : p_alphaDt), (nuint)alphaDt.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac ln gamma dt" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] UniquacLnGammaDt(Uniquac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_uniquac_ln_gamma_dt(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac ln gamma dt" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] UniquacLnGammaDt(Uniquac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_uniquac_ln_gamma_dt_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac excess enthalpy" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double UniquacExcessEnthalpy(Uniquac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_uniquac_excess_enthalpy(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "uniquac excess enthalpy" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float UniquacExcessEnthalpy(Uniquac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 2 * x.Length)];
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_uniquac_excess_enthalpy_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac ln gamma dt" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] UnifacLnGammaDt(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 7 * model.Groups.R.Length)];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_ln_gamma_dt(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac ln gamma dt" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] UnifacLnGammaDt(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 7 * model.Groups.R.Length)];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_ln_gamma_dt_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac excess enthalpy" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double UnifacExcessEnthalpy(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 7 * model.Groups.R.Length)];
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_unifac_excess_enthalpy(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac excess enthalpy" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float UnifacExcessEnthalpy(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 7 * model.Groups.R.Length)];
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_unifac_excess_enthalpy_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac ln gamma dn" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] UnifacLnGammaDn(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 6 * model.Groups.R.Length)];
        var o_out = new double[x.Length * x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_ln_gamma_dn(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac ln gamma dn" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] UnifacLnGammaDn(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 6 * model.Groups.R.Length)];
        var o_out = new float[x.Length * x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_ln_gamma_dn_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund ln gamma dt" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] UnifacDortmundLnGammaDt(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 7 * model.Groups.R.Length)];
        var o_out = new double[x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_ln_gamma_dt(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund ln gamma dt" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] UnifacDortmundLnGammaDt(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 7 * model.Groups.R.Length)];
        var o_out = new float[x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_ln_gamma_dt_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund excess enthalpy" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double UnifacDortmundExcessEnthalpy(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 7 * model.Groups.R.Length)];
        double o_out = default;
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_excess_enthalpy(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund excess enthalpy" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float UnifacDortmundExcessEnthalpy(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 7 * model.Groups.R.Length)];
        float o_out = default;
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_excess_enthalpy_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, &o_out, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund ln gamma dn" (double precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe double[] UnifacDortmundLnGammaDn(Unifac<double> model, double t, ReadOnlySpan<double> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 6 * model.Groups.R.Length)];
        var o_out = new double[x.Length * x.Length];
        NDetail detail = default;
        double d_p_x = default;
        double d_p_o_work = default;
        double d_p_o_out = default;
        fixed (double* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (double* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_ln_gamma_dn(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dortmund ln gamma dn" (single precision). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe float[] UnifacDortmundLnGammaDn(Unifac<float> model, float t, ReadOnlySpan<float> x)
    {
        using var pins = new Pins();
        var nm = Pins.Make(model, pins);
        var o_work = new double[Math.Max(1, 6 * model.Groups.R.Length)];
        var o_out = new float[x.Length * x.Length];
        NDetail detail = default;
        float d_p_x = default;
        double d_p_o_work = default;
        float d_p_o_out = default;
        fixed (float* p_x = x)
        fixed (double* p_o_work = o_work)
        fixed (float* p_o_out = o_out)
        {
            Errors.Check(Native.rm_activity_unifac_dortmund_ln_gamma_dn_f32(&nm, t, (p_x == null ? &d_p_x : p_x), (nuint)x.Length, (p_o_work == null ? &d_p_o_work : p_o_work), (nuint)o_work.Length, (p_o_out == null ? &d_p_o_out : p_o_out), (nuint)o_out.Length, &detail), &detail);
        }
        return o_out;
    }

    /// <summary>The C library function "unifac dt work len" (the size of a work buffer: 7 * g). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe nuint UnifacDtWorkLen(nuint g)
    {
        nuint o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_unifac_dt_work_len(g, &o_out, &detail), &detail);
        return o_out;
    }

    /// <summary>The C library function "unifac dn work len" (the size of a work buffer: 6 * g). Throws <see cref="ActivityException"/> when the C library reports an error.</summary>
    public static unsafe nuint UnifacDnWorkLen(nuint g)
    {
        nuint o_out = default;
        NDetail detail = default;
        Errors.Check(Native.rm_activity_unifac_dn_work_len(g, &o_out, &detail), &detail);
        return o_out;
    }
}
