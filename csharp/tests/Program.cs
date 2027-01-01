using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.FluidChannel;

namespace RiceMath.FluidChannel.Tests;

internal static class Program
{
    private static readonly string[] CannotCall =
    {
        "rm_fluidchannel_error_kind",
        "rm_fluidchannel_error_kind_name",
    };

    private static int failures;

    private static int Main(string[] args)
    {
        string root = FindRoot();
        if (args.Length == 1 && args[0] == "--loader-probe")
        {
            try
            {
                FluidChannel.Version();
                return 2;
            }
            catch (FluidChannelException e) when (e.Kind == ErrorKind.LibraryNotFound)
            {
                Console.WriteLine(e.Message);
                return 0;
            }
        }

        if (Environment.GetEnvironmentVariable("RICEMATH_FLUID_CHANNEL_LIB") is null)
        {
            Environment.SetEnvironmentVariable("RICEMATH_FLUID_CHANNEL_LIB", Path.Combine(root, "target", "release", "libricemath_fluid_channel_capi.so"));
        }

        Run("coverage", () => Coverage(root));
        Run("replay", () => Replay(root));
        Run("expansion tables", () => ExpansionTests.TablesAndErrors(root));
        Run("error", Errors);
        Run("uncertain plain calls", UncertainTests.PlainCallsStayPlain);
        Run("uncertain replay", () => UncertainTests.Replay(root));
        Run("uncertain correlated", UncertainTests.Correlated);
        Run("uncertain bad std_dev", UncertainTests.BadStdDev);
        Run("uncertain near_limit", UncertainTests.NearLimit);
        Run("uncertain readme", () => UncertainTests.ReadmeOutput(root));
        Run("threads", Threads);
        Run("loader", Loader);
        if (failures != 0)
        {
            Console.Error.WriteLine(failures + " test(s) failed");
            return 1;
        }

        Console.WriteLine("all C# tests passed");
        return 0;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok " + name);
        }
        catch (Exception e)
        {
            failures++;
            Console.Error.WriteLine("FAIL " + name + ": " + e.Message);
        }
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string FindRoot()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_fluidchannel.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("repository root not found");
    }

    private static string Pascal(string name)
    {
        string baseName = name.Replace("rm_fluidchannel_", string.Empty).Replace("_f32", string.Empty);
        return string.Concat(baseName.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
    }

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_fluidchannel.h"))
            + File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_fluidchannel_expansion.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var names = Regex.Matches(header, @"^(?:int32_t|const char \*)\s*(rm_fluidchannel_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        Check(names.Count > 60, "too few functions in the header: " + names.Count);
        var methods = typeof(FluidChannel).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string name in names)
        {
            // The number forms of this language come with their own task.
            if ((name.EndsWith("_ratio", StringComparison.Ordinal) || name.EndsWith("_i64", StringComparison.Ordinal))
                && methods.Any(m => m.Name == Pascal(name[..name.LastIndexOf('_')])))
            {
                continue;
            }
            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            if (CannotCall.Contains(name))
            {
                Check(readme.Contains(name, StringComparison.Ordinal), name + " has no reason in csharp/README.md");
                continue;
            }

            string method = name == "rm_fluidchannel_version" ? "Version" : Pascal(name);
            Check(
                methods.Any(m => m.Name == method && (name == "rm_fluidchannel_version" || HasFloat(m) == f32)),
                "no C# method " + method + (f32 ? " (float)" : string.Empty) + " for " + name);
        }
    }

    private static bool HasFloat(MethodInfo m)
    {
        return m.GetParameters().Any(p => p.ParameterType == typeof(float) || p.ParameterType == typeof(ReadOnlySpan<float>));
    }

    private static double Number(string text) => text switch
    {
        "nan" => double.NaN,
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    private static Section MakeSection(string[] v) => v[0] switch
    {
        "rect" => Section.Rectangle(Number(v[1])),
        "trap" => Section.Trapezoid(Number(v[1]), Number(v[2])),
        "tri" => Section.Triangle(Number(v[1])),
        "circ" => Section.Circle(Number(v[1])),
        _ => throw new InvalidOperationException("section " + v[0]),
    };

    private static object Convert(Type type, double v)
    {
        return type == typeof(float) ? (object)(float)v : v;
    }

    private static object[] Arguments(MethodInfo m, string function, string variant, string[] a)
    {
        string[] parts = variant.Split('@')[0].Split('/');
        var types = m.GetParameters().Select(p => p.ParameterType).ToArray();
        var args = new List<object>();
        int next = 0;
        if (function.StartsWith("culvert_", StringComparison.Ordinal))
        {
            double length = Number(a[1]);
            double n = Number(a[2]);
            double loss = Number(a[3]);
            args.Add(parts[0] == "box"
                ? Culvert.Box(Number(parts[1]), Number(parts[2]), length, n, loss)
                : Culvert.Circular(Number(parts[1]), length, n, loss));
            args.Add(Convert(types[1], Number(a[0])));
            next = 4;
            for (int i = 2; i < types.Length; i++)
            {
                args.Add(Convert(types[i], Number(a[next++])));
            }

            return args.ToArray();
        }

        foreach (Type t in types)
        {
            if (t == typeof(Section))
            {
                args.Add(MakeSection(parts));
            }
            else if (t == typeof(Reach))
            {
                var r = new double[5];
                for (int i = 0; i < 5; i++)
                {
                    r[i] = Number(a[next++]);
                }

                args.Add(new Reach(r[0], r[1], r[2], r[3], r[4]));
            }
            else if (t == typeof(uint))
            {
                args.Add(uint.Parse(variant.Split('@')[1], CultureInfo.InvariantCulture));
            }
            else
            {
                args.Add(Convert(t, Number(a[next++])));
            }
        }

        return args.ToArray();
    }

    private static string KindName(string fixtureKind)
    {
        return fixtureKind.Replace("_", string.Empty);
    }

    private static void ReplayFile(string file, bool f32, int[] counts)
    {
        double eps = f32 ? 1.1920928955078125e-7 : 2.220446049250313e-16;
        var methods = typeof(FluidChannel).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string line in File.ReadLines(file))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            string function = c[0];
            string[] a = c[2..10];
            string name = string.Concat(function.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
            MethodInfo m = methods.First(x => x.Name == name && HasFloat(x) == f32);
            object[] args = Arguments(m, function, c[1], a);
            string label = Path.GetFileName(file) + " " + function + " " + c[1] + " " + string.Join(",", a);
            object? result = null;
            FluidChannelException? error = null;
            try
            {
                result = m.Invoke(null, args);
            }
            catch (TargetInvocationException e) when (e.InnerException is FluidChannelException f)
            {
                error = f;
            }
            catch (ArgumentException e)
            {
                throw new InvalidOperationException(label + ": " + e.Message + " " + string.Join(",", args.Select(x => x.GetType().Name)) + " for " + m, e);
            }

            if (c[10] != "-")
            {
                string[] want = c[10].Split(':');
                Check(error != null, label + ": expected error " + c[10]);
                string kind = want[0].Replace("_", string.Empty);
                Check(string.Equals(kind, error!.Kind.ToString(), StringComparison.OrdinalIgnoreCase), label + ": kind " + error.Kind + " not " + kind);
                if (want.Length > 1)
                {
                    Check(want[1] == error.Field, label + ": field " + error.Field + " not " + want[1]);
                }

                counts[1]++;
            }
            else if (c[11] != "-")
            {
                Check(error == null, label + ": unexpected error " + error);
                double got = System.Convert.ToDouble(result, CultureInfo.InvariantCulture);
                double expected = Number(c[11]);
                double tolerance = Number(c[14]) * eps * Number(c[13]);
                Check(Math.Abs(got - expected) <= tolerance, label + ": got " + got + " expected " + expected + " tolerance " + tolerance);
                counts[0]++;
            }
        }
    }

    private static void Replay(string root)
    {
        string dir = Path.Combine(root, "tests", "fixtures");
        var counts = new int[2];
        ReplayFile(Path.Combine(dir, "values.tsv"), false, counts);
        ReplayFile(Path.Combine(dir, "values_f32.tsv"), true, counts);
        Check(counts[0] > 1000 && counts[1] > 100, "too few rows replayed: " + counts[0] + "/" + counts[1]);
        Console.WriteLine("  " + counts[0] + " values and " + counts[1] + " errors agree");
    }

    private static void Errors()
    {
        var e = Assert<FluidChannelException>(() => FluidChannel.FlowArea(Section.Rectangle(-1), 1.0));
        Check(e.Kind == ErrorKind.InvalidInput || e.Kind == ErrorKind.OutOfRange, "kind " + e.Kind);
        Check(e.Field.Length > 0, "field is empty");
        Check(e.Position == 0, "position " + e.Position);
        var e2 = Assert<FluidChannelException>(() => FluidChannel.RectangularWeirDischarge(1.0, double.NaN, 0.6, 9.81));
        Check(e2.Field.Length > 0 && e2.Reason.Length > 0, "no detail for NaN");
        double ok = FluidChannel.FlowArea(Section.Rectangle(2.0), 1.5);
        Check(Math.Abs(ok - 3.0) < 1e-12, "area " + ok);
        Check(FluidChannel.Version().Length > 0, "empty version");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no " + typeof(T).Name + " was thrown");
    }

    private static void Threads()
    {
        var bad = 0;
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            for (int i = 0; i < 2000; i++)
            {
                double width = 1.0 + t;
                double depth = 0.5 + (i % 7) * 0.1;
                double area = FluidChannel.FlowArea(Section.Rectangle(width), depth);
                if (Math.Abs(area - (width * depth)) > 1e-12)
                {
                    Interlocked.Increment(ref bad);
                }

                try
                {
                    FluidChannel.FlowArea(Section.Rectangle(-width), depth);
                    Interlocked.Increment(ref bad);
                }
                catch (FluidChannelException)
                {
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(bad == 0, bad + " wrong results in threads");
    }

    private static void Loader()
    {
        string self = typeof(Program).Assembly.Location;
        var start = new System.Diagnostics.ProcessStartInfo("dotnet", "\"" + self + "\" --loader-probe")
        {
            RedirectStandardOutput = true,
            RedirectStandardError = true,
        };
        start.Environment["RICEMATH_FLUID_CHANNEL_LIB"] = "/nonexistent/none.so";
        using var process = System.Diagnostics.Process.Start(start)!;
        string output = process.StandardOutput.ReadToEnd();
        process.WaitForExit();
        Check(process.ExitCode == 0, "loader probe exit " + process.ExitCode);
        Check(output.Contains("RICEMATH_FLUID_CHANNEL_LIB", StringComparison.Ordinal), "message names no variable: " + output);
        Check(output.Contains(".so", StringComparison.Ordinal) || output.Contains(".dll", StringComparison.Ordinal) || output.Contains(".dylib", StringComparison.Ordinal), "message names no file: " + output);
    }
}
