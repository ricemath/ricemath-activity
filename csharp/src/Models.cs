// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Buffers;
using System.Collections.Generic;
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace RiceMath.Activity;

/// <summary>Interaction coefficients. a and e have no unit, b is in K and f is in 1/K.</summary>
/// <typeparam name="T">double or float.</typeparam>
/// <param name="N">The number of components.</param>
/// <param name="A">The a coefficients, row-major.</param>
/// <param name="B">The b coefficients in K.</param>
/// <param name="E">The e coefficients.</param>
/// <param name="F">The f coefficients in 1/K.</param>
public readonly record struct Interaction<T>(int N, ReadOnlyMemory<T> A, ReadOnlyMemory<T> B, ReadOnlyMemory<T> E, ReadOnlyMemory<T> F)
    where T : unmanaged;

/// <summary>The NRTL model.</summary>
/// <typeparam name="T">double or float.</typeparam>
/// <param name="Tau">The interaction coefficients of tau.</param>
/// <param name="Alpha">The non-randomness parameters.</param>
public readonly record struct Nrtl<T>(Interaction<T> Tau, ReadOnlyMemory<T> Alpha)
    where T : unmanaged;

/// <summary>The UNIQUAC model.</summary>
/// <typeparam name="T">double or float.</typeparam>
/// <param name="Tau">The interaction coefficients of tau.</param>
/// <param name="R">The volume parameters.</param>
/// <param name="Q">The surface parameters.</param>
public readonly record struct Uniquac<T>(Interaction<T> Tau, ReadOnlyMemory<T> R, ReadOnlyMemory<T> Q)
    where T : unmanaged;

/// <summary>The regular solution model.</summary>
/// <typeparam name="T">double or float.</typeparam>
/// <param name="V">The molar volumes in m^3/mol.</param>
/// <param name="Delta">The solubility parameters in Pa^(1/2).</param>
public readonly record struct Regular<T>(ReadOnlyMemory<T> V, ReadOnlyMemory<T> Delta)
    where T : unmanaged;

/// <summary>The group description of a UNIFAC model.</summary>
/// <typeparam name="T">double or float.</typeparam>
/// <param name="N">The number of components.</param>
/// <param name="M">The number of main groups.</param>
/// <param name="R">The group volume parameters.</param>
/// <param name="Q">The group surface parameters.</param>
/// <param name="Main">The main group of each subgroup.</param>
/// <param name="Nu">The count of each subgroup in each component.</param>
public readonly record struct Groups<T>(int N, int M, ReadOnlyMemory<T> R, ReadOnlyMemory<T> Q, ReadOnlyMemory<nuint> Main, ReadOnlyMemory<T> Nu)
    where T : unmanaged;

/// <summary>A UNIFAC or Dortmund UNIFAC model.</summary>
/// <typeparam name="T">double or float.</typeparam>
/// <param name="Groups">The groups.</param>
/// <param name="Psi">The group interaction coefficients.</param>
public readonly record struct Unifac<T>(Groups<T> Groups, Interaction<T> Psi)
    where T : unmanaged;

/// <summary>A pressure and the composition of the other phase.</summary>
/// <typeparam name="T">double or float.</typeparam>
/// <param name="Pressure">The pressure in the unit of the saturation pressures.</param>
/// <param name="Fractions">The mole fractions of the other phase.</param>
public readonly record struct PhaseResult<T>(T Pressure, T[] Fractions)
    where T : unmanaged;

/// <summary>A callback that writes the activity logarithms of a composition.</summary>
/// <param name="x">The composition.</param>
/// <param name="lnGamma">The place to write one logarithm for each component.</param>
public delegate void ActivityCallback(ReadOnlySpan<double> x, Span<double> lnGamma);

/// <summary>A single precision callback that writes the activity logarithms of a composition.</summary>
/// <param name="x">The composition.</param>
/// <param name="lnGamma">The place to write one logarithm for each component.</param>
public delegate void ActivityCallbackF32(ReadOnlySpan<float> x, Span<float> lnGamma);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NInteraction<T>
    where T : unmanaged
{
    public nuint N;
    public T* A;
    public nuint ALen;
    public T* B;
    public nuint BLen;
    public T* E;
    public nuint ELen;
    public T* F;
    public nuint FLen;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NNrtl<T>
    where T : unmanaged
{
    public NInteraction<T> Tau;
    public T* Alpha;
    public nuint AlphaLen;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NUniquac<T>
    where T : unmanaged
{
    public NInteraction<T> Tau;
    public T* R;
    public nuint RLen;
    public T* Q;
    public nuint QLen;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NRegular<T>
    where T : unmanaged
{
    public T* V;
    public nuint VLen;
    public T* Delta;
    public nuint DeltaLen;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NGroups<T>
    where T : unmanaged
{
    public nuint N;
    public nuint M;
    public T* R;
    public nuint RLen;
    public T* Q;
    public nuint QLen;
    public nuint* Main;
    public nuint MainLen;
    public T* Nu;
    public nuint NuLen;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NUnifac<T>
    where T : unmanaged
{
    public NGroups<T> Groups;
    public NInteraction<T> Psi;
}

internal sealed unsafe class Pins : IDisposable
{
    private readonly List<MemoryHandle> handles = [];

    internal static NInteraction<T> Make<T>(Interaction<T> m, Pins p)
        where T : unmanaged => new()
        {
            N = (nuint)m.N,
            A = p.Of(m.A),
            ALen = (nuint)m.A.Length,
            B = p.Of(m.B),
            BLen = (nuint)m.B.Length,
            E = p.Of(m.E),
            ELen = (nuint)m.E.Length,
            F = p.Of(m.F),
            FLen = (nuint)m.F.Length,
        };

    internal static NNrtl<T> Make<T>(Nrtl<T> m, Pins p)
        where T : unmanaged => new() { Tau = Make(m.Tau, p), Alpha = p.Of(m.Alpha), AlphaLen = (nuint)m.Alpha.Length };

    internal static NUniquac<T> Make<T>(Uniquac<T> m, Pins p)
        where T : unmanaged => new()
        {
            Tau = Make(m.Tau, p),
            R = p.Of(m.R),
            RLen = (nuint)m.R.Length,
            Q = p.Of(m.Q),
            QLen = (nuint)m.Q.Length,
        };

    internal static NRegular<T> Make<T>(Regular<T> m, Pins p)
        where T : unmanaged => new()
        {
            V = p.Of(m.V),
            VLen = (nuint)m.V.Length,
            Delta = p.Of(m.Delta),
            DeltaLen = (nuint)m.Delta.Length,
        };

    internal static NUnifac<T> Make<T>(Unifac<T> m, Pins p)
        where T : unmanaged
    {
        var g = m.Groups;
        return new()
        {
            Groups = new NGroups<T>
            {
                N = (nuint)g.N,
                M = (nuint)g.M,
                R = p.Of(g.R),
                RLen = (nuint)g.R.Length,
                Q = p.Of(g.Q),
                QLen = (nuint)g.Q.Length,
                Main = p.Of(g.Main),
                MainLen = (nuint)g.Main.Length,
                Nu = p.Of(g.Nu),
                NuLen = (nuint)g.Nu.Length,
            },
            Psi = Make(m.Psi, p),
        };
    }

    public void Dispose()
    {
        foreach (var h in handles)
        {
            h.Dispose();
        }
    }

    private T* Of<T>(ReadOnlyMemory<T> m)
        where T : unmanaged
    {
        if (m.IsEmpty)
        {
            return null;
        }

        var h = m.Pin();
        handles.Add(h);
        return (T*)h.Pointer;
    }
}

internal unsafe delegate double NativeCallbackF64(double* x, nuint n, double* output);

internal unsafe delegate float NativeCallbackF32(float* x, nuint n, float* output);

internal sealed unsafe class CallbackBox64
{
    private readonly ActivityCallback user;
    private readonly NativeCallbackF64 native;
    private ExceptionDispatchInfo? error;

    internal CallbackBox64(ActivityCallback callback)
    {
        user = callback;
        native = Invoke;
        Pointer = Marshal.GetFunctionPointerForDelegate(native);
    }

    internal nint Pointer { get; }

    internal void Rethrow() => error?.Throw();

    private double Invoke(double* x, nuint n, double* output)
    {
        if (error != null)
        {
            return double.NaN;
        }

        try
        {
            user(new ReadOnlySpan<double>(x, (int)n), new Span<double>(output, (int)n));
            return 0;
        }
        catch (Exception ex)
        {
            error = ExceptionDispatchInfo.Capture(ex);
            return double.NaN;
        }
    }
}

internal sealed unsafe class CallbackBox32
{
    private readonly ActivityCallbackF32 user;
    private readonly NativeCallbackF32 native;
    private ExceptionDispatchInfo? error;

    internal CallbackBox32(ActivityCallbackF32 callback)
    {
        user = callback;
        native = Invoke;
        Pointer = Marshal.GetFunctionPointerForDelegate(native);
    }

    internal nint Pointer { get; }

    internal void Rethrow() => error?.Throw();

    private float Invoke(float* x, nuint n, float* output)
    {
        if (error != null)
        {
            return float.NaN;
        }

        try
        {
            user(new ReadOnlySpan<float>(x, (int)n), new Span<float>(output, (int)n));
            return 0;
        }
        catch (Exception ex)
        {
            error = ExceptionDispatchInfo.Capture(ex);
            return float.NaN;
        }
    }
}
