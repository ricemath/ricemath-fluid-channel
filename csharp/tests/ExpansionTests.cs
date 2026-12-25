using System.Globalization;
using RiceMath.FluidChannel;

namespace RiceMath.FluidChannel.Tests;

/// <summary>Parabola, compound-section and sediment methods against the tables of tests/data/.</summary>
internal static class ExpansionTests
{
    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static double Shape(string name, double[] v) => name switch
    {
        "parabola_area" => FluidChannel.ParabolaArea(v[0], v[1]),
        "parabola_wetted_perimeter" => FluidChannel.ParabolaWettedPerimeter(v[0], v[1]),
        "parabola_top_width" => FluidChannel.ParabolaTopWidth(v[0], v[1]),
        "parabola_hydraulic_radius" => FluidChannel.ParabolaHydraulicRadius(v[0], v[1]),
        "compound_flow_area" => FluidChannel.CompoundFlowArea(v[0], v[1], v[2], v[3], v[4], v[5]),
        "compound_wetted_perimeter" => FluidChannel.CompoundWettedPerimeter(v[0], v[1], v[2], v[3], v[4], v[5]),
        "compound_top_width" => FluidChannel.CompoundTopWidth(v[0], v[1], v[2], v[3], v[4], v[5]),
        "compound_hydraulic_radius" => FluidChannel.CompoundHydraulicRadius(v[0], v[1], v[2], v[3], v[4], v[5]),
        "compound_conveyance_dcm" => FluidChannel.CompoundConveyanceDcm(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8]),
        "compound_conveyance_scm" => FluidChannel.CompoundConveyanceScm(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8]),
        _ => throw new ArgumentException(name),
    };

    private static double Shape32(string name, double[] d)
    {
        float[] v = d.Select(x => (float)x).ToArray();
        return name switch
        {
            "parabola_area" => FluidChannel.ParabolaArea(v[0], v[1]),
            "parabola_wetted_perimeter" => FluidChannel.ParabolaWettedPerimeter(v[0], v[1]),
            "parabola_top_width" => FluidChannel.ParabolaTopWidth(v[0], v[1]),
            "parabola_hydraulic_radius" => FluidChannel.ParabolaHydraulicRadius(v[0], v[1]),
            "compound_flow_area" => FluidChannel.CompoundFlowArea(v[0], v[1], v[2], v[3], v[4], v[5]),
            "compound_wetted_perimeter" => FluidChannel.CompoundWettedPerimeter(v[0], v[1], v[2], v[3], v[4], v[5]),
            "compound_top_width" => FluidChannel.CompoundTopWidth(v[0], v[1], v[2], v[3], v[4], v[5]),
            "compound_hydraulic_radius" => FluidChannel.CompoundHydraulicRadius(v[0], v[1], v[2], v[3], v[4], v[5]),
            "compound_conveyance_dcm" => FluidChannel.CompoundConveyanceDcm(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8]),
            "compound_conveyance_scm" => FluidChannel.CompoundConveyanceScm(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8]),
            _ => throw new ArgumentException(name),
        };
    }

    private static double Sediment(string name, double[] v) => name switch
    {
        "shields_parameter" => FluidChannel.ShieldsParameter(v[0], v[2], v[3], v[4], v[5]),
        "critical_shear_stress" => FluidChannel.CriticalShearStress(v[1], v[2], v[3], v[4], v[5]),
        "bedload_mpm" => FluidChannel.BedloadMpm(v[0], v[1], v[2], v[3], v[4], v[5]),
        "bedload_eb" => FluidChannel.BedloadEb(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
        _ => throw new ArgumentException(name),
    };

    private static double Sediment32(string name, double[] d)
    {
        float[] v = d.Select(x => (float)x).ToArray();
        return name switch
        {
            "shields_parameter" => FluidChannel.ShieldsParameter(v[0], v[2], v[3], v[4], v[5]),
            "critical_shear_stress" => FluidChannel.CriticalShearStress(v[1], v[2], v[3], v[4], v[5]),
            "bedload_mpm" => FluidChannel.BedloadMpm(v[0], v[1], v[2], v[3], v[4], v[5]),
            "bedload_eb" => FluidChannel.BedloadEb(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
            _ => throw new ArgumentException(name),
        };
    }

    private static int Replay(string path, bool shapes)
    {
        int count = 0;
        foreach (string line in File.ReadLines(path))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] f = line.Split('\t');
            double[] v = f[1..].Select(x => x == "-" ? double.NaN : double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
            double want = v[^1];
            double got = shapes ? Shape(f[0], v) : Sediment(f[0], v);
            Check(Math.Abs(got - want) <= 1e-13 * Math.Abs(want), line + ": " + got);
            double got32 = shapes ? Shape32(f[0], v) : Sediment32(f[0], v);
            Check(Math.Abs(got32 - want) <= 2e-5 * Math.Abs(want), line + " f32: " + got32);
            count++;
        }

        return count;
    }

    private static void Rejects(Action call, string label)
    {
        try
        {
            call();
        }
        catch (FluidChannelException)
        {
            return;
        }

        throw new InvalidOperationException(label + ": no exception");
    }

    public static void TablesAndErrors(string root)
    {
        string dir = Path.Combine(root, "tests", "data");
        int shapes = Replay(Path.Combine(dir, "shapes.tsv"), true);
        int sediment = Replay(Path.Combine(dir, "sediment.tsv"), false);
        Check(shapes == 40, "shape rows: " + shapes);
        Check(sediment == 24, "sediment rows: " + sediment);
        Rejects(() => FluidChannel.ParabolaArea(1.0, -1.0), "parabola depth");
        Rejects(() => FluidChannel.CompoundFlowArea(4.0, 1.0, 1.0, -1.0, 6.0, 1.5), "left width");
        Rejects(() => FluidChannel.BedloadEb(1.0, 0.047, 2650.0, 1000.0, 0.0, 9.81, 1e-6), "grain diameter");
        Rejects(() => FluidChannel.ShieldsParameter(1.0f, 2650.0f, 1000.0f, 0.0f, 9.81f), "f32 grain diameter");
    }
}
