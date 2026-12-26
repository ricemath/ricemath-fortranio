using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.FortranIo;

/// <summary>Read and write the text and binary files of Fortran programs.</summary>
public static class FortranIo
{
    private delegate int TextCall(byte[] buffer, nuint cap, out nuint needed, ref NativeDetail detail);

    static FortranIo() => Native.EnsureResolver();

    private static byte[] Utf8(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        byte[] raw = Encoding.UTF8.GetBytes(text);
        return raw.Length == 0 ? new byte[1] : raw;
    }

    private static nuint Len(string text) => (nuint)Encoding.UTF8.GetByteCount(text);

    private static byte[] Bytes(ReadOnlySpan<byte> data) => data.Length == 0 ? new byte[1] : data.ToArray();

    private static string Run(int initial, TextCall call)
    {
        byte[] buffer = new byte[Math.Max(initial, 64)];
        for (int attempt = 0; attempt < 3; attempt++)
        {
            NativeDetail detail = default;
            int status = call(buffer, (nuint)buffer.Length, out nuint needed, ref detail);
            if (status == (int)ErrorKind.Length && needed > (nuint)buffer.Length)
            {
                buffer = new byte[checked((int)needed)];
                continue;
            }
            FortranIoException.Check(status, detail);
            return Encoding.UTF8.GetString(buffer, 0, Array.IndexOf(buffer, (byte)0) is var e and >= 0 ? e : buffer.Length);
        }
        throw new FortranIoException(ErrorKind.Internal, "buffer", "output size kept changing", 0);
    }

    private static byte[] RunBytes(int initial, TextCall call)
    {
        byte[] buffer = new byte[Math.Max(initial, 64)];
        for (int attempt = 0; attempt < 3; attempt++)
        {
            NativeDetail detail = default;
            int status = call(buffer, (nuint)buffer.Length, out nuint needed, ref detail);
            if (status == (int)ErrorKind.Length && needed > (nuint)buffer.Length)
            {
                buffer = new byte[checked((int)needed)];
                continue;
            }
            FortranIoException.Check(status, detail);
            return buffer.AsSpan(0, checked((int)needed)).ToArray();
        }
        throw new FortranIoException(ErrorKind.Internal, "buffer", "output size kept changing", 0);
    }

    // ---- numbers ----

    /// <summary>Reads a real number in list-directed form, such as <c>1.5D-3</c>.</summary>
    public static double ParseRealFree(string text)
    {
        NativeDetail d = default;
        FortranIoException.Check(Native.ParseRealFree(Utf8(text), Len(text), out double r, ref d), d);
        return r;
    }

    /// <summary>Reads a real number in list-directed form, rounded to single precision.</summary>
    public static float ParseRealFreeF32(string text)
    {
        NativeDetail d = default;
        FortranIoException.Check(Native.ParseRealFreeF32(Utf8(text), Len(text), out float r, ref d), d);
        return r;
    }

    /// <summary>Reads an <c>Fw.d</c> field. <paramref name="scale"/> is the P factor.</summary>
    public static double ParseRealField(string text, int w, int d, int scale = 0, bool blanksZero = false)
    {
        NativeDetail det = default;
        FortranIoException.Check(Native.ParseRealField(Utf8(text), Len(text), (nuint)w, (nuint)d, scale, blanksZero ? 1 : 0, out double r, ref det), det);
        return r;
    }

    /// <summary>Reads an <c>Fw.d</c> field in single precision.</summary>
    public static float ParseRealFieldF32(string text, int w, int d, int scale = 0, bool blanksZero = false)
    {
        NativeDetail det = default;
        FortranIoException.Check(Native.ParseRealFieldF32(Utf8(text), Len(text), (nuint)w, (nuint)d, scale, blanksZero ? 1 : 0, out float r, ref det), det);
        return r;
    }

    /// <summary>Reads an <c>Iw</c> field.</summary>
    public static long ParseIntField(string text, int w, bool blanksZero = false)
    {
        NativeDetail det = default;
        FortranIoException.Check(Native.ParseIntField(Utf8(text), Len(text), (nuint)w, blanksZero ? 1 : 0, out long r, ref det), det);
        return r;
    }

    /// <summary>Reads a <c>Bw</c>, <c>Ow</c> or <c>Zw</c> field. <paramref name="radix"/> is 2, 8 or 16.</summary>
    public static ulong ParseRadixField(string text, int w, int radix, bool blanksZero = false)
    {
        NativeDetail det = default;
        FortranIoException.Check(Native.ParseRadixField(Utf8(text), Len(text), (nuint)w, (uint)radix, blanksZero ? 1 : 0, out ulong r, ref det), det);
        return r;
    }

    /// <summary>Reads an <c>Lw</c> field.</summary>
    public static bool ParseLogicalField(string text, int w)
    {
        NativeDetail det = default;
        FortranIoException.Check(Native.ParseLogicalField(Utf8(text), Len(text), (nuint)w, out int r, ref det), det);
        return r != 0;
    }

    /// <summary>Exact digits of <paramref name="x"/> with <paramref name="d"/> places after the point.</summary>
    public static string DigitsFixed(double x, int d) =>
        Run(d + 400, (byte[] b, nuint cap, out nuint needed, ref NativeDetail det) =>
            Native.DigitsFixed(x, (nuint)d, b, cap, out needed, ref det));

    /// <summary><paramref name="n"/> significant digits of <paramref name="x"/> and the decimal exponent.</summary>
    public static DigitsExpResult DigitsExp(double x, int n)
    {
        int exponent = 0;
        string digits = Run(n + 64, (byte[] b, nuint cap, out nuint needed, ref NativeDetail det) =>
            Native.DigitsExp(x, (nuint)n, b, cap, out needed, out exponent, ref det));
        return new DigitsExpResult(digits, exponent);
    }

    /// <summary>Replaces tabs by blanks to the next multiple of 8 columns.</summary>
    public static string ExpandTabs(string text) =>
        Run(text.Length * 8 + 64, (byte[] b, nuint cap, out nuint needed, ref NativeDetail det) =>
            Native.ExpandTabs(Utf8(text), Len(text), b, cap, out needed, ref det));

    /// <summary>Copies the text without the blanks at its end, as Fortran <c>TRIM</c> does.</summary>
    public static string Trim(string text) =>
        Run(text.Length * 4 + 64, (byte[] b, nuint cap, out nuint needed, ref NativeDetail det) =>
            Native.Trim(Utf8(text), Len(text), b, cap, out needed, ref det));

    // ---- values ----

    private static NativeValue[] ToNative(IReadOnlyList<FortranValue> values, List<nint> allocations)
    {
        var result = new NativeValue[values.Count];
        for (int i = 0; i < result.Length; i++)
        {
            FortranValue v = values[i];
            var n = new NativeValue { Kind = (int)v.Kind, I = v.Integer, Re = v.Re, Im = v.Im };
            if (v.Kind == ValueKind.Text)
            {
                byte[] raw = Encoding.UTF8.GetBytes(v.Text ?? string.Empty);
                nint p = Marshal.AllocHGlobal(raw.Length + 1);
                allocations.Add(p);
                Marshal.Copy(raw, 0, p, raw.Length);
                Marshal.WriteByte(p, raw.Length, 0);
                n.Text = p;
                n.TextLen = (nuint)raw.Length;
            }
            result[i] = n;
        }
        return result;
    }

    private static FortranValue[] FromNative(NativeValue[] native)
    {
        var result = new FortranValue[native.Length];
        for (int i = 0; i < result.Length; i++)
        {
            NativeValue n = native[i];
            string? text = null;
            if ((ValueKind)n.Kind == ValueKind.Text)
            {
                var raw = new byte[(int)n.TextLen];
                Marshal.Copy(n.Text, raw, 0, raw.Length);
                int end = Array.IndexOf(raw, (byte)0);
                text = Encoding.UTF8.GetString(raw, 0, end < 0 ? raw.Length : end);
            }
            result[i] = new FortranValue((ValueKind)n.Kind, n.I, n.Re, n.Im, text);
        }
        return result;
    }

    private static void FreeAll(List<nint> allocations)
    {
        foreach (nint p in allocations)
        {
            Marshal.FreeHGlobal(p);
        }
    }

    // ---- FORMAT ----

    /// <summary>Parses a FORMAT text such as <c>(I5,F8.3)</c>.</summary>
    public static Format FormatParse(string text)
    {
        NativeDetail d = default;
        FortranIoException.Check(Native.FormatParse(Utf8(text), Len(text), out nint h, ref d), d);
        return new Format(h);
    }

    /// <summary>Reads values with a FORMAT. <paramref name="records"/> are input records, each ended by a newline.
    /// <paramref name="start"/> gives the kind of each value (and the width of a text).</summary>
    public static FortranValue[] FormatRead(Format format, string records, IReadOnlyList<FortranValue> start)
    {
        ArgumentNullException.ThrowIfNull(format);
        var allocations = new List<nint>();
        try
        {
            NativeValue[] native = ToNative(start, allocations);
            NativeDetail d = default;
            int status = Native.FormatRead(format.DangerousGetHandle(), Utf8(records), Len(records), native, (nuint)native.Length, ref d);
            GC.KeepAlive(format);
            FortranIoException.Check(status, d);
            return FromNative(native);
        }
        finally
        {
            FreeAll(allocations);
        }
    }

    /// <summary>Writes values with a FORMAT. The records are joined, each ended by a newline.</summary>
    public static string FormatWrite(Format format, IReadOnlyList<FortranValue> values)
    {
        ArgumentNullException.ThrowIfNull(format);
        var allocations = new List<nint>();
        try
        {
            NativeValue[] native = ToNative(values, allocations);
            string result = Run(256, (byte[] b, nuint cap, out nuint needed, ref NativeDetail det) =>
                Native.FormatWrite(format.DangerousGetHandle(), native, (nuint)native.Length, b, cap, out needed, ref det));
            GC.KeepAlive(format);
            return result;
        }
        finally
        {
            FreeAll(allocations);
        }
    }

    /// <summary>Reads values from list-directed text. <paramref name="start"/> gives the kind of each value;
    /// a value that a null item leaves unset keeps its start value.</summary>
    public static ListReadResult ListRead(string text, bool decimalComma, IReadOnlyList<FortranValue> start)
    {
        var allocations = new List<nint>();
        try
        {
            NativeValue[] native = ToNative(start, allocations);
            byte[] defaulted = new byte[Math.Max(1, native.Length)];
            NativeDetail d = default;
            int status = Native.ListRead(Utf8(text), Len(text), decimalComma ? 1 : 0, native, (nuint)native.Length, defaulted, ref d);
            FortranIoException.Check(status, d);
            var flags = new bool[native.Length];
            for (int i = 0; i < flags.Length; i++)
            {
                flags[i] = defaulted[i] != 0;
            }
            return new ListReadResult(FromNative(native), flags);
        }
        finally
        {
            FreeAll(allocations);
        }
    }

    /// <summary>Writes values in list-directed form. A <paramref name="lineLength"/> of 0 takes the default.</summary>
    public static string ListWrite(IReadOnlyList<FortranValue> values, int lineLength = 0)
    {
        var allocations = new List<nint>();
        try
        {
            NativeValue[] native = ToNative(values, allocations);
            return Run(256, (byte[] b, nuint cap, out nuint needed, ref NativeDetail det) =>
                Native.ListWrite(native, (nuint)native.Length, (nuint)lineLength, b, cap, out needed, ref det));
        }
        finally
        {
            FreeAll(allocations);
        }
    }

    // ---- unformatted records ----

    /// <summary>Opens a reader on a copy of <paramref name="data"/>. <paramref name="marker"/> is 4 or 8.</summary>
    public static RecordReader RecordsNew(ReadOnlySpan<byte> data, int marker, Endian endian)
    {
        NativeDetail d = default;
        FortranIoException.Check(Native.RecordsNew(Bytes(data), (nuint)data.Length, marker, (int)endian, out nint h, ref d), d);
        return new RecordReader(h);
    }

    /// <summary>Reads the next record, or returns null at the end of the data.</summary>
    public static byte[]? RecordsNext(RecordReader reader)
    {
        ArgumentNullException.ThrowIfNull(reader);
        byte[] buffer = new byte[256];
        for (int attempt = 0; attempt < 3; attempt++)
        {
            NativeDetail d = default;
            int status = Native.RecordsNext(reader.DangerousGetHandle(), buffer, (nuint)buffer.Length, out nuint needed, out int has, ref d);
            GC.KeepAlive(reader);
            if (status == (int)ErrorKind.Length && needed > (nuint)buffer.Length)
            {
                buffer = new byte[checked((int)needed)];
                continue;
            }
            FortranIoException.Check(status, d);
            return has == 0 ? null : buffer.AsSpan(0, checked((int)needed)).ToArray();
        }
        throw new FortranIoException(ErrorKind.Internal, "buffer", "record size kept changing", 0);
    }

    /// <summary>Reads all records of <paramref name="stream"/>.</summary>
    public static List<byte[]> ReadRecords(Stream stream, int marker, Endian endian)
    {
        ArgumentNullException.ThrowIfNull(stream);
        using var copy = new MemoryStream();
        stream.CopyTo(copy);
        using RecordReader reader = RecordsNew(copy.ToArray(), marker, endian);
        var records = new List<byte[]>();
        while (RecordsNext(reader) is { } record)
        {
            records.Add(record);
        }
        return records;
    }

    /// <summary>Reads all records of the file at <paramref name="path"/>.</summary>
    public static List<byte[]> ReadRecords(string path, int marker, Endian endian)
    {
        using FileStream stream = File.OpenRead(path);
        return ReadRecords(stream, marker, endian);
    }

    /// <summary>Opens a writer of unformatted records.</summary>
    public static RecordWriter WriterNew(int marker, Endian endian)
    {
        NativeDetail d = default;
        FortranIoException.Check(Native.WriterNew(marker, (int)endian, out nint h, ref d), d);
        return new RecordWriter(h);
    }

    /// <summary>Appends one record.</summary>
    public static void WriterWrite(RecordWriter writer, ReadOnlySpan<byte> data)
    {
        ArgumentNullException.ThrowIfNull(writer);
        NativeDetail d = default;
        int status = Native.WriterWrite(writer.DangerousGetHandle(), Bytes(data), (nuint)data.Length, ref d);
        GC.KeepAlive(writer);
        FortranIoException.Check(status, d);
    }

    /// <summary>Copies the bytes written so far.</summary>
    public static byte[] WriterBytes(RecordWriter writer)
    {
        ArgumentNullException.ThrowIfNull(writer);
        byte[] result = RunBytes(256, (byte[] b, nuint cap, out nuint needed, ref NativeDetail det) =>
            Native.WriterBytes(writer.DangerousGetHandle(), b, cap, out needed, ref det));
        GC.KeepAlive(writer);
        return result;
    }

    /// <summary>Writes all <paramref name="records"/> to <paramref name="stream"/> as an unformatted file.</summary>
    public static void WriteRecords(Stream stream, IEnumerable<byte[]> records, int marker, Endian endian)
    {
        ArgumentNullException.ThrowIfNull(stream);
        using RecordWriter writer = WriterNew(marker, endian);
        foreach (byte[] record in records)
        {
            WriterWrite(writer, record);
        }
        byte[] bytes = WriterBytes(writer);
        stream.Write(bytes, 0, bytes.Length);
    }

    /// <summary>Writes all <paramref name="records"/> to the file at <paramref name="path"/>.</summary>
    public static void WriteRecords(string path, IEnumerable<byte[]> records, int marker, Endian endian)
    {
        using FileStream stream = File.Create(path);
        WriteRecords(stream, records, marker, endian);
    }

    // ---- compare and replay ----

    private static nint OptionsPointer(CompareOptions? options)
    {
        if (options is null)
        {
            return 0;
        }
        CompareOptions o = options.Value;
        var native = new NativeOptions
        {
            AbsTol = o.AbsTol,
            RelTol = o.RelTol,
            PrintedDigits = o.PrintedDigits,
            NanEqual = o.NanEqual ? 1 : 0,
            ExactBlanks = o.ExactBlanks ? 1 : 0,
        };
        nint p = Marshal.AllocHGlobal(Marshal.SizeOf<NativeOptions>());
        Marshal.StructureToPtr(native, p, false);
        return p;
    }

    private static void FreeOptions(nint p)
    {
        if (p != 0)
        {
            Marshal.FreeHGlobal(p);
        }
    }

    /// <summary>Compares two texts by their numbers. Null options compare exact numbers.</summary>
    public static CompareReport CompareText(string a, string b, CompareOptions? options = null)
    {
        nint opts = OptionsPointer(options);
        try
        {
            int equal = 0;
            string report = Run(256, (byte[] buf, nuint cap, out nuint needed, ref NativeDetail det) =>
                Native.CompareText(Utf8(a), Len(a), Utf8(b), Len(b), opts, buf, cap, out needed, out equal, ref det));
            return new CompareReport(equal != 0, report);
        }
        finally
        {
            FreeOptions(opts);
        }
    }

    /// <summary>Compares the text of two files by their numbers.</summary>
    public static CompareReport CompareFiles(string pathA, string pathB, CompareOptions? options = null) =>
        CompareText(File.ReadAllText(pathA), File.ReadAllText(pathB), options);

    /// <summary>Compares two arrays of doubles of the given shape (column-major).</summary>
    public static CompareReport CompareArrays(ReadOnlySpan<double> a, ReadOnlySpan<double> b, ReadOnlySpan<int> shape, CompareOptions? options = null)
    {
        nuint[] dims = ToDims(shape);
        nint opts = OptionsPointer(options);
        try
        {
            int equal = 0;
            double[] aa = a.ToArray();
            double[] bb = b.ToArray();
            string report = Run(256, (byte[] buf, nuint cap, out nuint needed, ref NativeDetail det) =>
                Native.CompareArrays(aa, bb, (nuint)aa.Length, dims, (nuint)dims.Length, opts, buf, cap, out needed, out equal, ref det));
            return new CompareReport(equal != 0, report);
        }
        finally
        {
            FreeOptions(opts);
        }
    }

    /// <summary>Compares two arrays of floats of the given shape (column-major).</summary>
    public static CompareReport CompareArrays(ReadOnlySpan<float> a, ReadOnlySpan<float> b, ReadOnlySpan<int> shape, CompareOptions? options = null)
    {
        nuint[] dims = ToDims(shape);
        nint opts = OptionsPointer(options);
        try
        {
            int equal = 0;
            float[] aa = a.ToArray();
            float[] bb = b.ToArray();
            string report = Run(256, (byte[] buf, nuint cap, out nuint needed, ref NativeDetail det) =>
                Native.CompareArraysF32(aa, bb, (nuint)aa.Length, dims, (nuint)dims.Length, opts, buf, cap, out needed, out equal, ref det));
            return new CompareReport(equal != 0, report);
        }
        finally
        {
            FreeOptions(opts);
        }
    }

    private static nuint[] ToDims(ReadOnlySpan<int> shape)
    {
        nuint[] dims = new nuint[Math.Max(1, shape.Length)];
        for (int i = 0; i < shape.Length; i++)
        {
            dims[i] = (nuint)shape[i];
        }
        return dims;
    }

    /// <summary>Replays recorded calls against their recorded outputs and returns the report.</summary>
    public static CompareReport ReplayReport(ReadOnlySpan<byte> cases, double absTol, double relTol)
    {
        byte[] raw = Bytes(cases);
        int length = cases.Length;
        int equal = 0;
        string report = Run(256, (byte[] buf, nuint cap, out nuint needed, ref NativeDetail det) =>
            Native.ReplayReport(raw, (nuint)length, absTol, relTol, buf, cap, out needed, out equal, ref det));
        return new CompareReport(equal != 0, report);
    }
}
