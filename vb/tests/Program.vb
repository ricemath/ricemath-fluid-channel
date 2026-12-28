Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.FluidChannel

' Visual Basic calls the C# assembly. Each test uses one form of call and compares with the rows
' that the C# tests replay, at the tolerance of those tests.
Module Program
    Private Const Sd As Double = 0.0001
    Private Const EpsDouble As Double = 2.220446049250313E-16
    Private Const EpsSingle As Double = 1.1920928955078125E-07

    Private Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While Not String.IsNullOrEmpty(dir)
            If File.Exists(Path.Combine(dir, "Cargo.toml")) AndAlso Directory.Exists(Path.Combine(dir, "vb")) Then
                Return dir
            End If
            dir = Path.GetDirectoryName(dir.TrimEnd(Path.DirectorySeparatorChar))
        End While
        Throw New InvalidOperationException("the root of the repository was not found")
    End Function

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function Number(text As String) As Double
        Select Case text
            Case "nan" : Return Double.NaN
            Case "inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function MakeSection(shape As String) As Section
        Dim p() As String = shape.Split("@"c)(0).Split("/"c)
        Select Case p(0)
            Case "rect" : Return Section.Rectangle(Number(p(1)))
            Case "trap" : Return Section.Trapezoid(Number(p(1)), Number(p(2)))
            Case "tri" : Return Section.Triangle(Number(p(1)))
            Case "circ" : Return Section.Circle(Number(p(1)))
            Case Else : Throw New InvalidOperationException("section " & p(0))
        End Select
    End Function

    Private Function MakeSectionSingle(shape As String) As Section
        Dim p() As String = shape.Split("@"c)(0).Split("/"c)
        Select Case p(0)
            Case "rect" : Return Section.Rectangle(CSng(Number(p(1))))
            Case "trap" : Return Section.Trapezoid(CSng(Number(p(1))), CSng(Number(p(2))))
            Case "tri" : Return Section.Triangle(CSng(Number(p(1))))
            Case "circ" : Return Section.Circle(CSng(Number(p(1))))
            Case Else : Throw New InvalidOperationException("section " & p(0))
        End Select
    End Function

    ' One plain call of the three functions that the tests use. Returns the value; the caller catches the exception.
    Private Function CallPlain(fn As String, shape As String, a() As Double, useSingle As Boolean) As Double
        Select Case fn
            Case "rectangular_weir_discharge"
                If useSingle Then
                    Return FluidChannel.RectangularWeirDischarge(CSng(a(0)), CSng(a(1)), CSng(a(2)), CSng(a(3)))
                End If
                Return FluidChannel.RectangularWeirDischarge(a(0), a(1), a(2), a(3))
            Case "flow_area"
                If useSingle Then
                    Return FluidChannel.FlowArea(MakeSectionSingle(shape), CSng(a(0)))
                End If
                Return FluidChannel.FlowArea(MakeSection(shape), a(0))
            Case "manning_discharge"
                If useSingle Then
                    Return FluidChannel.ManningDischarge(MakeSectionSingle(shape), CSng(a(0)), CSng(a(1)), CSng(a(2)), CSng(a(3)))
                End If
                Return FluidChannel.ManningDischarge(MakeSection(shape), a(0), a(1), a(2), a(3))
            Case Else
                Throw New InvalidOperationException("function " & fn)
        End Select
    End Function

    ' Replays the rows of one function from one table. Returns the number of values and of errors that agree.
    Private Sub ReplayRows(tablePath As String, useSingle As Boolean, functions As String(), counts As Integer())
        Dim eps As Double = If(useSingle, EpsSingle, EpsDouble)
        For Each line As String In File.ReadLines(tablePath)
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If
            Dim c() As String = line.Split(vbTab(0))
            If Array.IndexOf(functions, c(0)) < 0 Then
                Continue For
            End If
            Dim a(7) As Double
            For i As Integer = 0 To 7
                a(i) = If(c(2 + i) = "-", 0.0, Number(c(2 + i)))
            Next
            Dim label As String = Path.GetFileName(tablePath) & " " & c(0) & " " & c(1) & " " & String.Join(",", c, 2, 4)
            Dim result As Double = 0.0
            Dim failure As FluidChannelException = Nothing
            Try
                result = CallPlain(c(0), c(1), a, useSingle)
            Catch e As FluidChannelException
                failure = e
            End Try
            If c(10) <> "-" Then
                Dim want() As String = c(10).Split(":"c)
                Check(failure IsNot Nothing, label & ": expected error " & c(10))
                Dim kind As String = want(0).Replace("_", String.Empty)
                Check(String.Equals(kind, failure.Kind.ToString(), StringComparison.OrdinalIgnoreCase), label & ": kind " & failure.Kind.ToString() & " not " & kind)
                If want.Length > 1 Then
                    Check(want(1) = failure.Field, label & ": field " & failure.Field & " not " & want(1))
                End If
                counts(1) += 1
            ElseIf c(11) <> "-" Then
                Check(failure Is Nothing, label & ": unexpected error")
                Dim expected As Double = Number(c(11))
                Dim tolerance As Double = Number(c(14)) * eps * Number(c(13))
                Check(Math.Abs(result - expected) <= tolerance, label & ": got " & result.ToString("R", CultureInfo.InvariantCulture) & " expected " & expected.ToString("R", CultureInfo.InvariantCulture))
                counts(0) += 1
            End If
        Next
    End Sub

    Private Sub NumbersOnly(root As String)
        Dim counts(1) As Integer
        ReplayRows(Path.Combine(root, "tests", "fixtures", "values.tsv"), False, {"rectangular_weir_discharge"}, counts)
        Check(counts(0) > 5 AndAlso counts(1) > 2, "too few rows: " & counts(0) & "/" & counts(1))
        Console.WriteLine("  " & counts(0) & " values and " & counts(1) & " errors agree")
    End Sub

    Private Sub SingleForm(root As String)
        Dim counts(1) As Integer
        ReplayRows(Path.Combine(root, "tests", "fixtures", "values_f32.tsv"), True, {"rectangular_weir_discharge"}, counts)
        Check(counts(0) > 5, "too few rows: " & counts(0))
        Dim w As Single = FluidChannel.RectangularWeirDischarge(2.0F, 0.3F, 0.6F, 9.81F)
        Check(Not Single.IsNaN(w) AndAlso w > 0.0F, "Single result")
        Console.WriteLine("  " & counts(0) & " Single values agree")
    End Sub

    Private Sub StructureForm(root As String)
        Dim counts(1) As Integer
        Dim tablePath As String = Path.Combine(root, "tests", "fixtures", "values.tsv")
        ReplayRows(tablePath, False, {"flow_area", "manning_discharge"}, counts)
        Check(counts(0) > 50, "too few rows: " & counts(0))
        Console.WriteLine("  " & counts(0) & " values and " & counts(1) & " errors agree (Section)")
    End Sub

    Private Sub ArrayForm(root As String)
        ' Column a7 is the distance between stations and a8 is the number of stations; the result is the last depth.
        Dim values As Integer = 0
        Dim errors As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "data", "step_profile.tsv"))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If
            Dim c() As String = line.Split(vbTab(0))
            Dim reach As New Reach(Number(c(2)), Number(c(3)), Number(c(4)), Number(c(5)), Number(c(6)))
            Dim count As Integer = CInt(Number(c(9)))
            If count = 0 Then
                Continue For ' an empty array of stations gives the kind NullPointer in the C# assembly; the C# tests do not replay it
            End If
            Dim stations(count - 1) As Double
            For i As Integer = 0 To count - 1
                stations(i) = Number(c(8)) * (i + 1)
            Next
            Dim label As String = "step profile " & c(1) & " " & c(9)
            Dim depths() As Double = Nothing
            Dim failure As FluidChannelException = Nothing
            Try
                depths = FluidChannel.StandardStepProfile(MakeSection(c(1)), reach, Number(c(7)), stations)
            Catch e As FluidChannelException
                failure = e
            End Try
            If c(10) <> "-" Then
                Dim want() As String = c(10).Split(":"c)
                Check(failure IsNot Nothing, label & ": expected error " & c(10))
                Check(String.Equals(want(0), failure.Kind.ToString(), StringComparison.OrdinalIgnoreCase), label & ": kind " & failure.Kind.ToString())
                Check(want(1) = failure.Field, label & ": field " & failure.Field)
                errors += 1
            Else
                Check(failure Is Nothing, label & ": unexpected error")
                Check(depths.Length = count, label & ": length " & depths.Length)
                Dim tolerance As Double = Number(c(14)) * EpsDouble * Number(c(13))
                Check(Math.Abs(depths(count - 1) - Number(c(11))) <= tolerance, label & ": " & depths(count - 1).ToString("R", CultureInfo.InvariantCulture))
                values += 1
            End If
        Next
        Check(values >= 20 AndAlso errors >= 2, "too few rows: " & values & "/" & errors)
        Console.WriteLine("  " & values & " depths and " & errors & " errors of standard step profiles agree")
    End Sub

    Private Function MeasuredSectionOf(kind As String, p1 As Double, p2 As Double) As MeasuredSection
        Select Case kind
            Case "rect" : Return MeasuredSection.Rectangle(New Measured(p1, Sd))
            Case "trap" : Return MeasuredSection.Trapezoid(New Measured(p1, Sd), New Measured(p2, Sd))
            Case "tri" : Return MeasuredSection.Triangle(New Measured(p1, Sd))
            Case Else : Return MeasuredSection.Circle(New Measured(p1, Sd))
        End Select
    End Function

    Private Sub MeasuredForm(root As String)
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If line.StartsWith("#", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim c() As String = line.Split(vbTab(0))
            Dim section As MeasuredSection = MeasuredSectionOf(c(1), Number(c(2)), Number(c(3)))
            Dim depth As New Measured(Number(c(4)), Sd)
            Dim r As MeasuredResult
            Select Case c(0)
                Case "flow_area" : r = FluidChannel.FlowArea(section, depth)
                Case "wetted_perimeter" : r = FluidChannel.WettedPerimeter(section, depth)
                Case "top_width" : r = FluidChannel.TopWidth(section, depth)
                Case "hydraulic_radius" : r = FluidChannel.HydraulicRadius(section, depth)
                Case "centroid_depth" : r = FluidChannel.CentroidDepth(section, depth)
                Case Else : Continue For
            End Select
            Dim two As Boolean = c(1) = "trap"
            Dim want() As Double = {Number(c(5)), If(two, Number(c(6)), 0.0), Number(c(7))}
            Dim value As Double = Number(c(8))
            Dim label As String = line.Replace(vbTab, " ")
            If Not r.IsAvailable Then
                Continue For
            End If
            Check(Math.Abs(r.Value - value) <= 1.0E-9 * Math.Max(1.0, Math.Abs(value)), label & ": value " & r.Value.ToString("R", CultureInfo.InvariantCulture))
            Dim variance As Double = 0.0
            For i As Integer = 0 To want.Length - 1
                Check(Math.Abs(r.Gradient(i) - want(i)) <= 1.0E-9 * Math.Max(1.0, Math.Abs(want(i))), label & ": gradient " & i)
                variance += want(i) * want(i) * Sd * Sd
            Next
            If r.Warnings.Count = 0 Then
                Check(Math.Abs(r.StdDev - Math.Sqrt(variance)) <= 1.0E-9 * Math.Sqrt(variance), label & ": std dev " & r.StdDev.ToString("R", CultureInfo.InvariantCulture))
            End If
            rows += 1
        Next
        Check(rows > 20, "too few rows: " & rows)
        Dim near As MeasuredResult = FluidChannel.FlowArea(MeasuredSection.Circle(Measured.Exact(2.0)), New Measured(1.99, 0.05))
        Check(near.Warnings.Count = 1 AndAlso near.Warnings(0) = "near_limit: depth", "near_limit warning")
        Console.WriteLine("  " & rows & " measured rows agree")
    End Sub

    Private Sub RejectedInput()
        Dim caught As Boolean = False
        Try
            FluidChannel.FlowArea(Section.Rectangle(3.0), 0.0)
        Catch e As FluidChannelException
            caught = True
            Check(e.Kind = ErrorKind.InvalidInput, "kind " & e.Kind.ToString())
            Check(e.Field = "depth", "field " & e.Field)
            Check(e.Position = 1, "position " & e.Position)
            Check(e.Reason.Length > 0, "reason is empty")
        End Try
        Check(caught, "no exception for depth 0")
        Dim caughtNan As Boolean = False
        Try
            FluidChannel.RectangularWeirDischarge(1.0, Double.NaN, 0.6, 9.81)
        Catch e As FluidChannelException
            caughtNan = True
            Check(e.Field = "head", "field " & e.Field)
        End Try
        Check(caughtNan, "no exception for NaN")
        Console.WriteLine("  the exception has the kind and the field")
    End Sub

    Private Sub PageNames(root As String)
        Dim names As New HashSet(Of String)(StringComparer.Ordinal)
        For Each m As MethodInfo In GetType(FluidChannel).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            names.Add(m.Name)
        Next
        Dim seen As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(root, "vb", "README.md"))
            Dim m As Match = Regex.Match(line, "^- \*\*Call:\*\* `FluidChannel\.(\w+)\(")
            If m.Success Then
                Check(names.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", which the assembly has not")
                seen += 1
            End If
        Next
        Check(seen > 50, "the page names too few functions: " & seen)
        Console.WriteLine("  " & seen & " function names of the page exist")
    End Sub

    Private Sub Run(name As String, test As Action)
        Console.WriteLine(name)
        Try
            test()
        Catch e As Exception
            Console.Error.WriteLine("FAIL " & name & ": " & e.Message)
            failures += 1
        End Try
    End Sub

    Private failures As Integer

    Function Main(args As String()) As Integer
        Dim root As String = FindRoot()
        If Environment.GetEnvironmentVariable("RICEMATH_FLUID_CHANNEL_LIB") Is Nothing Then
            Environment.SetEnvironmentVariable("RICEMATH_FLUID_CHANNEL_LIB", Path.Combine(root, "target", "release", "libricemath_fluid_channel_capi.so"))
        End If
        Run("numbers only", Sub() NumbersOnly(root))
        Run("Single", Sub() SingleForm(root))
        Run("structure", Sub() StructureForm(root))
        Run("array", Sub() ArrayForm(root))
        Run("measured number", Sub() MeasuredForm(root))
        Run("rejected input", AddressOf RejectedInput)
        Run("names of the page", Sub() PageNames(root))
        If failures > 0 Then
            Console.Error.WriteLine(failures & " test group(s) failed")
            Return 1
        End If
        Console.WriteLine("all Visual Basic tests passed")
        Return 0
    End Function
End Module
