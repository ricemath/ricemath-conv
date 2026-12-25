using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Conv;

/// <summary>Finds the native library: environment variable, package, then system search.</summary>
internal static class NativeLoader
{
    internal const string Variable = "RICEMATH_CONV_LIB";
    private static readonly object Gate = new();
    private static bool installed;

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_conv_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_conv_capi.dylib" : "libricemath_conv_capi.so";
    }

    /// <summary>The portable runtime identifier of the package folders, for example linux-x64.</summary>
    internal static string PortableRuntimeId()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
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

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Native.Lib)
        {
            return 0;
        }

        string file = FileName();
        string? path = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(path))
        {
            if (NativeLibrary.TryLoad(path, out nint handle))
            {
                return handle;
            }

            throw new DllNotFoundException(
                $"Cannot load the file named by the environment variable {Variable} ({path}); the expected file name is {file}.");
        }

        string rid = PortableRuntimeId();
        foreach (string root in new[] { AppContext.BaseDirectory, Path.GetDirectoryName(assembly.Location) ?? string.Empty })
        {
            string candidate = Path.Combine(root, "runtimes", rid, "native", file);
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out nint packaged))
            {
                return packaged;
            }

            string beside = Path.Combine(root, file);
            if (File.Exists(beside) && NativeLibrary.TryLoad(beside, out nint near))
            {
                return near;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, searchPath, out nint system))
        {
            return system;
        }

        throw new DllNotFoundException(
            $"Cannot find the native library {file}. Set the environment variable {Variable} to the full path of {file}.");
    }
}
