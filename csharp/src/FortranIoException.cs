using System;
using System.Text;

namespace RiceMath.FortranIo;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>The input is not valid.</summary>
    InvalidInput = 1,
    /// <summary>A length is wrong or a buffer is too small.</summary>
    Length = 2,
    /// <summary>A value does not fit its type.</summary>
    Overflow = 3,
    /// <summary>A required pointer is null.</summary>
    NullPointer = 4,
    /// <summary>A bug in the library.</summary>
    Internal = 5,
}

/// <summary>Thrown when the C library rejects an input.</summary>
public sealed class FortranIoException : Exception
{
    /// <summary>Creates the exception.</summary>
    public FortranIoException(ErrorKind kind, string argument, string reason, ulong position)
        : base($"{kind} in '{argument}' at {position}: {reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
        Position = position;
    }

    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The name of the argument that was rejected.</summary>
    public string Argument { get; }

    /// <summary>A short reason in plain words.</summary>
    public string Reason { get; }

    /// <summary>Byte offset in the input; 0 when it does not apply.</summary>
    public ulong Position { get; }

    internal static void Check(int status, in NativeDetail detail)
    {
        if (status == 0)
        {
            return;
        }
        ErrorKind kind = Enum.IsDefined((ErrorKind)status) ? (ErrorKind)status : ErrorKind.Internal;
        throw new FortranIoException(kind, Text(detail.Arg), Text(detail.Reason), detail.Position);
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }
}
