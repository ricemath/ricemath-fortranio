using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.FortranIo.Tests;

internal static class CoverageTests
{
    /// <summary>C functions that have no method of their own, with the reason (also in csharp/README.md).</summary>
    private static readonly string[] Exceptions =
    {
        "rm_fortranio_format_free",
        "rm_fortranio_records_free",
        "rm_fortranio_writer_free",
    };

    private static string Pascal(string cName) =>
        string.Concat(cName["rm_fortranio_".Length..].Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    public static void Run()
    {
        string header = File.ReadAllText(Path.Combine(Program.Root, "capi", "include", "ricemath_fortranio.h"));
        string readme = File.ReadAllText(Path.Combine(Program.Root, "csharp", "README.md"));
        var names = Regex.Matches(header, @"^(?:int32_t|void)\s+(rm_fortranio_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        Check.True(names.Count >= 28, $"header lists {names.Count} functions, want at least 28");
        MethodInfo[] methods = typeof(FortranIo).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string name in names)
        {
            if (Exceptions.Contains(name))
            {
                Check.True(readme.Contains($"`{name}`", StringComparison.Ordinal), $"README must give the reason for {name}");
                continue;
            }
            string method = Pascal(name);
            bool found = methods.Any(m => m.Name == method);
            string documented = method;
            if (!found && method.EndsWith("F32", StringComparison.Ordinal))
            {
                string baseName = method[..^3];
                documented = baseName;
                found = methods.Any(m => m.Name == baseName
                    && m.GetParameters().Any(p => p.ParameterType == typeof(ReadOnlySpan<float>)));
            }
            Check.True(found, $"{name}: no method {method}");
            Check.True(readme.Contains($"`{documented}", StringComparison.Ordinal), $"README does not describe {documented}");
        }
    }
}
