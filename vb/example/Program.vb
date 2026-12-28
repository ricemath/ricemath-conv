Imports System.Globalization
Imports RiceMath.Conv

Module Program
    Sub Main()
        Dim x As Double() = {1, 2, 3, 4}
        Dim k As Double() = {0.5, 0.25}
        Dim output(CInt(Conv.OutputLen(x.Length, k.Length, 0)) - 1) As Double
        Dim written As Long = Conv.Convolve(x, k, 0, output)
        Dim text As New List(Of String)
        For Each v As Double In output
            text.Add(v.ToString(CultureInfo.InvariantCulture))
        Next
        Console.WriteLine(written & " " & String.Join(" ", text))
        Try
            Conv.OutputLen(4, 2, 99)
        Catch ex As ConvException
            Console.WriteLine(ex.Kind.ToString() & " " & ex.Field)
            Console.WriteLine(ex.Reason)
        End Try
    End Sub
End Module
