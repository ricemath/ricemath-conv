using System;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Conv;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is not valid; <see cref="ConvException.Field"/> names it.</summary>
    InvalidInput = 1,

    /// <summary>The result has no value, for example a length that does not fit in 64 bits.</summary>
    NoValue = 2,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,

    /// <summary>An internal panic was caught inside the C library.</summary>
    Panic = 4,

    /// <summary>An error that this version does not know.</summary>
    UnknownError = 5,
}

/// <summary>Error detail storage of the C library.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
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

/// <summary>Thrown when the C library rejects a call.</summary>
public sealed class ConvException : Exception
{
    private const uint HasExpected = 1;
    private const uint HasFound = 2;
    private const uint HasIndex = 4;
    private const uint HasExpectedValue = 8;
    private const uint HasFoundValue = 16;

    internal ConvException(
        ErrorKind kind,
        int argumentPosition,
        string field,
        string reason,
        ulong? expected,
        ulong? found,
        ulong? index,
        double? expectedValue,
        double? foundValue)
        : base(Format(kind, field, reason))
    {
        Kind = kind;
        ArgumentPosition = argumentPosition;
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

    /// <summary>The one-based position of the argument of the C function; 0 when none.</summary>
    public int ArgumentPosition { get; }

    /// <summary>The name of the input that failed.</summary>
    public string Field { get; }

    /// <summary>A short text that says why the input failed.</summary>
    public string Reason { get; }

    /// <summary>The expected integer, when the C library sets it.</summary>
    public ulong? Expected { get; }

    /// <summary>The integer that was found, when the C library sets it.</summary>
    public ulong? Found { get; }

    /// <summary>The index of the failing sample, when the C library sets it.</summary>
    public ulong? Index { get; }

    /// <summary>The expected floating value, when the C library sets it.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The floating value that was found, when the C library sets it.</summary>
    public double? FoundValue { get; }

    internal static ErrorKind KindOf(int code)
    {
        int low = code & 0xff;
        return low is >= 1 and <= 5 ? (ErrorKind)low : ErrorKind.UnknownError;
    }

    internal static unsafe ConvException From(int code, in NativeDetail detail)
    {
        NativeDetail copy = detail;
        string field = Text(copy.Field, 32);
        string reason = Text(copy.Reason, 128);
        uint set = copy.Set;
        return new ConvException(
            KindOf(code),
            (code >> 8) & 0xffffff,
            field,
            reason,
            (set & HasExpected) != 0 ? copy.Expected : null,
            (set & HasFound) != 0 ? copy.Found : null,
            (set & HasIndex) != 0 ? copy.Index : null,
            (set & HasExpectedValue) != 0 ? copy.ExpectedValue : null,
            (set & HasFoundValue) != 0 ? copy.FoundValue : null);
    }

    private static unsafe string Text(byte* bytes, int size)
    {
        int length = 0;
        while (length < size && bytes[length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(bytes, length);
    }

    private static string Format(ErrorKind kind, string field, string reason)
    {
        return field.Length == 0 ? $"{kind}: {reason}" : $"{kind}: {field}: {reason}";
    }
}
