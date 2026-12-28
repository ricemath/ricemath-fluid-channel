Imports RiceMath.FluidChannel

Module Example
    Sub Main()
        Dim section As Section = Section.Rectangle(3.0)
        Dim discharge As Double = FluidChannel.ManningDischarge(section, 1.0, 0.03, 0.001, 1.0)
        Dim normal As Double = FluidChannel.NormalDepth(section, discharge, 0.03, 0.001, 1.0)
        Dim critical As Double = FluidChannel.CriticalDepth(section, discharge, 9.80665)
        Console.WriteLine("discharge: " & discharge.ToString("F4") & " m^3/s")
        Console.WriteLine("normal depth: " & normal.ToString("F4") & " m")
        Console.WriteLine("critical depth: " & critical.ToString("F4") & " m")
    End Sub
End Module
