using System;
using System.Collections.Generic;
using System.IO;

namespace RiceMath.FortranIo.Tests;

/// <summary>Console test runner. Returns a non-zero exit code when a test fails.</summary>
internal static class Program
{
    internal static string Root { get; } = FindRoot();

    private static string FindRoot()
    {
        for (string? dir = AppContext.BaseDirectory; dir is not null; dir = Path.GetDirectoryName(dir))
        {
            if (File.Exists(Path.Combine(dir, "capi", "include", "ricemath_fortranio.h")))
            {
                return dir;
            }
        }
        throw new InvalidOperationException("repository root not found");
    }

    private static int Main()
    {
        var tests = new (string Name, Action Run)[]
        {
            ("coverage: every header function has a method or a README reason", CoverageTests.Run),
            ("replay: numread fixture", ReplayTests.NumRead),
            ("replay: fmtwrite fixture", ReplayTests.FmtWrite),
            ("replay: listout fixture", ReplayTests.ListOut),
            ("replay: unformatted fixtures", ReplayTests.Unformatted),
            ("replay: compare and capture fixtures", ReplayTests.CompareAndCapture),
            ("api: format read, list read, trim, tabs", ApiTests.Basics),
            ("readme: example output matches", ApiTests.ReadmeExample),
            ("errors: rejected input throws and process lives", ApiTests.Errors),
            ("threads: 4 threads", ApiTests.Threads),
        };
        int failed = 0;
        foreach ((string name, Action run) in tests)
        {
            try
            {
                run();
                Console.WriteLine($"PASS {name}");
            }
            catch (Exception e)
            {
                failed++;
                Console.WriteLine($"FAIL {name}: {e.GetType().Name}: {e.Message}");
            }
        }
        Console.WriteLine(failed == 0 ? "ALL PASSED" : $"{failed} FAILED");
        return failed == 0 ? 0 : 1;
    }
}

internal static class Check
{
    public static void True(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    public static void Equal<T>(T want, T got, string message)
    {
        if (!EqualityComparer<T>.Default.Equals(want, got))
        {
            throw new InvalidOperationException($"{message}: want '{want}' got '{got}'");
        }
    }
}
