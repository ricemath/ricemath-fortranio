using System;
using System.Runtime.InteropServices;

namespace RiceMath.FortranIo;

/// <summary>The kind of a Fortran value.</summary>
public enum ValueKind
{
    /// <summary>4-byte integer.</summary>
    Int4 = 0,
    /// <summary>8-byte integer.</summary>
    Int8 = 1,
    /// <summary>Single real.</summary>
    Real4 = 2,
    /// <summary>Double real.</summary>
    Real8 = 3,
    /// <summary>Single complex.</summary>
    Complex4 = 4,
    /// <summary>Double complex.</summary>
    Complex8 = 5,
    /// <summary>Logical.</summary>
    Logical = 6,
    /// <summary>Character text.</summary>
    Text = 7,
}

/// <summary>Byte order of record markers.</summary>
public enum Endian
{
    /// <summary>Least significant byte first.</summary>
    Little = 0,
    /// <summary>Most significant byte first.</summary>
    Big = 1,
}

/// <summary>A tagged Fortran value. To read, pass a value of the wanted kind as the start value.
/// For text, the length of <see cref="Text"/> in bytes is the width.</summary>
public readonly record struct FortranValue(ValueKind Kind, long Integer = 0, double Re = 0, double Im = 0, string? Text = null)
{
    /// <summary>A 4-byte integer.</summary>
    public static FortranValue Int4(int value) => new(ValueKind.Int4, value);
    /// <summary>An 8-byte integer.</summary>
    public static FortranValue Int8(long value) => new(ValueKind.Int8, value);
    /// <summary>A single real.</summary>
    public static FortranValue Real4(float value) => new(ValueKind.Real4, Re: value);
    /// <summary>A double real.</summary>
    public static FortranValue Real8(double value) => new(ValueKind.Real8, Re: value);
    /// <summary>A single complex.</summary>
    public static FortranValue Complex4(float re, float im) => new(ValueKind.Complex4, Re: re, Im: im);
    /// <summary>A double complex.</summary>
    public static FortranValue Complex8(double re, double im) => new(ValueKind.Complex8, Re: re, Im: im);
    /// <summary>A logical.</summary>
    public static FortranValue Logical(bool value) => new(ValueKind.Logical, value ? 1 : 0);
    /// <summary>Character text.</summary>
    public static FortranValue Character(string value) => new(ValueKind.Text, Text: value);

    /// <summary>The logical value.</summary>
    public bool AsLogical => Integer != 0;
}

/// <summary>Options of a comparison. The default compares exact numbers.</summary>
public readonly record struct CompareOptions(
    double AbsTol = 0,
    double RelTol = 0,
    int PrintedDigits = 0,
    bool NanEqual = false,
    bool ExactBlanks = false);

/// <summary>The result of a comparison or a replay.</summary>
public readonly record struct CompareReport(bool Equal, string Text);

/// <summary>Digits and decimal exponent of <see cref="FortranIo.DigitsExp"/>.</summary>
public readonly record struct DigitsExpResult(string Digits, int Exponent);

/// <summary>Result of <see cref="FortranIo.ListRead"/>. <c>Defaulted[i]</c> is true when a null item left value i unset.</summary>
public readonly record struct ListReadResult(FortranValue[] Values, bool[] Defaulted);

/// <summary>A parsed FORMAT. Dispose it to free the native handle.</summary>
public sealed class Format : SafeHandle
{
    internal Format(nint handle) : base(0, true) => SetHandle(handle);

    /// <inheritdoc />
    public override bool IsInvalid => handle == 0;

    /// <inheritdoc />
    protected override bool ReleaseHandle()
    {
        Native.FormatFree(handle);
        return true;
    }
}

/// <summary>A reader of unformatted records. Dispose it to free the native handle.</summary>
public sealed class RecordReader : SafeHandle
{
    internal RecordReader(nint handle) : base(0, true) => SetHandle(handle);

    /// <inheritdoc />
    public override bool IsInvalid => handle == 0;

    /// <inheritdoc />
    protected override bool ReleaseHandle()
    {
        Native.RecordsFree(handle);
        return true;
    }
}

/// <summary>A writer of unformatted records. Dispose it to free the native handle.</summary>
public sealed class RecordWriter : SafeHandle
{
    internal RecordWriter(nint handle) : base(0, true) => SetHandle(handle);

    /// <inheritdoc />
    public override bool IsInvalid => handle == 0;

    /// <inheritdoc />
    protected override bool ReleaseHandle()
    {
        Native.WriterFree(handle);
        return true;
    }
}
