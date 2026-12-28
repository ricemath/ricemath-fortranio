Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports Fio = RiceMath.FortranIo.FortranIo
Imports RiceMath.FortranIo

' Plain test program: Visual Basic calls one function of each form of the C# class.
' The data is the committed data of tests/data that the C# tests replay.
Module Program
    Private failures As Integer

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & what)
        End If
    End Sub

    Private Function Root() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing
            If File.Exists(Path.Combine(dir, "capi", "include", "ricemath_fortranio.h")) Then Return dir
            dir = Path.GetDirectoryName(dir)
        End While
        Throw New InvalidOperationException("repository root not found")
    End Function

    Private Function Lines(name As String) As String()
        Return File.ReadAllLines(Path.Combine(Root(), "tests", "data", name)).Where(Function(l) l.Length > 0).ToArray()
    End Function

    Private Function Bits(x As Double) As String
        Return BitConverter.DoubleToInt64Bits(x).ToString("X16", CultureInfo.InvariantCulture)
    End Function

    Private Function Bits(x As Single) As String
        Return BitConverter.SingleToInt32Bits(x).ToString("X8", CultureInfo.InvariantCulture)
    End Function

    Private Function D(hex As String) As Double
        Return BitConverter.Int64BitsToDouble(CLng(ULong.Parse(hex, NumberStyles.HexNumber, CultureInfo.InvariantCulture) Xor 0UL))
    End Function

    Private Function F(hex As String) As Single
        Return BitConverter.Int32BitsToSingle(CInt(UInteger.Parse(hex, NumberStyles.HexNumber, CultureInfo.InvariantCulture) And &H7FFFFFFFUI) Or If((UInteger.Parse(hex, NumberStyles.HexNumber, CultureInfo.InvariantCulture) And &H80000000UI) <> 0UI, Integer.MinValue, 0))
    End Function

    ' Form: numbers only (Double).
    Private Sub NumbersOnly()
        Dim count As Integer = 0
        For Each line As String In Lines("numread.out")
            Dim p As String() = line.Split("|"c)
            If p(0) <> "FREE" Then Continue For
            Dim last As String = p(p.Length - 1)
            count += 1
            If last = "ERR" Then
                Check(Fails(Sub() Fio.ParseRealFree(p(1))), "want error: " & line)
            ElseIf last = "NAN" Then
                Check(Double.IsNaN(Fio.ParseRealFree(p(1))), "want NaN: " & line)
            Else
                Check(Bits(Fio.ParseRealFree(p(1))) = last, line)
            End If
        Next
        Check(count > 100, "FREE fixture too short")
    End Sub

    ' Form: Single.
    Private Sub SingleForm()
        Dim count As Integer = 0
        For Each line As String In Lines("numread.out")
            Dim p As String() = line.Split("|"c)
            If p(0) <> "FREE4" Then Continue For
            Dim last As String = p(p.Length - 1)
            count += 1
            If last = "ERR" Then
                Check(Fails(Sub() Fio.ParseRealFreeF32(p(1))), "want error: " & line)
            ElseIf last = "NAN" Then
                Check(Single.IsNaN(Fio.ParseRealFreeF32(p(1))), "want NaN: " & line)
            Else
                Check(Bits(Fio.ParseRealFreeF32(p(1))) = last, line)
            End If
        Next
        Check(count > 100, "FREE4 fixture too short")
    End Sub

    ' Form: array (two column-major arrays and the recorded-call replay of the C# test).
    Private Sub ArrayForm()
        Dim a As Double() = {1.0, 2.0, 3.0, 4.0}
        Dim b As Double() = {1.0, 2.0, 3.0, 4.0 + 0.0000000000001}
        Dim shape As Integer() = {2, 2}
        Check(Fio.CompareArrays(a, a, shape).Equal, "equal arrays")
        Check(Not Fio.CompareArrays(a, b, shape).Equal, "different arrays, exact")
        Check(Fio.CompareArrays(a, b, shape, New CompareOptions(AbsTol:=0.000000001)).Equal, "different arrays, tolerance")
        Dim files As New Dictionary(Of String, List(Of Byte))
        Dim current As String = Nothing
        For Each ln As String In File.ReadAllLines(Path.Combine(Root(), "tests", "data", "capture.out"))
            If ln.StartsWith("FILE ", StringComparison.Ordinal) Then
                current = ln.Split(" "c)(1)
                files(current) = New List(Of Byte)
            ElseIf current IsNot Nothing AndAlso ln.Trim().Length > 0 Then
                files(current).AddRange(Convert.FromHexString(ln.Trim()))
            End If
        Next
        Check(files.ContainsKey("A") AndAlso files.ContainsKey("B"), "capture files")
        For Each kv As KeyValuePair(Of String, List(Of Byte)) In files
            Dim r As CompareReport = Fio.ReplayReport(kv.Value.ToArray(), 0.000000000001, 0.000000000001)
            Check(r.Equal, "capture FILE " & kv.Key & ": " & r.Text)
        Next
    End Sub

    Private Function Spec(text As String) As FortranValue()
        Dim values As New List(Of FortranValue)
        For Each item As String In text.Split(";"c)
            Dim kv As String() = item.Split(":"c, 2)
            Dim x As String = kv(1)
            Select Case kv(0)
                Case "I4" : values.Add(FortranValue.Int4(Integer.Parse(x, CultureInfo.InvariantCulture)))
                Case "I8" : values.Add(FortranValue.Int8(Long.Parse(x, CultureInfo.InvariantCulture)))
                Case "R4" : values.Add(FortranValue.Real4(F(x)))
                Case "R8" : values.Add(FortranValue.Real8(D(x)))
                Case "L" : values.Add(FortranValue.Logical(x = "T"))
                Case "A" : values.Add(FortranValue.Character(x))
                Case "C4" : values.Add(FortranValue.Complex4(F(x.Split(":"c)(0)), F(x.Split(":"c)(1))))
                Case "C8" : values.Add(FortranValue.Complex8(D(x.Split(":"c)(0)), D(x.Split(":"c)(1))))
                Case Else : Throw New InvalidOperationException("spec " & item)
            End Select
        Next
        Return values.ToArray()
    End Function

    Private Function Fails(action As Action) As Boolean
        Try
            action()
            Return False
        Catch ex As FortranIoException
            Return True
        End Try
    End Function

    ' Form: structure or record (FORMAT write of a list of values, and unformatted records).
    Private Sub RecordForm()
        Dim cases As New List(Of Tuple(Of String, String, List(Of String)))
        For Each line As String In Lines("fmtwrite.out")
            Dim p As String() = line.Split("|"c)
            Dim text As String = String.Join("|", p.Skip(3))
            If p(2) = "ERR" Then
                cases.Add(Tuple.Create(p(0), p(1), CType(Nothing, List(Of String))))
            ElseIf p(2) = "1" Then
                cases.Add(Tuple.Create(p(0), p(1), New List(Of String) From {text}))
            Else
                cases(cases.Count - 1).Item3.Add(text)
            End If
        Next
        Check(cases.Count > 1000, "fmtwrite fixture too short")
        For Each c As Tuple(Of String, String, List(Of String)) In cases
            Dim values As FortranValue() = If(c.Item2 = "NONE", Array.Empty(Of FortranValue)(), Spec(c.Item2))
            If c.Item3 Is Nothing Then
                Check(Fails(Sub()
                                Using f As Format = Fio.FormatParse("(" & c.Item1 & ")")
                                    Fio.FormatWrite(f, values)
                                End Using
                            End Sub), "want error: " & c.Item1 & " | " & c.Item2)
            Else
                Using f As Format = Fio.FormatParse("(" & c.Item1 & ")")
                    Check(String.Concat(c.Item3.Select(Function(r) r & vbLf)) = Fio.FormatWrite(f, values), c.Item1 & " | " & c.Item2)
                End Using
            End If
        Next

        Dim table As New Dictionary(Of String, List(Of Byte))
        For Each line As String In File.ReadAllLines(Path.Combine(Root(), "tests", "data", "unfmt_m4le.out"))
            Dim parts As String() = line.Split(" "c, StringSplitOptions.RemoveEmptyEntries)
            If parts.Length < 2 Then Continue For
            Dim key As String = parts(0) & " " & parts(1)
            If Not table.ContainsKey(key) Then table(key) = New List(Of Byte)
            If parts.Length > 2 Then table(key).AddRange(Convert.FromHexString(parts(2)))
        Next
        Dim records As List(Of Byte()) = Fio.ReadRecords(New MemoryStream(table("FILE SEQ").ToArray()), 4, Endian.Little)
        Check(records.Count = 6, "record count")
        For i As Integer = 0 To records.Count - 1
            Check(records(i).AsSpan().SequenceEqual(table("DATA S" & (i + 1).ToString(CultureInfo.InvariantCulture)).ToArray()), "record " & (i + 1).ToString(CultureInfo.InvariantCulture))
        Next
    End Sub

    ' Form: measured number with a standard deviation. The C# class has none, so there is no test.

    ' One rejected input: the exception has the kind and the field.
    Private Sub RejectedInput()
        Try
            Fio.ParseRealFree("abc")
            Check(False, "no exception for abc")
        Catch e As FortranIoException
            Check(e.Kind = ErrorKind.InvalidInput, "kind")
            Check(e.Argument = "text", "argument")
            Check(e.Position = 0UL, "position")
            Check(e.Reason.Length > 0, "reason")
        End Try
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub PageNames()
        Dim page As String = File.ReadAllText(Path.Combine(Root(), "vb", "README.md"))
        Dim section As String = page.Substring(page.IndexOf(vbLf & "## Functions", StringComparison.Ordinal))
        Dim names As New SortedSet(Of String)
        For Each m As Match In Regex.Matches(section, "^\| `([A-Za-z0-9]+)\(", RegexOptions.Multiline)
            names.Add(m.Groups(1).Value)
        Next
        Check(names.Count >= 20, "function table too short")
        Dim have As New HashSet(Of String)(GetType(Fio).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(mi) mi.Name))
        For Each n As String In names
            Check(have.Contains(n), "page names a function that the assembly does not have: " & n)
        Next
    End Sub

    Function Main() As Integer
        Dim tests As New List(Of Tuple(Of String, Action)) From {
            Tuple.Create("numbers only", CType(AddressOf NumbersOnly, Action)),
            Tuple.Create("single", CType(AddressOf SingleForm, Action)),
            Tuple.Create("array", CType(AddressOf ArrayForm, Action)),
            Tuple.Create("record", CType(AddressOf RecordForm, Action)),
            Tuple.Create("rejected input", CType(AddressOf RejectedInput, Action)),
            Tuple.Create("page names", CType(AddressOf PageNames, Action))
        }
        For Each t As Tuple(Of String, Action) In tests
            Dim before As Integer = failures
            t.Item2()
            Console.WriteLine((If(failures = before, "ok   ", "FAIL ")) & t.Item1)
        Next
        If failures > 0 Then
            Console.Error.WriteLine(failures.ToString(CultureInfo.InvariantCulture) & " checks failed")
            Return 1
        End If
        Console.WriteLine("Visual Basic tests passed")
        Return 0
    End Function
End Module
