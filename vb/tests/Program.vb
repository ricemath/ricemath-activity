' Copyright (c) 2026 Kevin J. Rice
Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Activity

''' <summary>Reads the numbers of one reference call.</summary>
Friend NotInheritable Class Cursor
    Private ReadOnly values As Double()
    Private position As Integer

    Friend Sub New(numbers As Double())
        values = numbers
    End Sub

    Friend Function NextD() As Double
        Dim v As Double = values(position)
        position += 1
        Return v
    End Function

    Friend Function NextS() As Single
        Return CSng(NextD())
    End Function

    Friend Function Done() As Boolean
        Return position = values.Length
    End Function

    Friend Function ArrayD() As Double()
        Dim n As Integer = CInt(NextD())
        Dim result(n - 1) As Double
        For i As Integer = 0 To n - 1
            result(i) = NextD()
        Next
        Return result
    End Function

    Friend Function ArrayS() As Single()
        Return ArrayD().Select(Function(v) CSng(v)).ToArray()
    End Function

    Friend Function RestD() As Double()
        Dim result(values.Length - position - 1) As Double
        For i As Integer = 0 To result.Length - 1
            result(i) = NextD()
        Next
        Return result
    End Function

    Friend Function InteractionD() As Interaction(Of Double)
        Dim n As Integer = CInt(NextD())
        Dim a As Double() = ArrayD()
        Dim b As Double() = ArrayD()
        Dim e As Double() = ArrayD()
        Dim f As Double() = ArrayD()
        Return New Interaction(Of Double)(n, a, b, e, f)
    End Function

    Friend Function NrtlD() As Nrtl(Of Double)
        Dim tau As Interaction(Of Double) = InteractionD()
        Return New Nrtl(Of Double)(tau, ArrayD())
    End Function
End Class

Module Program
    Private Const Sd As Double = 0.01

    Sub Check(condition As Boolean, message As String)
        If Not condition Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Function Decode(text As String) As Double()
        If text = "-" Then
            Return New Double() {}
        End If
        Return text.Split(","c).Select(Function(s) BitConverter.UInt64BitsToDouble(Convert.ToUInt64(s, 16))).ToArray()
    End Function

    Function Parse(text As String) As Double
        Return Double.Parse(text, CultureInfo.InvariantCulture)
    End Function

    ' One call of each form: numbers only (1), Single (0), array and structure (4), record (6).
    Function Call64(number As Integer, c As Cursor) As Double()
        Select Case number
            Case 1
                Return New Double() {ActivityApi.MargulesGibbsExcess(c.NextD(), c.NextD(), c.NextD())}
            Case 4
                Dim model As Interaction(Of Double) = c.InteractionD()
                Dim t As Double = c.NextD()
                Return ActivityApi.WilsonLnGamma(model, t, c.RestD())
            Case 6
                Dim model As Nrtl(Of Double) = c.NrtlD()
                Dim t As Double = c.NextD()
                Return ActivityApi.NrtlLnGamma(model, t, c.RestD())
            Case Else
                Return Nothing
        End Select
    End Function

    Function Call32(number As Integer, c As Cursor) As Double()
        If number <> 0 Then
            Return Nothing
        End If
        Dim got As Single() = ActivityApi.MargulesLnGamma(c.NextS(), c.NextS(), c.NextS())
        Return got.Select(Function(v) CDbl(v)).ToArray()
    End Function

    ' Given the reference calls, when Visual Basic replays one call of each form, then each result agrees bit for bit and each error agrees.
    Sub Replay(path As String)
        Dim covered As New HashSet(Of String)()
        Dim errors As Integer = 0
        For Each line As String In File.ReadAllLines(path)
            If line.StartsWith("END ", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim row As String() = line.Split(ControlChars.Tab)
            Dim isSingle As Boolean = row(1) = "f32"
            Dim number As Integer = Integer.Parse(row(2), CultureInfo.InvariantCulture)
            Dim wanted As Integer = Integer.Parse(row(6), CultureInfo.InvariantCulture)
            Dim cursor As New Cursor(Decode(row(4)))
            Try
                Dim got As Double() = If(isSingle, Call32(number, cursor), Call64(number, cursor))
                If got Is Nothing Then
                    Continue For
                End If
                Check(cursor.Done(), "unused input slots")
                Dim expected As Double() = Decode(row(5))
                Check(wanted = 0 AndAlso got.Length = expected.Length, "status or shape of function " & number.ToString())
                For i As Integer = 0 To got.Length - 1
                    Check(BitConverter.DoubleToInt64Bits(got(i)) = BitConverter.DoubleToInt64Bits(expected(i)),
                        "function " & number.ToString() & " " & row(1) & " case " & row(3) & " index " & i.ToString())
                Next
            Catch ex As ActivityException
                Dim field As String = If(ex.Field.Length = 0, "-", ex.Field)
                Check(CInt(ex.Kind) = wanted AndAlso field = row(7), "error of function " & number.ToString() & " case " & row(3))
                errors += 1
            End Try
            covered.Add(row(1) & ":" & number.ToString())
        Next
        For Each key As String In New String() {"f64:1", "f64:4", "f64:6", "f32:0"}
            Check(covered.Contains(key), "no reference call for " & key)
        Next
        Check(errors > 0, "no reference call with an error")
        Console.WriteLine("  replay: " & covered.Count.ToString() & " forms")
    End Sub

    ' Given input that the library rejects, when Visual Basic calls the function, then the exception has the kind and the field.
    Sub Rejected()
        Dim caught As ActivityException = Nothing
        Try
            ActivityApi.MargulesGibbsExcess(1.0, 1.0, -0.1)
        Catch ex As ActivityException
            caught = ex
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = ErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Check(caught.Field = "x1", "field " & caught.Field)
    End Sub

    Function Near(a As Double, b As Double) As Boolean
        Return Math.Abs(a - b) <= 1.0E-9 * Math.Abs(b) + 1.0E-13
    End Function

    Function Uncertain(name As String, m As Measured()) As UncertainResult()
        Select Case name
            Case "margules_ln_gamma"
                Return ActivityApi.MargulesLnGamma(m(0), m(1), m(2))
            Case "margules_ln_gamma_dx"
                Return ActivityApi.MargulesLnGammaDx(m(0), m(1), m(2))
            Case "van_laar_ln_gamma"
                Return ActivityApi.VanLaarLnGamma(m(0), m(1), m(2))
            Case "van_laar_ln_gamma_dx"
                Return ActivityApi.VanLaarLnGammaDx(m(0), m(1), m(2))
            Case "margules_gibbs_excess"
                Return New UncertainResult() {ActivityApi.MargulesGibbsExcess(m(0), m(1), m(2))}
            Case "margules_stability"
                Return New UncertainResult() {ActivityApi.MargulesStability(m(0), m(1), m(2))}
            Case "van_laar_gibbs_excess"
                Return New UncertainResult() {ActivityApi.VanLaarGibbsExcess(m(0), m(1), m(2))}
            Case "van_laar_stability"
                Return New UncertainResult() {ActivityApi.VanLaarStability(m(0), m(1), m(2))}
            Case Else
                Return Nothing
        End Select
    End Function

    ' Given the table of measured numbers, when Visual Basic calls the Measured form, then Value, StdDev and Gradient agree with it.
    Sub UncertainReplay(path As String)
        Dim seen As New HashSet(Of String)()
        For Each line As String In File.ReadAllLines(path)
            If line.Length = 0 OrElse line.StartsWith("#", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim c As String() = line.Split(ControlChars.Tab)
            Dim point As Double() = c(3).Split(","c).Select(AddressOf Parse).ToArray()
            Dim m As Measured() = point.Select(Function(v) New Measured(v, Sd)).ToArray()
            Dim results As UncertainResult() = Uncertain(c(0), m)
            If results Is Nothing Then
                Continue For
            End If
            Dim r As UncertainResult = results(Integer.Parse(c(1), CultureInfo.InvariantCulture))
            Dim grad As Double() = c(5).Split(","c).Select(AddressOf Parse).ToArray()
            Check(r.IsAvailable AndAlso r.Warnings.Count = 0, c(0) & " is available without a note")
            Check(Near(r.Value, Parse(c(4))), c(0) & " value")
            Dim variance As Double = 0.0
            For i As Integer = 0 To grad.Length - 1
                Check(Near(r.Gradient(i), grad(i)), c(0) & " gradient " & i.ToString())
                variance += grad(i) * Sd * grad(i) * Sd
            Next
            Check(Near(r.StdDev, Math.Sqrt(variance)), c(0) & " std dev")
            seen.Add(c(0))
        Next
        Check(seen.Count = 8, "functions seen: " & seen.Count.ToString())
        Dim limit As UncertainResult = ActivityApi.MargulesGibbsExcess(
            Measured.Exact(1.3), Measured.Exact(0.7), New Measured(0.995, 0.005))
        Check(limit.Warnings.Count = 1 AndAlso limit.Warnings(0).Contains("x1", StringComparison.Ordinal), "the note names x1")
    End Sub

    ' Given the page, when each function name of it is looked up, then the assembly has a method with that name.
    Sub PageNames(path As String)
        Dim methods As HashSet(Of String) = GetType(ActivityApi).GetMethods(BindingFlags.Public Or BindingFlags.Static).
            Select(Function(m) m.Name).ToHashSet()
        Dim names As New HashSet(Of String)()
        For Each line As String In File.ReadAllLines(path)
            Dim head As Match = Regex.Match(line, "^### (\w+)\s*$")
            If head.Success Then
                names.Add(head.Groups(1).Value)
            End If
            Dim cell As Match = Regex.Match(line, "^\| `(\w+)` \|")
            If cell.Success Then
                names.Add(cell.Groups(1).Value)
            End If
        Next
        Check(names.Count > 40, "function names of the page: " & names.Count.ToString())
        For Each name As String In names
            Dim pascal As String = Char.ToUpperInvariant(name(0)) & name.Substring(1)
            Check(methods.Contains(pascal), "the assembly has no method " & pascal)
        Next
    End Sub

    Function Main(args As String()) As Integer
        If args.Length <> 3 Then
            Console.Error.WriteLine("usage: tests <fixture_results.tsv> <uncertain_reference.tsv> <vb/README.md>")
            Return 2
        End If
        Dim tests As New List(Of KeyValuePair(Of String, Action))()
        tests.Add(New KeyValuePair(Of String, Action)("replay", Sub() Replay(args(0))))
        tests.Add(New KeyValuePair(Of String, Action)("rejected", AddressOf Rejected))
        tests.Add(New KeyValuePair(Of String, Action)("measured", Sub() UncertainReplay(args(1))))
        tests.Add(New KeyValuePair(Of String, Action)("page-names", Sub() PageNames(args(2))))
        Dim failed As Integer = 0
        For Each test As KeyValuePair(Of String, Action) In tests
            Try
                Dim run As Action = test.Value
                run()
                Console.WriteLine("PASS " & test.Key)
            Catch ex As Exception
                failed += 1
                Console.WriteLine("FAIL " & test.Key & ": " & ex.ToString())
            End Try
        Next
        Console.WriteLine(If(failed = 0, "Visual Basic tests PASS", "Visual Basic tests FAIL: " & failed.ToString()))
        Return If(failed = 0, 0, 1)
    End Function
End Module
