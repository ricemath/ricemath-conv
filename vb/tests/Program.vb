Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Conv

' Plain test program: exit code 0 when every test passes, 1 on a failure.
' It calls the C# assembly from Visual Basic and replays the data that the C# tests replay.
Module Program
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture

    Function Main() As Integer
        Dim root As String = FindRoot()
        Dim tests As New List(Of KeyValuePair(Of String, Action))
        tests.Add(New KeyValuePair(Of String, Action)("numbers only", Sub() NumbersOnly(root)))
        tests.Add(New KeyValuePair(Of String, Action)("single replay", Sub() Replay(root, True)))
        tests.Add(New KeyValuePair(Of String, Action)("array replay", Sub() Replay(root, False)))
        tests.Add(New KeyValuePair(Of String, Action)("structure replay", Sub() Peaks(root)))
        tests.Add(New KeyValuePair(Of String, Action)("measured number", Sub() Measured(root)))
        tests.Add(New KeyValuePair(Of String, Action)("rejected input", AddressOf Rejected))
        tests.Add(New KeyValuePair(Of String, Action)("page names", Sub() PageNames(root)))
        Dim failures As Integer = 0
        For Each t As KeyValuePair(Of String, Action) In tests
            Try
                t.Value.Invoke()
                Console.WriteLine("ok " & t.Key)
            Catch ex As Exception
                failures += 1
                Console.Error.WriteLine("FAIL " & t.Key & ": " & ex.ToString())
            End Try
        Next
        Console.WriteLine(If(failures = 0, "Visual Basic tests passed", "Visual Basic tests failed: " & failures.ToString(Inv)))
        Return If(failures = 0, 0, 1)
    End Function

    Private Function FindRoot() As String
        Dim dir As String = Directory.GetCurrentDirectory()
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_conv.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("Run the tests inside the repository.")
        Return dir
    End Function

    Private Sub Require(ok As Boolean, message As String)
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Number(s As String) As Double
        Select Case s
            Case "nan" : Return Double.NaN
            Case "inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(s, Inv)
        End Select
    End Function

    Private Function Values(s As String) As Double()
        If s = "empty" OrElse s = "-" OrElse s.Length = 0 Then Return New Double() {}
        Return Array.ConvertAll(s.Split(","c), Function(t As String) Number(t))
    End Function

    Private Function Mode(s As String) As Integer
        Select Case s
            Case "same" : Return 1
            Case "valid" : Return 2
            Case Else : Return 0
        End Select
    End Function

    Private Function Rows(path As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In File.ReadAllLines(path)
            If line.Length = 0 OrElse line.StartsWith("#"c) OrElse line.StartsWith("function", StringComparison.Ordinal) Then Continue For
            result.Add(line.Split(vbTab(0)))
        Next
        Return result
    End Function

    ' The bound of the replay data: element or norm, in the units of the machine epsilon of the type.
    Private Sub Bound(actual As Double(), reference As String, tolerance As String, scales As String, isSingle As Boolean)
        Dim expected As Double() = Values(reference)
        Dim scale As Double() = Values(scales)
        Require(actual.Length = expected.Length, "result length")
        Dim eps As Double = Math.Pow(2, If(isSingle, -23, -52))
        Dim tiny As Double = If(isSingle, 1.17549435E-38, 2.2250738585072014E-308)
        Dim factor As Double = Double.Parse(tolerance.Split(":"c)(1), Inv)
        Dim isNorm As Boolean = tolerance.StartsWith("norm:", StringComparison.Ordinal)
        Dim sumSquares As Double = 0
        For i As Integer = 0 To expected.Length - 1
            If Not Double.IsFinite(expected(i)) Then
                Require(If(Double.IsNaN(expected(i)), Double.IsNaN(actual(i)), actual(i) = expected(i)), "non-finite result")
                Continue For
            End If
            Require(Double.IsFinite(actual(i)), "finite result")
            Dim d As Double = Math.Abs(actual(i) - expected(i))
            If isNorm Then
                sumSquares = Double.Hypot(sumSquares, d)
            Else
                Dim b As Double = factor * ((eps * scale(i)) + tiny)
                Require(d <= b, "element bound: " & d.ToString(Inv) & " > " & b.ToString(Inv))
            End If
        Next
        If isNorm Then
            Dim b As Double = factor * ((eps * scale(0)) + tiny)
            Require(sumSquares <= b, "norm bound: " & sumSquares.ToString(Inv) & " > " & b.ToString(Inv))
        End If
    End Sub

    ' Form 1: functions that take and give numbers only.
    Private Sub NumbersOnly(root As String)
        Dim count As Integer = 0
        For Each f As String() In Rows(Path.Combine(root, "tests", "fixtures", "exact.tsv"))
            If f(0) <> "output_len" AndAlso f(0) <> "fft_len" Then Continue For
            Dim t As String() = f(1).Split(","c)
            Dim v As New List(Of Long)
            For Each token As String In t
                Select Case token
                    Case "full" : v.Add(0)
                    Case "same" : v.Add(1)
                    Case "valid" : v.Add(2)
                    Case Else
                        Dim big As ULong = ULong.Parse(token, Inv)
                        If big > Long.MaxValue Then v.Add(-1) Else v.Add(CLng(big))
                End Select
            Next
            If v.Contains(-1) Then Continue For
            Dim got As String
            Try
                Dim r As Long = If(f(0) = "output_len", Conv.OutputLen(v(0), v(1), CInt(v(2))), Conv.FftLen(v(0), v(1)))
                got = r.ToString(Inv)
            Catch ex As OverflowException
                Require(f(2) = "-" AndAlso ULong.Parse(f(3), Inv) > Long.MaxValue, "overflow row")
                Continue For
            Catch ex As ConvException
                got = If(ex.Kind = ErrorKind.NoValue, "NoValue", "InvalidInput:" & ex.Field)
                Require(f(2) = got, String.Join(" ", f) & " got " & got)
                count += 1
                Continue For
            End Try
            Require(f(2) = "-" AndAlso got = f(3), String.Join(" ", f) & " got " & got)
            count += 1
        Next
        Require(count > 50, "too few rows")
        Console.WriteLine("Visual Basic numbers only: " & count.ToString(Inv) & " rows")
    End Sub

    ' Forms 2 and 3: arrays of Double and arrays of Single.
    Private Sub Replay(root As String, isSingle As Boolean)
        Dim file As String = If(isSingle, "values_f32.tsv", "values.tsv")
        Dim count As Integer = 0
        For Each f As String() In Rows(Path.Combine(root, "tests", "fixtures", file))
            If f(2) <> "r" Then Continue For
            Dim fn As String = f(0)
            If fn <> "convolve" AndAlso fn <> "correlate" AndAlso fn <> "fftconvolve" AndAlso fn <> "fftcorrelate" Then Continue For
            Dim xd As Double() = Values(f(5))
            Dim kd As Double() = Values(f(6))
            Dim nout As Integer = Integer.Parse(f(7), Inv)
            Dim m As Integer = Mode(f(3))
            Dim written As Long
            Dim actual As Double()
            Try
                If isSingle Then
                    Dim x As Single() = Array.ConvertAll(xd, Function(v As Double) CSng(v))
                    Dim k As Single() = Array.ConvertAll(kd, Function(v As Double) CSng(v))
                    Dim output(nout - 1) As Single
                    Dim scratch(ScratchLen(x.Length, k.Length, True) - 1) As ComplexF32
                    Select Case fn
                        Case "convolve" : written = Conv.Convolve(x, k, m, output)
                        Case "correlate" : written = Conv.Correlate(x, k, m, output)
                        Case "fftconvolve" : written = Conv.Fftconvolve(x, k, m, scratch, output)
                        Case Else : written = Conv.Fftcorrelate(x, k, m, scratch, output)
                    End Select
                    actual = Array.ConvertAll(output, Function(v As Single) CDbl(v))
                Else
                    Dim output(nout - 1) As Double
                    Dim scratch(ScratchLen(xd.Length, kd.Length, False) - 1) As ComplexF64
                    Select Case fn
                        Case "convolve" : written = Conv.Convolve(xd, kd, m, output)
                        Case "correlate" : written = Conv.Correlate(xd, kd, m, output)
                        Case "fftconvolve" : written = Conv.Fftconvolve(xd, kd, m, scratch, output)
                        Case Else : written = Conv.Fftcorrelate(xd, kd, m, scratch, output)
                    End Select
                    actual = output
                End If
                Require(f(8) = "-", fn & " " & f(1) & ": expected error " & f(8))
                ReDim Preserve actual(CInt(written) - 1)
                Bound(actual, f(9), f(10), f(11), isSingle)
            Catch ex As ConvException
                Require(f(8) = "InvalidInput:" & ex.Field AndAlso ex.Kind = ErrorKind.InvalidInput, fn & " " & f(1) & ": unexpected error " & ex.Message)
            End Try
            count += 1
        Next
        Require(count > 100, "too few replay rows")
        Console.WriteLine("Visual Basic " & If(isSingle, "Single", "Double") & " replay: " & count.ToString(Inv) & " rows")
    End Sub

    ' The scratch size; an invalid input is rejected by the function under test, so its size is 0 here.
    Private Function ScratchLen(nx As Integer, nk As Integer, isSingle As Boolean) As Integer
        Try
            Return CInt(If(isSingle, Conv.FftScratchLenF32(nx, nk), Conv.FftScratchLen(nx, nk)))
        Catch ex As ConvException
            Return 0
        End Try
    End Function

    ' Form 4: a structure (Peak) in an array that the library fills.
    Private Sub Peaks(root As String)
        Dim count As Integer = 0
        For Each r As String() In Rows(Path.Combine(root, "tests", "data", "peaks.tsv"))
            If r(0) <> "find_peaks" OrElse r(1) = "gauss" Then Continue For
            Dim x As Double() = Values(r(6))
            Dim y As Double() = Values(r(7))
            Dim want As Double() = Values(r(8))
            Dim limits As Double() = {Opt(r, 3), Opt(r, 1), Opt(r, 2), Double.NaN, Param(r, 0)}
            Dim found(x.Length - 1) As Peak
            Dim work(8 * x.Length + 8 - 1) As UIntPtr
            Dim n As Long = Conv.FindPeaks(x, y, limits, found, work)
            Require(n * 10 = want.Length, "peak count " & r(1))
            For i As Integer = 0 To CInt(n) - 1
                Require(CDbl(found(i).Index.ToUInt64()) = want(i * 10), "peak index " & r(1))
                Require(Math.Abs(found(i).Height - want(i * 10 + 2)) <= 0.000000000001, "peak height " & r(1))
            Next
            count += 1
        Next
        Require(count > 0, "no peak rows")
        Console.WriteLine("Visual Basic structure replay: " & count.ToString(Inv) & " rows")
    End Sub

    Private Function Param(r As String(), i As Integer) As Double
        Return Double.Parse(r(2 + i), Inv)
    End Function

    Private Function Opt(r As String(), i As Integer) As Double
        Return If(Double.IsFinite(Param(r, i)), Param(r, i), Double.NaN)
    End Function

    ' Form 5: a measured number, a value with its standard deviation.
    Private Sub Measured(root As String)
        Dim count As Integer = 0
        For Each r As String() In Rows(Path.Combine(root, "tests", "data", "peaks.tsv"))
            If r(0) <> "peak_area_u" Then Continue For
            Dim x As Double() = Values(r(6))
            Dim y As Double() = Values(r(7))
            Dim want As Double() = Values(r(8))
            Dim std(y.Length - 1) As Double
            For i As Integer = 0 To std.Length - 1
                std(i) = Param(r, 2)
            Next
            Dim result As (Value As Double, StdDev As Double) = Conv.PeakAreaU(x, y, std, Param(r, 0), Param(r, 1))
            Require(Math.Abs(result.Value - want(0)) <= 0.000000000001 * Math.Max(1, Math.Abs(want(0))), "value " & r(1) & ": " & result.Value.ToString(Inv))
            Require(Math.Abs(result.StdDev - want(1)) <= 0.000000000001 * Math.Max(1, Math.Abs(want(1))), "standard deviation " & r(1) & ": " & result.StdDev.ToString(Inv))
            count += 1
        Next
        Require(count > 0, "no measured rows")
        Console.WriteLine("Visual Basic measured number: " & count.ToString(Inv) & " rows")
    End Sub

    ' Form 6: a rejected input throws an exception with the kind and the field.
    Private Sub Rejected()
        Dim e As ConvException = Nothing
        Try
            Conv.OutputLen(4, 2, 99)
        Catch ex As ConvException
            e = ex
        End Try
        Require(e IsNot Nothing, "no exception")
        Require(e.Kind = ErrorKind.InvalidInput AndAlso e.Field = "mode" AndAlso e.Reason.Length > 0, "kind and field: " & e.Message)
        Dim bad As ConvException = Nothing
        Dim ax As Double() = {0, 1, 2, 3}
        Try
            Conv.BaselinePolynomial(ax, ax, 9, 0, New Double(3) {}, New Double(3) {})
        Catch ex As ConvException
            bad = ex
        End Try
        Require(bad IsNot Nothing AndAlso bad.Kind = ErrorKind.InvalidInput AndAlso bad.Field = "degree", "bad degree")
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim names As New HashSet(Of String)
        For Each m As Match In Regex.Matches(page, "^\| `([A-Za-z0-9]+)` \|", RegexOptions.Multiline)
            names.Add(m.Groups(1).Value)
        Next
        Require(names.Count >= 60, "the page table has too few functions: " & names.Count.ToString(Inv))
        Dim have As New HashSet(Of String)
        For Each method As MethodInfo In GetType(Conv).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            have.Add(method.Name)
        Next
        For Each name As String In names
            Require(have.Contains(name), "the page names " & name & " but the assembly has no such function")
        Next
        Console.WriteLine("Visual Basic page names: " & names.Count.ToString(Inv))
    End Sub
End Module
