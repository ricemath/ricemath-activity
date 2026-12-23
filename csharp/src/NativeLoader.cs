// Copyright (c) 2026 Kevin J. Rice
using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Activity;

/// <summary>Finds the C library: the file named by RICEMATH_ACTIVITY_LIB, else the library of the package, else the system search.</summary>
public static class NativeLoader
{
    /// <summary>The name of the environment variable that names the library file.</summary>
    public const string VariableName = "RICEMATH_ACTIVITY_LIB";

    private static readonly object Gate = new();
    private static bool installed;

    /// <summary>The file name of the library on this system.</summary>
    /// <returns>The file name.</returns>
    public static string ExpectedFileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_activity_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_activity_capi.dylib" : "libricemath_activity_capi.so";
    }

    internal static void Install()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            installed = true;
            NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
        }
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return 0;
        }

        var file = ExpectedFileName();
        var named = Environment.GetEnvironmentVariable(VariableName);
        if (!string.IsNullOrEmpty(named))
        {
            if (NativeLibrary.TryLoad(named, out var handle))
            {
                return handle;
            }

            throw Missing(file, "the file named by " + VariableName + " cannot be loaded: " + named);
        }

        var rid = RuntimeInformation.RuntimeIdentifier;
        var portable = PortableRuntimeId();
        foreach (var root in new[] { AppContext.BaseDirectory, Path.GetDirectoryName(assembly.Location) ?? string.Empty })
        {
            foreach (var candidate in new[]
            {
                Path.Combine(root, "runtimes", portable, "native", file),
                Path.Combine(root, "runtimes", rid, "native", file),
                Path.Combine(root, file),
            })
            {
                if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out var found))
                {
                    return found;
                }
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, path, out var system))
        {
            return system;
        }

        throw Missing(file, "no library found in the package or on the system search path");
    }

    // The runtime identifier of the package folders, such as linux-x64: the runtime itself may report a distribution identifier.
    private static string PortableRuntimeId()
    {
        var os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        var arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X64 => "x64",
            var other => other.ToString().ToLowerInvariant(),
        };
        return os + "-" + arch;
    }

    private static DllNotFoundException Missing(string file, string why) =>
        new("Cannot load the ricemath activity C library (" + why + "). Set the environment variable "
            + VariableName + " to the full path of the file " + file + ".");
}
