using System.Globalization;
using System.Runtime.InteropServices;

namespace RiceMath.FluidChannel;

/// <summary>A measured number: a nominal value and its standard deviation (zero for an exact input).</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation, in the unit of the value.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gives an exact input: the standard deviation is zero.</summary>
    public static Measured Exact(double x) => new(x, 0.0);

    /// <summary>Throws when the standard deviation is negative, infinite or NaN.</summary>
    public Measured Check()
    {
        if (!(StdDev >= 0.0) || double.IsInfinity(StdDev))
        {
            throw new FluidChannelException(ErrorKind.InvalidInput, "std_dev", "is negative, infinite or NaN", -1);
        }

        return this;
    }
}

/// <summary>A section with measured dimensions.</summary>
public readonly record struct MeasuredSection(SectionKind Kind, Measured Width, Measured BottomWidth, Measured SideSlope, Measured Diameter)
{
    /// <summary>A rectangular section.</summary>
    public static MeasuredSection Rectangle(Measured width) => new(SectionKind.Rectangular, width, default, default, default);

    /// <summary>A trapezoidal section.</summary>
    public static MeasuredSection Trapezoid(Measured bottomWidth, Measured sideSlope) => new(SectionKind.Trapezoidal, default, bottomWidth, sideSlope, default);

    /// <summary>A triangular section.</summary>
    public static MeasuredSection Triangle(Measured sideSlope) => new(SectionKind.Triangular, default, default, sideSlope, default);

    /// <summary>A circular section.</summary>
    public static MeasuredSection Circle(Measured diameter) => new(SectionKind.Circular, default, default, default, diameter);

    /// <summary>Gives the nominal section.</summary>
    public Section Nominal => new(Width.Value, BottomWidth.Value, SideSlope.Value, Diameter.Value, Kind);

    internal double[] Slots() => Kind switch
    {
        SectionKind.Rectangular => [Width.StdDev, 0.0],
        SectionKind.Trapezoidal => [BottomWidth.StdDev, SideSlope.StdDev],
        SectionKind.Triangular => [SideSlope.StdDev, 0.0],
        SectionKind.Circular => [Diameter.StdDev, 0.0],
        _ => [0.0, 0.0],
    };
}

/// <summary>Reach inputs with measured numbers.</summary>
public readonly record struct MeasuredReach(Measured Discharge, Measured N, Measured Slope, Measured K, Measured G)
{
    /// <summary>Gives the nominal reach.</summary>
    public Reach Nominal => new(Discharge.Value, N.Value, Slope.Value, K.Value, G.Value);

    internal double[] Slots() => [Discharge.StdDev, N.StdDev, Slope.StdDev, K.StdDev, G.StdDev];
}

/// <summary>A culvert with measured dimensions.</summary>
public readonly record struct MeasuredCulvert(BarrelKind Barrel, Measured Diameter, Measured Span, Measured Rise, Measured Length, Measured N, Measured EntranceLoss)
{
    /// <summary>A circular culvert.</summary>
    public static MeasuredCulvert Circular(Measured diameter, Measured length, Measured n, Measured entranceLoss) => new(BarrelKind.Circular, diameter, default, default, length, n, entranceLoss);

    /// <summary>A box culvert.</summary>
    public static MeasuredCulvert Box(Measured span, Measured rise, Measured length, Measured n, Measured entranceLoss) => new(BarrelKind.Box, default, span, rise, length, n, entranceLoss);

    /// <summary>Gives the nominal culvert.</summary>
    public Culvert Nominal => new(Diameter.Value, Span.Value, Rise.Value, Length.Value, N.Value, EntranceLoss.Value, Barrel);

    internal double[] Slots() => Barrel == BarrelKind.Box
        ? [Span.StdDev, Rise.StdDev, Length.StdDev, N.StdDev, EntranceLoss.StdDev]
        : [Diameter.StdDev, 0.0, Length.StdDev, N.StdDev, EntranceLoss.StdDev];
}

/// <summary>The result of a call with measured inputs: value, standard deviation, gradient and warnings.</summary>
public sealed class MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    private MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>Gets the warnings, for example <c>near_limit: depth</c>; empty when none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the reason why this output is unavailable; null when it is available.</summary>
    public string? Reason { get; }

    /// <summary>Tests that the output is available.</summary>
    public bool IsAvailable => Reason is null;

    /// <summary>Gets the nominal result; throws when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw Unavailable();

    /// <summary>Gets the standard deviation of the result; throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw Unavailable();

    /// <summary>Gets the partial derivatives in the order of the inputs (a section, reach or culvert gives its fields first); throws when the output is unavailable.</summary>
    public IReadOnlyList<double> Gradient => IsAvailable ? gradient : throw Unavailable();

    /// <summary>Shows the value, the standard deviation and the warnings.</summary>
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return "unavailable: " + Reason;
        }

        string text = value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + stdDev.ToString("R", CultureInfo.InvariantCulture);
        return Warnings.Count == 0 ? text : text + " (" + string.Join("; ", Warnings) + ")";
    }

    internal static unsafe MeasuredResult From(int note, double value, double stdDev, double[] gradient, string[] names)
    {
        int kind = note & 255;
        int position = (note >> 8) - 1;
        string text = Marshal.PtrToStringUTF8(Native.rm_fluidchannel_note_text(note)) ?? string.Empty;
        if (kind == 0)
        {
            return new MeasuredResult(value, stdDev, gradient, [], null);
        }

        if (kind == 2)
        {
            return new MeasuredResult(double.NaN, double.NaN, gradient, [], text);
        }

        string warning = kind == 1 && position >= 0 && position < names.Length ? "near_limit: " + names[position] : text;
        return new MeasuredResult(value, stdDev, gradient, [warning], null);
    }

    private FluidChannelException Unavailable() => new(ErrorKind.Unavailable, string.Empty, Reason ?? string.Empty, -1);
}

public static unsafe partial class FluidChannel
{
    private static string[] SectionNames(Section section) => section.Kind switch
    {
        SectionKind.Rectangular => ["width", "unused"],
        SectionKind.Trapezoidal => ["bottom_width", "side_slope"],
        SectionKind.Triangular => ["side_slope", "unused"],
        SectionKind.Circular => ["diameter", "unused"],
        _ => ["unused", "unused"],
    };

    private static string[] CulvertNames(Culvert culvert) =>
        [culvert.Barrel == BarrelKind.Box ? "span" : "diameter", culvert.Barrel == BarrelKind.Box ? "rise" : "unused", "length", "n", "entrance_loss"];

    private static string[] ReachNames(Reach reach) => ["discharge", "n", "slope", "k", "g"];

    private static void CheckLengths(ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, int n)
    {
        if (stdDev.Length != n)
        {
            throw new FluidChannelException(ErrorKind.InvalidInput, "std_dev", "needs one value for each input", -1) { Expected = (ulong)n, Found = (ulong)stdDev.Length };
        }

        if (corr.Length != 0 && corr.Length != n * n)
        {
            throw new FluidChannelException(ErrorKind.InvalidInput, "corr", "needs an empty span or n x n values", -1) { Expected = (ulong)(n * n), Found = (ulong)corr.Length };
        }
    }
}
