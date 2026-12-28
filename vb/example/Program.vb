Imports System
Imports RiceMath.FortranIo

Module Demo
    Sub Main()
        Console.WriteLine(FortranIo.ParseRealFree("1.5D-3").ToString(Globalization.CultureInfo.InvariantCulture))
        Using format As Format = FortranIo.FormatParse("(I5,F8.3,A)")
            Dim values As FortranValue() = {FortranValue.Int4(42), FortranValue.Real8(3.14159), FortranValue.Character("pi")}
            Console.Write(FortranIo.FormatWrite(format, values))
        End Using
        Try
            FortranIo.ParseRealFree("abc")
        Catch e As FortranIoException
            Console.WriteLine($"{e.Kind} {e.Argument} {e.Position}")
        End Try
    End Sub
End Module
