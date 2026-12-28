Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.FluidNetwork

' Console tests for the Visual Basic calls of the C# assembly. Run from the repository root.
' The exit code is not zero when a test fails.
Module Program
    Private failures As Integer
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture

    Function Main(args As String()) As Integer
        RunTest("numbers", AddressOf NumbersReplay)
        RunTest("single", AddressOf SingleReplay)
        RunTest("array", AddressOf ArrayCall)
        RunTest("structure", AddressOf StructureCall)
        RunTest("measured", AddressOf MeasuredReplay)
        RunTest("errors", AddressOf Rejected)
        RunTest("page", AddressOf PageNames)
        Console.WriteLine(If(failures = 0, "VB TESTS OK", "VB TESTS FAILED: " & failures.ToString(Inv)))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub RunTest(name As String, body As Action)
        Try
            body()
            Console.WriteLine("ok " & name)
        Catch ex As Exception
            failures += 1
            Console.WriteLine("FAIL " & name & ": " & ex.Message)
        End Try
    End Sub

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function Parse(text As String) As Double()
        Return text.Split(","c).Select(Function(x) Double.Parse(x, Inv)).ToArray()
    End Function

    ' Rows of a fixture file whose status is "-": name, inputs, expected, scale, k.
    Private Iterator Function Rows(path As String) As IEnumerable(Of String())
        For Each line As String In File.ReadLines(path)
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If
            Dim f As String() = line.Split(vbTab(0))
            If f.Length >= 6 AndAlso f(2) = "-" Then
                Yield f
            End If
        Next
    End Function

    Private Sub NumbersReplay()
        Dim eps As Double = Math.BitIncrement(1.0) - 1.0
        Dim count As Integer = 0
        For Each f As String() In Rows("tests/fixtures/values.tsv")
            Dim x As Double() = Parse(f(1))
            Dim got As Double
            Select Case f(0)
                Case "reynolds"
                    got = FluidNetwork.Reynolds(x(0), x(1), x(2))
                Case "darcy_friction_factor"
                    got = FluidNetwork.DarcyFrictionFactor(x(0), x(1))
                Case "haaland_friction_factor"
                    got = FluidNetwork.HaalandFrictionFactor(x(0), x(1))
                Case Else
                    Continue For
            End Select
            Dim expected As Double = Double.Parse(f(3), Inv)
            Dim scale As Double = Double.Parse(f(4), Inv)
            Dim k As Double = Double.Parse(f(5), Inv)
            Dim bound As Double = k * (eps * scale + 2.2250738585072014E-308)
            Check(Math.Abs(got - expected) <= bound, f(0) & " " & f(1) & ": got " & got.ToString("R", Inv))
            count += 1
        Next
        Check(count >= 20, "only " & count.ToString(Inv) & " rows replayed")
    End Sub

    Private Sub SingleReplay()
        Dim eps As Double = Math.Pow(2.0, -23)
        Dim count As Integer = 0
        For Each f As String() In Rows("tests/fixtures/values_f32.tsv")
            Dim x As Double() = Parse(f(1))
            Dim got As Single
            Select Case f(0)
                Case "reynolds"
                    got = FluidNetwork.Reynolds(CSng(x(0)), CSng(x(1)), CSng(x(2)))
                Case "darcy_friction_factor"
                    got = FluidNetwork.DarcyFrictionFactor(CSng(x(0)), CSng(x(1)))
                Case Else
                    Continue For
            End Select
            Dim expected As Double = Double.Parse(f(3), Inv)
            Dim scale As Double = Double.Parse(f(4), Inv)
            Dim k As Double = Double.Parse(f(5), Inv)
            Dim bound As Double = k * (eps * scale + 1.17549435E-38)
            Check(Math.Abs(CDbl(got) - expected) <= bound, f(0) & " " & f(1) & ": got " & got.ToString("R", Inv))
            count += 1
        Next
        Check(count >= 20, "only " & count.ToString(Inv) & " Single rows replayed")
    End Sub

    Private Sub ArrayCall()
        Dim mix As Double = FluidNetwork.NodeMix(New Double() {1, 3}, New Double() {2, 6})
        Check(Math.Abs(mix - 5.0) < 1.0E-12, "node mix was " & mix.ToString("R", Inv))
    End Sub

    Private Sub StructureCall()
        Dim t As New Tank(0, 1, 0, 2, 2)
        Dim area As Double = FluidNetwork.TankArea(t)
        Check(Math.Abs(area - Math.PI) < 0.000000000001, "area was " & area.ToString("R", Inv))
        For Each f As String() In Rows("tests/fixtures/values.tsv")
            If f(0) <> "tank_area" Then
                Continue For
            End If
            Dim x As Double() = Parse(f(1))
            Dim tank As New Tank(x(0), x(1), x(2), x(3), x(4))
            Dim expected As Double = Double.Parse(f(3), Inv)
            Dim bound As Double = Double.Parse(f(5), Inv) * (Math.BitIncrement(1.0) - 1.0) * Double.Parse(f(4), Inv)
            Check(Math.Abs(FluidNetwork.TankArea(tank) - expected) <= bound + 1.0E-300, "tank_area " & f(1))
        Next
    End Sub

    ' Exact inputs keep the plain bits and give a standard deviation of 0. The gradient follows the mpmath table.
    Private Sub MeasuredReplay()
        Dim plain As Double = FluidNetwork.Reynolds(0.01, 0.1, 0.000001)
        Dim u As Uncertain = FluidNetwork.Reynolds(Measured.Exact(0.01), Measured.Exact(0.1), Measured.Exact(0.000001))
        Check(BitConverter.DoubleToInt64Bits(u.Value) = BitConverter.DoubleToInt64Bits(plain), "exact input keeps the bits")
        Check(u.StdDev = 0.0, "exact input gives a standard deviation of 0")
        Dim count As Integer = 0
        For Each line As String In File.ReadLines("tests/data/uncertain_reference.tsv")
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Length = 0 Then
                Continue For
            End If
            Dim f As String() = line.Split(vbTab(0))
            If f(0) <> "hazen_williams_resistance" Then
                Continue For
            End If
            Dim x As Double() = Parse(f(2))
            Dim g As Double() = Parse(f(3))
            Dim r As Uncertain = FluidNetwork.HazenWilliamsResistance(Measured.Exact(x(0)), Measured.Exact(x(1)), Measured.Exact(x(2)))
            For i As Integer = 0 To g.Length - 1
                Check(Math.Abs(r.Gradient(i) - g(i)) <= 0.000001 * Math.Abs(g(i)) + 1.0E-300, "resistance gradient " & i.ToString(Inv))
            Next
            count += 1
        Next
        Check(count >= 1, "no resistance row in the reference table")
    End Sub

    Private Sub Rejected()
        Dim caught As FluidNetworkException = Nothing
        Try
            FluidNetwork.HazenWilliamsLoss(0.3, 1000.0, -1.0, 130.0)
        Catch ex As FluidNetworkException
            caught = ex
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = ErrorKind.InvalidInput, "kind was " & caught.Kind.ToString())
        Check(caught.Field = "diameter", "field was " & caught.Field)
        Dim bad As FluidNetworkException = Nothing
        Try
            Dim m As New Measured(1.0, -1.0)
        Catch ex As FluidNetworkException
            bad = ex
        End Try
        Check(bad IsNot Nothing AndAlso bad.Kind = ErrorKind.InvalidStdDev, "negative standard deviation")
    End Sub

    ' Each function name of the page is a method of the assembly.
    Private Sub PageNames()
        Dim page As String = File.ReadAllText("vb/README.md")
        Dim methods As HashSet(Of String) = GetType(FluidNetwork).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name).ToHashSet()
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(page, "^\| `(\w+)` \| `FluidNetwork\.(\w+)` \|", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(2).Value), "no method " & m.Groups(2).Value)
            count += 1
        Next
        Check(count >= 20, "the table of the page has only " & count.ToString(Inv) & " lines")
    End Sub
End Module
