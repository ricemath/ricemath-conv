using System;
using System.Runtime.InteropServices;

namespace RiceMath.Conv;

/// <summary>A complex scratch element of the f64 methods: real and imaginary part.</summary>
[StructLayout(LayoutKind.Sequential)]
public struct ComplexF64
{
    public double Re;
    public double Im;
}

/// <summary>A complex scratch element of the f32 methods: real and imaginary part.</summary>
[StructLayout(LayoutKind.Sequential)]
public struct ComplexF32
{
    public float Re;
    public float Im;
}

public static unsafe partial class Conv
{
    /// <summary>Returns the version of the native library.</summary>
    public static string Version()
    {
        nint text = Native.Version();
        return Marshal.PtrToStringUTF8(text) ?? string.Empty;
    }

    private static T* P<T>(T* pointer, byte* dummy)
        where T : unmanaged
    {
        return pointer != null ? pointer : (T*)dummy;
    }

    private static nuint ToSize(long value)
    {
        if (value < 0)
        {
            throw new ArgumentOutOfRangeException(nameof(value), "A length or count must not be negative.");
        }

        return (nuint)value;
    }

    private static nuint[] ToSizes(ReadOnlySpan<long> values, int expected = -1)
    {
        if (expected >= 0 && values.Length != expected)
        {
            throw new ArgumentException($"The shape needs {expected} values.", nameof(values));
        }

        nuint[] result = new nuint[values.Length];
        for (int i = 0; i < values.Length; i++)
        {
            result[i] = ToSize(values[i]);
        }

        return result;
    }
}
