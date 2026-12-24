// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Runtime.InteropServices;

namespace RiceMath.Activity;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>Success.</summary>
    Ok = 0,

    /// <summary>An input value is not valid.</summary>
    InvalidInput = 1,

    /// <summary>A finite result cannot be represented.</summary>
    NoValue = 2,

    /// <summary>The solver did not converge.</summary>
    NotConverged = 3,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 4,

    /// <summary>A native panic was caught.</summary>
    Panic = 5,

    /// <summary>The library reported a kind that this binding does not know.</summary>
    UnknownError = 6,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 7,

    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation = 8,

    /// <summary>The only output, or every output, of an uncertain call is unavailable.</summary>
    Unavailable = 9,
}

/// <summary>The error of a call. It has the error kind and the fields of the error detail of the C library.</summary>
public sealed class ActivityException : Exception
{
    internal ActivityException(ErrorKind kind, int position, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(Describe(kind, position, field, reason))
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The zero-based place of the guilty parameter in the C parameter list, or -1 when none applies.</summary>
    public int Position { get; }

    /// <summary>The name of the guilty field, or an empty text.</summary>
    public string Field { get; }

    /// <summary>The reason text of the library, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>The expected count or size, when the library states one.</summary>
    public ulong? Expected { get; }

    /// <summary>The count or size found, when the library states one.</summary>
    public ulong? Found { get; }

    /// <summary>The index of the guilty element, when the library states one.</summary>
    public ulong? Index { get; }

    /// <summary>The expected value, when the library states one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The value found, when the library states one.</summary>
    public double? FoundValue { get; }

    private static string Describe(ErrorKind kind, int position, string field, string reason)
    {
        var text = kind.ToString();
        if (field.Length > 0)
        {
            text += " (field " + field + ")";
        }

        if (position >= 0)
        {
            text += " at parameter " + position;
        }

        return reason.Length > 0 ? text + ": " + reason : text;
    }
}

internal static unsafe class Errors
{
    internal static void Check(int code, NDetail* detail)
    {
        if (code == 0)
        {
            return;
        }

        var raw = code & 255;
        var kind = raw >= 1 && raw <= 9 ? (ErrorKind)raw : ErrorKind.UnknownError;
        var set = detail->Set;
        throw new ActivityException(
            kind,
            (code >> 8) - 1,
            Text(detail->Field, 32),
            Text(detail->Reason, 128),
            (set & 1) != 0 ? detail->Expected : null,
            (set & 2) != 0 ? detail->Found : null,
            (set & 4) != 0 ? detail->Index : null,
            (set & 8) != 0 ? detail->ExpectedValue : null,
            (set & 16) != 0 ? detail->FoundValue : null);
    }

    private static string Text(byte* start, int size)
    {
        var span = new ReadOnlySpan<byte>(start, size);
        var end = span.IndexOf((byte)0);
        return System.Text.Encoding.UTF8.GetString(end < 0 ? span : span[..end]);
    }
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}
