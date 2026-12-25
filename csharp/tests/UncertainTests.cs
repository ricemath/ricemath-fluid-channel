using System.Globalization;
using System.Text.RegularExpressions;
using RiceMath.FluidChannel;

namespace RiceMath.FluidChannel.Tests;

internal static class UncertainTests
{
    private const double Sd = 1e-4;

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static double Number(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static MeasuredSection Section(string kind, double p1, double p2) => kind switch
    {
        "rect" => MeasuredSection.Rectangle(new Measured(p1, Sd)),
        "trap" => MeasuredSection.Trapezoid(new Measured(p1, Sd), new Measured(p2, Sd)),
        "tri" => MeasuredSection.Triangle(new Measured(p1, Sd)),
        _ => MeasuredSection.Circle(new Measured(p1, Sd)),
    };

    // Given plain calls with double and float arguments, When they compile and run, Then no overload is ambiguous and the bits are the plain bits.
    public static void PlainCallsStayPlain()
    {
        double a = FluidChannel.FlowArea(RiceMath.FluidChannel.Section.Rectangle(2.0), 1.5);
        float f = FluidChannel.FlowArea(RiceMath.FluidChannel.Section.Rectangle(2.0f), 1.5f);
        double w = FluidChannel.RectangularWeirDischarge(2.0, 0.3, 0.6, 9.81);
        float wf = FluidChannel.RectangularWeirDischarge(2.0f, 0.3f, 0.6f, 9.81f);
        Check(a == 3.0 && f == 3.0f, "plain area " + a + " " + f);
        Check(double.IsFinite(w) && float.IsFinite(wf), "plain weir");
        var m = FluidChannel.RectangularWeirDischarge(Measured.Exact(2.0), Measured.Exact(0.3), Measured.Exact(0.6), Measured.Exact(9.81));
        Check(BitConverter.DoubleToInt64Bits(m.Value) == BitConverter.DoubleToInt64Bits(w), "exact value bits");
        Check(m.StdDev == 0.0 && m.Warnings.Count == 0, "all exact gives std_dev 0");
    }

    // Given the reference table, When the overloads run, Then Value, StdDev and gradient agree with it.
    public static void Replay(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            if (line.StartsWith('#'))
            {
                continue;
            }

            string[] c = line.Split('\t');
            MeasuredResult r;
            double[] want;
            double value;
            if (c[0] is "sequent_depth" or "jump_head_loss")
            {
                var section = MeasuredSection.Rectangle(new Measured(Number(c[2]), Sd));
                var depth = new Measured(Number(c[4]), Sd);
                var q = new Measured(Number(c[5]), Sd);
                var g = new Measured(Number(c[3]), Sd);
                r = c[0] == "sequent_depth" ? FluidChannel.SequentDepth(section, depth, q, g) : FluidChannel.JumpHeadLoss(section, depth, q, g);
                want = [Number(c[6]), 0.0, Number(c[7]), Number(c[8]), Number(c[9])];
                value = Number(c[10]);
            }
            else
            {
                var section = Section(c[1], Number(c[2]), Number(c[3]));
                var depth = new Measured(Number(c[4]), Sd);
                r = c[0] switch
                {
                    "flow_area" => FluidChannel.FlowArea(section, depth),
                    "wetted_perimeter" => FluidChannel.WettedPerimeter(section, depth),
                    "top_width" => FluidChannel.TopWidth(section, depth),
                    "hydraulic_radius" => FluidChannel.HydraulicRadius(section, depth),
                    _ => FluidChannel.CentroidDepth(section, depth),
                };
                bool two = c[1] == "trap";
                want = [Number(c[5]), two ? Number(c[6]) : 0.0, Number(c[7])];
                value = Number(c[8]);
            }

            string label = line.Replace('\t', ' ');
            if (!r.IsAvailable)
            {
                continue;
            }

            Check(Math.Abs(r.Value - value) <= 1e-9 * Math.Max(1.0, Math.Abs(value)), label + ": value " + r.Value);
            double var = 0.0;
            for (int i = 0; i < want.Length; i++)
            {
                Check(Math.Abs(r.Gradient[i] - want[i]) <= 1e-9 * Math.Max(1.0, Math.Abs(want[i])), label + ": gradient " + i + " " + r.Gradient[i]);
                var += want[i] * want[i] * Sd * Sd;
            }

            if (r.Warnings.Count == 0)
            {
                Check(Math.Abs(r.StdDev - Math.Sqrt(var)) <= 1e-9 * Math.Sqrt(var), label + ": std_dev " + r.StdDev);
            }

            rows++;
        }

        Check(rows > 40, "too few rows replayed: " + rows);
    }

    // Given correlated inputs, When the Propagate method runs, Then the variance is the double sum of g u g u r.
    public static void Correlated()
    {
        double[] sd = [0.01, 0.02, 0.05];
        double[] corr = [1, 0, 0, 0, 1, 0, 0, 0, 1];
        corr[1] = corr[3] = 0.5;
        var section = RiceMath.FluidChannel.Section.Rectangle(2.0);
        var r = FluidChannel.FlowAreaPropagate(section, 0.5, sd, corr);
        double var = 0.0;
        for (int i = 0; i < 3; i++)
        {
            for (int j = 0; j < 3; j++)
            {
                var += r.Gradient[i] * r.Gradient[j] * sd[i] * sd[j] * corr[(3 * i) + j];
            }
        }

        Check(Math.Abs(r.StdDev - Math.Sqrt(var)) <= 1e-12 * Math.Sqrt(var), "variance sum " + r.StdDev);
        var e = FluidChannel.FlowAreaPropagate(section, 0.5, sd, default);
        Check(Math.Abs(e.StdDev - Math.Sqrt((r.Gradient[0] * sd[0] * r.Gradient[0] * sd[0]) + (r.Gradient[2] * sd[2] * r.Gradient[2] * sd[2]))) < 1e-12, "identity matrix");
    }

    // Given a bad standard deviation, When the call runs, Then the error names std_dev.
    public static void BadStdDev()
    {
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            try
            {
                FluidChannel.FlowArea(MeasuredSection.Rectangle(new Measured(2.0, 0.0)), new Measured(0.5, bad));
                throw new InvalidOperationException("no error for " + bad);
            }
            catch (FluidChannelException e)
            {
                Check(e.Message.Contains("std_dev", StringComparison.Ordinal) || e.Field.Contains("std_dev", StringComparison.Ordinal), "message " + e.Message);
            }

            try
            {
                new Measured(1.0, bad).Check();
                throw new InvalidOperationException("no check error for " + bad);
            }
            catch (FluidChannelException e)
            {
                Check(e.Field == "std_dev", "check field " + e.Field);
            }
        }
    }

    // Given a depth within 2 standard deviations of the limit, When the call runs, Then the full result has a near_limit warning that names the input.
    public static void NearLimit()
    {
        var r = FluidChannel.FlowArea(MeasuredSection.Circle(Measured.Exact(2.0)), new Measured(1.99, 0.05));
        Check(r.IsAvailable && double.IsFinite(r.StdDev), "result is available");
        Check(r.Warnings.Count == 1 && r.Warnings[0] == "near_limit: depth", "warnings " + string.Join(";", r.Warnings));
        Check(r.ToString().Contains("near_limit: depth", StringComparison.Ordinal), "ToString " + r);
        var far = FluidChannel.FlowArea(MeasuredSection.Circle(Measured.Exact(2.0)), new Measured(1.0, 0.05));
        Check(far.Warnings.Count == 0, "no warning far from the limit");
    }

    /// <summary>The example of csharp/README.md; the page shows this output.</summary>
    public static string ReadmeExample()
    {
        double plain = FluidChannel.FlowArea(RiceMath.FluidChannel.Section.Circle(2.0), 1.0);
        var u = FluidChannel.FlowArea(MeasuredSection.Circle(new Measured(2.0, 0.01)), new Measured(1.0, 0.02));
        var near = FluidChannel.FlowArea(MeasuredSection.Circle(Measured.Exact(2.0)), new Measured(1.99, 0.05));
        return string.Join("\n", plain.ToString("F6", CultureInfo.InvariantCulture), u.Value.ToString("F6", CultureInfo.InvariantCulture) + " +/- " + u.StdDev.ToString("F6", CultureInfo.InvariantCulture), near.Warnings[0]);
    }

    // Given csharp/README.md, When its example runs, Then the output is equal to the page.
    public static void ReadmeOutput(string root)
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        Match m = Regex.Match(readme, "<!-- uncertain-output -->\\r?\\n```text\\r?\\n(.*?)\\r?\\n```", RegexOptions.Singleline);
        Check(m.Success, "csharp/README.md has no uncertain-output block");
        Check(m.Groups[1].Value.ReplaceLineEndings("\n") == ReadmeExample(), "README output differs from: " + ReadmeExample());
    }
}
