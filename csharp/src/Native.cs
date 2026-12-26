using System;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.FortranIo;

[InlineArray(32)]
internal struct Bytes32
{
    private byte _first;
}

[InlineArray(128)]
internal struct Bytes128
{
    private byte _first;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeDetail
{
    public int Kind;
    public ulong Position;
    public Bytes32 Arg;
    public Bytes128 Reason;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeValue
{
    public int Kind;
    public long I;
    public double Re;
    public double Im;
    public nint Text;
    public nuint TextLen;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeOptions
{
    public double AbsTol;
    public double RelTol;
    public int PrintedDigits;
    public int NanEqual;
    public int ExactBlanks;
}

internal static partial class Native
{
    internal const string Lib = "ricemath_fortranio_capi";
    internal const string EnvVar = "RICEMATH_FORTRANIO_LIB";

    private static readonly object Gate = new();
    private static bool _installed;

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_fortranio_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_fortranio_capi.dylib"
        : "libricemath_fortranio_capi.so";

    /// <summary>Installs the resolver once.</summary>
    internal static void EnsureResolver()
    {
        lock (Gate)
        {
            if (_installed)
            {
                return;
            }
            NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
            _installed = true;
        }
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return 0;
        }
        string? env = Environment.GetEnvironmentVariable(EnvVar);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out nint fromEnv))
            {
                return fromEnv;
            }
            throw new DllNotFoundException($"{EnvVar} is set to '{env}', but that file cannot be loaded. Expected file name: {FileName}.");
        }
        string rid = RuntimeInformation.RuntimeIdentifier;
        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out nint fromPackage))
        {
            return fromPackage;
        }
        if (NativeLibrary.TryLoad(FileName, assembly, path, out nint fromSystem))
        {
            return fromSystem;
        }
        throw new DllNotFoundException($"Cannot find the C library. Set the environment variable {EnvVar} to the full path of {FileName}, or install it where the system finds it.");
    }

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_parse_real_free")]
    internal static partial int ParseRealFree(byte[] text, nuint len, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_parse_real_free_f32")]
    internal static partial int ParseRealFreeF32(byte[] text, nuint len, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_parse_real_field")]
    internal static partial int ParseRealField(byte[] text, nuint len, nuint w, nuint d, int scale, int blanksZero, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_parse_real_field_f32")]
    internal static partial int ParseRealFieldF32(byte[] text, nuint len, nuint w, nuint d, int scale, int blanksZero, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_parse_int_field")]
    internal static partial int ParseIntField(byte[] text, nuint len, nuint w, int blanksZero, out long result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_parse_radix_field")]
    internal static partial int ParseRadixField(byte[] text, nuint len, nuint w, uint radix, int blanksZero, out ulong result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_parse_logical_field")]
    internal static partial int ParseLogicalField(byte[] text, nuint len, nuint w, out int result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_digits_fixed")]
    internal static partial int DigitsFixed(double x, nuint d, [Out] byte[] buffer, nuint cap, out nuint needed, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_digits_exp")]
    internal static partial int DigitsExp(double x, nuint n, [Out] byte[] buffer, nuint cap, out nuint needed, out int exponent, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_expand_tabs")]
    internal static partial int ExpandTabs(byte[] text, nuint len, [Out] byte[] buffer, nuint cap, out nuint needed, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_trim")]
    internal static partial int Trim(byte[] text, nuint len, [Out] byte[] buffer, nuint cap, out nuint needed, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_format_parse")]
    internal static partial int FormatParse(byte[] text, nuint len, out nint handle, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_format_free")]
    internal static partial void FormatFree(nint handle);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_format_read")]
    internal static partial int FormatRead(nint handle, byte[] records, nuint len, [In, Out] NativeValue[] values, nuint n, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_format_write")]
    internal static partial int FormatWrite(nint handle, [In] NativeValue[] values, nuint n, [Out] byte[] buffer, nuint cap, out nuint needed, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_list_read")]
    internal static partial int ListRead(byte[] text, nuint len, int decimalComma, [In, Out] NativeValue[] values, nuint n, [Out] byte[] defaulted, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_list_write")]
    internal static partial int ListWrite([In] NativeValue[] values, nuint n, nuint lineLength, [Out] byte[] buffer, nuint cap, out nuint needed, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_records_new")]
    internal static partial int RecordsNew(byte[] data, nuint len, int marker, int endian, out nint handle, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_records_free")]
    internal static partial void RecordsFree(nint handle);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_records_next")]
    internal static partial int RecordsNext(nint handle, [Out] byte[] buffer, nuint cap, out nuint needed, out int hasRecord, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_writer_new")]
    internal static partial int WriterNew(int marker, int endian, out nint handle, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_writer_free")]
    internal static partial void WriterFree(nint handle);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_writer_write")]
    internal static partial int WriterWrite(nint handle, byte[] data, nuint len, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_writer_bytes")]
    internal static partial int WriterBytes(nint handle, [Out] byte[] buffer, nuint cap, out nuint needed, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_compare_text")]
    internal static partial int CompareText(byte[] a, nuint aLen, byte[] b, nuint bLen, nint options, [Out] byte[] buffer, nuint cap, out nuint needed, out int equal, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_compare_arrays")]
    internal static partial int CompareArrays(ReadOnlySpan<double> a, ReadOnlySpan<double> b, nuint n, nuint[] shape, nuint ndim, nint options, [Out] byte[] buffer, nuint cap, out nuint needed, out int equal, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_compare_arrays_f32")]
    internal static partial int CompareArraysF32(ReadOnlySpan<float> a, ReadOnlySpan<float> b, nuint n, nuint[] shape, nuint ndim, nint options, [Out] byte[] buffer, nuint cap, out nuint needed, out int equal, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fortranio_replay_report")]
    internal static partial int ReplayReport(byte[] cases, nuint len, double absTol, double relTol, [Out] byte[] buffer, nuint cap, out nuint needed, out int equal, ref NativeDetail detail);
}
