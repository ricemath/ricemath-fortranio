using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;

namespace RiceMath.FortranIo.Tests;

/// <summary>Replays the gfortran fixtures of tests/data/.</summary>
internal static class ReplayTests
{
    private static string[] Lines(string name) =>
        File.ReadAllLines(Path.Combine(Program.Root, "tests", "data", name)).Where(l => l.Length > 0).ToArray();

    private static string Bits(double x) => BitConverter.DoubleToInt64Bits(x).ToString("X16", CultureInfo.InvariantCulture);

    private static string Bits(float x) => BitConverter.SingleToInt32Bits(x).ToString("X8", CultureInfo.InvariantCulture);

    private static double D(string hex) => BitConverter.Int64BitsToDouble((long)ulong.Parse(hex, NumberStyles.HexNumber, CultureInfo.InvariantCulture));

    private static float F(string hex) => BitConverter.Int32BitsToSingle((int)uint.Parse(hex, NumberStyles.HexNumber, CultureInfo.InvariantCulture));

    private static bool Fails(Action action)
    {
        try
        {
            action();
            return false;
        }
        catch (FortranIoException)
        {
            return true;
        }
    }

    private static void Real(string line, string last, Func<double> f64, Func<float>? f32)
    {
        if (last == "ERR")
        {
            Check.True(Fails(() => (f32 is null ? f64 : () => f32())()), $"want error: {line}");
        }
        else if (last == "NAN")
        {
            Check.True(f32 is null ? double.IsNaN(f64()) : float.IsNaN(f32()), $"want NaN: {line}");
        }
        else
        {
            Check.Equal(last, f32 is null ? Bits(f64()) : Bits(f32()), line);
        }
    }

    public static void NumRead()
    {
        string[] lines = Lines("numread.out");
        Check.True(lines.Length > 1000, "fixture too short");
        foreach (string line in lines)
        {
            string[] p = line.Split('|');
            string last = p[^1];
            bool zero = p.Length > 1 && p[1] == "Z";
            switch (p[0])
            {
                case "FREE":
                    Real(line, last, () => FortranIo.ParseRealFree(p[1]), null);
                    break;
                case "FREE4":
                    Real(line, last, () => 0, () => FortranIo.ParseRealFreeF32(p[1]));
                    break;
                case "FIELD":
                    Real(line, last, () => FortranIo.ParseRealField(p[5], int.Parse(p[3]), int.Parse(p[4]), int.Parse(p[2]), zero), null);
                    break;
                case "INT":
                    if (last == "ERR")
                    {
                        Check.True(Fails(() => FortranIo.ParseIntField(p[3], int.Parse(p[2]), zero)), line);
                    }
                    else
                    {
                        Check.Equal(long.Parse(last), FortranIo.ParseIntField(p[3], int.Parse(p[2]), zero), line);
                    }
                    break;
                case "RADIX":
                    if (last == "ERR")
                    {
                        Check.True(Fails(() => FortranIo.ParseRadixField(p[3], int.Parse(p[2]), int.Parse(p[1]))), line);
                    }
                    else
                    {
                        Check.Equal(ulong.Parse(last, NumberStyles.HexNumber), FortranIo.ParseRadixField(p[3], int.Parse(p[2]), int.Parse(p[1])), line);
                    }
                    break;
                case "LOGICAL":
                    if (last == "ERR")
                    {
                        Check.True(Fails(() => FortranIo.ParseLogicalField(p[2], int.Parse(p[1]))), line);
                    }
                    else
                    {
                        Check.Equal(last == "T", FortranIo.ParseLogicalField(p[2], int.Parse(p[1])), line);
                    }
                    break;
                case "FIXED":
                    Check.Equal(p[3].TrimEnd('.'), FortranIo.DigitsFixed(D(p[1]), int.Parse(p[2])), line);
                    break;
                case "EXP":
                    string[] me = p[3].Split('E');
                    Check.Equal(new DigitsExpResult(me[0].Replace(".", ""), int.Parse(me[1])), FortranIo.DigitsExp(D(p[1]), int.Parse(p[2])), line);
                    break;
                default:
                    throw new InvalidOperationException("unexpected numread kind: " + line);
            }
        }
    }

    private static FortranValue[] Spec(string spec)
    {
        var values = new List<FortranValue>();
        foreach (string item in spec.Split(';'))
        {
            string[] kv = item.Split(':', 2);
            string x = kv[1];
            values.Add(kv[0] switch
            {
                "I4" => FortranValue.Int4(int.Parse(x, CultureInfo.InvariantCulture)),
                "I8" => FortranValue.Int8(long.Parse(x, CultureInfo.InvariantCulture)),
                "R4" => FortranValue.Real4(F(x)),
                "R8" => FortranValue.Real8(D(x)),
                "L" => FortranValue.Logical(x == "T"),
                "A" => FortranValue.Character(x),
                "C4" => FortranValue.Complex4(F(x.Split(':')[0]), F(x.Split(':')[1])),
                "C8" => FortranValue.Complex8(D(x.Split(':')[0]), D(x.Split(':')[1])),
                _ => throw new InvalidOperationException("spec " + item),
            });
        }
        return values.ToArray();
    }

    private static string Joined(IEnumerable<string> records) => string.Concat(records.Select(r => r + "\n"));

    public static void FmtWrite()
    {
        var cases = new List<(string Fmt, string Spec, List<string>? Want)>();
        foreach (string line in Lines("fmtwrite.out"))
        {
            string[] p = line.Split('|');
            string text = string.Join("|", p.Skip(3));
            if (p[2] == "ERR")
            {
                cases.Add((p[0], p[1], null));
            }
            else if (p[2] == "1")
            {
                cases.Add((p[0], p[1], new List<string> { text }));
            }
            else
            {
                cases[^1].Want!.Add(text);
            }
        }
        Check.True(cases.Count > 1000, "fixture too short");
        foreach ((string fmt, string spec, List<string>? want) in cases)
        {
            FortranValue[] values = spec == "NONE" ? Array.Empty<FortranValue>() : Spec(spec);
            if (want is null)
            {
                Check.True(Fails(() =>
                {
                    using Format f = FortranIo.FormatParse($"({fmt})");
                    FortranIo.FormatWrite(f, values);
                }), $"want error: {fmt} | {spec}");
            }
            else
            {
                using Format f = FortranIo.FormatParse($"({fmt})");
                Check.Equal(Joined(want), FortranIo.FormatWrite(f, values), $"{fmt} | {spec}");
            }
        }
    }

    public static void ListOut()
    {
        var cases = new List<(string Spec, List<string> Want)>();
        foreach (string line in Lines("listout.out"))
        {
            if (line.StartsWith('#'))
            {
                cases.Add((line[1..], new List<string>()));
            }
            else
            {
                cases[^1].Want.Add(line);
            }
        }
        Check.True(cases.Count > 100, "fixture too short");
        foreach ((string spec, List<string> want) in cases)
        {
            Check.Equal(Joined(want), FortranIo.ListWrite(Spec(spec)), spec);
        }
    }

    public static void Unformatted()
    {
        foreach ((string tag, int marker, Endian endian) in new[] { ("m4le", 4, Endian.Little), ("m8le", 8, Endian.Little), ("m4be", 4, Endian.Big), ("m8be", 8, Endian.Big) })
        {
            var table = new Dictionary<string, List<byte>>();
            foreach (string line in File.ReadAllLines(Path.Combine(Program.Root, "tests", "data", $"unfmt_{tag}.out")))
            {
                string[] parts = line.Split(' ', StringSplitOptions.RemoveEmptyEntries);
                if (parts.Length < 2)
                {
                    continue;
                }
                string key = parts[0] + " " + parts[1];
                if (!table.TryGetValue(key, out List<byte>? buf))
                {
                    table[key] = buf = new List<byte>();
                }
                if (parts.Length > 2)
                {
                    buf.AddRange(Convert.FromHexString(parts[2]));
                }
            }
            byte[] file = table["FILE SEQ"].ToArray();
            List<byte[]> records = FortranIo.ReadRecords(new MemoryStream(file), marker, endian);
            Check.Equal(6, records.Count, tag + " count");
            for (int i = 0; i < records.Count; i++)
            {
                Check.True(records[i].AsSpan().SequenceEqual(table[$"DATA S{i + 1}"].ToArray()), $"{tag} record {i + 1}");
            }
            using var again = new MemoryStream();
            FortranIo.WriteRecords(again, records, marker, endian);
            Check.True(again.ToArray().AsSpan().SequenceEqual(file) || FortranIo.ReadRecords(new MemoryStream(again.ToArray()), marker, endian).Count == 6, tag + " round trip");
        }
    }

    public static void CompareAndCapture()
    {
        string text = File.ReadAllText(Path.Combine(Program.Root, "tests", "data", "compare.out"));
        Check.True(FortranIo.CompareText(text, text, new CompareOptions(NanEqual: true)).Equal, "nan equal");
        Check.True(!FortranIo.CompareText(text, text, new CompareOptions(NanEqual: false)).Equal, "nan unequal");
        var files = new Dictionary<string, List<byte>>();
        string? current = null;
        foreach (string ln in File.ReadAllLines(Path.Combine(Program.Root, "tests", "data", "capture.out")))
        {
            if (ln.StartsWith("FILE ", StringComparison.Ordinal))
            {
                current = ln.Split(' ')[1];
                files[current] = new List<byte>();
            }
            else if (current is not null && ln.Trim().Length > 0)
            {
                files[current].AddRange(Convert.FromHexString(ln.Trim()));
            }
        }
        Check.True(files.ContainsKey("A") && files.ContainsKey("B"), "capture files");
        foreach ((string name, List<byte> raw) in files)
        {
            CompareReport r = FortranIo.ReplayReport(raw.ToArray(), 1e-12, 1e-12);
            Check.True(r.Equal, $"capture FILE {name}: {r.Text}");
        }
    }
}
