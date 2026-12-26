using System;
using System.Collections.Generic;
using System.Threading;

namespace RiceMath.FortranIo.Tests;

internal static class ApiTests
{
    public static void Basics()
    {
        Check.Equal(0.0015, FortranIo.ParseRealFree("1.5D-3"), "free real");
        Check.Equal(1.5f, FortranIo.ParseRealFreeF32("1.5"), "free real f32");
        Check.Equal(12.34, FortranIo.ParseRealField("  1234", 6, 2), "F field");
        Check.Equal("abc", FortranIo.Trim("abc   "), "trim");
        Check.Equal("a       b", FortranIo.ExpandTabs("a\tb"), "tabs");
        Check.Equal("0.2", FortranIo.DigitsFixed(0.25, 1), "tie goes to even");
        Check.Equal(new DigitsExpResult("123", 4), FortranIo.DigitsExp(12345.0, 3), "digits_exp");

        using Format fmt = FortranIo.FormatParse("(I5,F8.3,A)");
        string text = FortranIo.FormatWrite(fmt, new[] { FortranValue.Int4(42), FortranValue.Real8(3.14159), FortranValue.Character("pi") });
        Check.Equal("   42   3.142pi", text.TrimEnd('\n'), "format write");
        using Format rd = FortranIo.FormatParse("(F6.2/F5.0)");
        FortranValue[] got = FortranIo.FormatRead(rd, "1234\n12+3\n", new[] { FortranValue.Real8(0), FortranValue.Real8(0) });
        Check.Equal(12.34, got[0].Re, "format read 1");
        Check.Equal(12000.0, got[1].Re, "format read 2");

        ListReadResult list = FortranIo.ListRead("1 2, 3", false, new[] { FortranValue.Real8(0), FortranValue.Real8(0), FortranValue.Real8(0) });
        Check.Equal(3.0, list.Values[2].Re, "list read");

        using RecordWriter writer = FortranIo.WriterNew(4, Endian.Little);
        FortranIo.WriterWrite(writer, new byte[] { 1, 2, 3 });
        byte[] bytes = FortranIo.WriterBytes(writer);
        using RecordReader reader = FortranIo.RecordsNew(bytes, 4, Endian.Little);
        Check.Equal(3, FortranIo.RecordsNext(reader)!.Length, "record length");
        Check.True(FortranIo.RecordsNext(reader) is null, "end of data");
        CompareReport same = FortranIo.CompareArrays(new double[] { 1, 2 }, new double[] { 1, 2 }, new[] { 2 });
        Check.True(same.Equal, "compare arrays");
        CompareReport near = FortranIo.CompareArrays(new float[] { 1, 2 }, new float[] { 1, 2.0001f }, new[] { 2 }, new CompareOptions(RelTol: 1e-3));
        Check.True(near.Equal, "compare f32 with tolerance");
    }

    public static void ReadmeExample()
    {
        string readme = System.IO.File.ReadAllText(System.IO.Path.Combine(Program.Root, "csharp", "README.md"));
        string want = System.Text.RegularExpressions.Regex.Match(readme, "Output:\n\n```text\n(.*?)```", System.Text.RegularExpressions.RegexOptions.Singleline).Groups[1].Value;
        var sb = new System.Text.StringBuilder();
        sb.Append(System.Globalization.CultureInfo.InvariantCulture, $"{FortranIo.ParseRealFree("1.5D-3")}\n");
        using Format format = FortranIo.FormatParse("(I5,F8.3,A)");
        sb.Append(FortranIo.FormatWrite(format, new[] { FortranValue.Int4(42), FortranValue.Real8(3.14159), FortranValue.Character("pi") }));
        try
        {
            FortranIo.ParseRealFree("abc");
        }
        catch (FortranIoException e)
        {
            sb.Append($"{e.Kind} {e.Argument} {e.Position}\n");
        }
        Check.Equal(want, sb.ToString(), "README example output");
    }

    public static void Errors()
    {
        FortranIoException e = Throws(() => FortranIo.ParseRealFree("abc"));
        Check.Equal(ErrorKind.InvalidInput, e.Kind, "kind");
        Check.Equal("text", e.Argument, "argument");
        Check.Equal(0UL, e.Position, "position");
        Check.True(e.Reason.Length > 0, "reason");
        FortranIoException o = Throws(() => FortranIo.ParseIntField("99999999999999999999", 20));
        Check.Equal(ErrorKind.Overflow, o.Kind, "overflow kind");
        Throws(() => FortranIo.FormatParse("(I5"));
        Throws(() => FortranIo.RecordsNew(new byte[] { 1, 2 }, 5, Endian.Little));
        Check.Equal(1.0, FortranIo.ParseRealFree("1"), "library works after errors");
    }

    private static FortranIoException Throws(Action action)
    {
        try
        {
            action();
        }
        catch (FortranIoException e)
        {
            return e;
        }
        throw new InvalidOperationException("no exception");
    }

    public static void Threads()
    {
        var failures = new List<string>();
        var threads = new Thread[4];
        for (int t = 0; t < threads.Length; t++)
        {
            int id = t;
            threads[t] = new Thread(() =>
            {
                try
                {
                    for (int i = 0; i < 500; i++)
                    {
                        double x = FortranIo.ParseRealFree($"{i}.5");
                        if (x != i + 0.5)
                        {
                            throw new InvalidOperationException($"thread {id}: {x}");
                        }
                        using Format f = FortranIo.FormatParse("(I4)");
                        string s = FortranIo.FormatWrite(f, new[] { FortranValue.Int4(i) });
                        if (s.TrimEnd('\n').Trim() != i.ToString())
                        {
                            throw new InvalidOperationException($"thread {id}: '{s}'");
                        }
                    }
                }
                catch (Exception e)
                {
                    lock (failures)
                    {
                        failures.Add(e.Message);
                    }
                }
            });
            threads[t].Start();
        }
        foreach (Thread th in threads)
        {
            th.Join();
        }
        Check.True(failures.Count == 0, string.Join("; ", failures));
    }
}
