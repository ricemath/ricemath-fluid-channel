using System.Runtime.InteropServices;

namespace RiceMath.FluidChannel;

/// <summary>The shape of a channel section.</summary>
public enum SectionKind
{
    /// <summary>Rectangle: reads <c>Width</c>.</summary>
    Rectangular = 0,

    /// <summary>Trapezoid: reads <c>BottomWidth</c> and <c>SideSlope</c>.</summary>
    Trapezoidal = 1,

    /// <summary>Triangle: reads <c>SideSlope</c>.</summary>
    Triangular = 2,

    /// <summary>Circle: reads <c>Diameter</c>.</summary>
    Circular = 3,
}

/// <summary>The shape of a culvert barrel.</summary>
public enum BarrelKind
{
    /// <summary>Round barrel: reads <c>Diameter</c>.</summary>
    Circular = 0,

    /// <summary>Box barrel: reads <c>Span</c> and <c>Rise</c>.</summary>
    Box = 1,
}

/// <summary>The class of a water surface profile.</summary>
public enum ProfileClass
{
    /// <summary>Profile M1.</summary>
    M1,

    /// <summary>Profile M2.</summary>
    M2,

    /// <summary>Profile M3.</summary>
    M3,

    /// <summary>Profile S1.</summary>
    S1,

    /// <summary>Profile S2.</summary>
    S2,

    /// <summary>Profile S3.</summary>
    S3,

    /// <summary>Profile C1.</summary>
    C1,

    /// <summary>Profile C3.</summary>
    C3,

    /// <summary>Profile H2.</summary>
    H2,

    /// <summary>Profile H3.</summary>
    H3,

    /// <summary>Profile A2.</summary>
    A2,

    /// <summary>Profile A3.</summary>
    A3,
}

/// <summary>A channel cross section. Use the factory methods.</summary>
/// <param name="Width">Width of a rectangle.</param>
/// <param name="BottomWidth">Bottom width of a trapezoid.</param>
/// <param name="SideSlope">Side slope (horizontal run per unit rise).</param>
/// <param name="Diameter">Diameter of a circle.</param>
/// <param name="Kind">The shape.</param>
public readonly record struct Section(double Width, double BottomWidth, double SideSlope, double Diameter, SectionKind Kind)
{
    /// <summary>A rectangle of the given width.</summary>
    /// <param name="width">The width.</param>
    /// <returns>The section.</returns>
    public static Section Rectangle(double width) => new(width, 0, 0, 0, SectionKind.Rectangular);

    /// <summary>A trapezoid of the given bottom width and side slope.</summary>
    /// <param name="bottomWidth">The bottom width.</param>
    /// <param name="sideSlope">The side slope.</param>
    /// <returns>The section.</returns>
    public static Section Trapezoid(double bottomWidth, double sideSlope) => new(0, bottomWidth, sideSlope, 0, SectionKind.Trapezoidal);

    /// <summary>A triangle of the given side slope.</summary>
    /// <param name="sideSlope">The side slope.</param>
    /// <returns>The section.</returns>
    public static Section Triangle(double sideSlope) => new(0, 0, sideSlope, 0, SectionKind.Triangular);

    /// <summary>A circular pipe of the given diameter.</summary>
    /// <param name="diameter">The diameter.</param>
    /// <returns>The section.</returns>
    public static Section Circle(double diameter) => new(0, 0, 0, diameter, SectionKind.Circular);

    internal NativeSection ToNative() => new(Width, BottomWidth, SideSlope, Diameter, (int)Kind);

    internal NativeSectionF32 ToNativeF32() => new((float)Width, (float)BottomWidth, (float)SideSlope, (float)Diameter, (int)Kind);
}

/// <summary>The reach inputs of a water surface profile.</summary>
/// <param name="Discharge">Flow rate.</param>
/// <param name="N">Manning roughness.</param>
/// <param name="Slope">Bed slope.</param>
/// <param name="K">Manning unit factor.</param>
/// <param name="G">Gravity.</param>
public readonly record struct Reach(double Discharge, double N, double Slope, double K, double G)
{
    internal NativeReach ToNative() => new(Discharge, N, Slope, K, G);

    internal NativeReachF32 ToNativeF32() => new((float)Discharge, (float)N, (float)Slope, (float)K, (float)G);
}

/// <summary>A culvert. Use the factory methods.</summary>
/// <param name="Diameter">Diameter of a round barrel.</param>
/// <param name="Span">Span of a box barrel.</param>
/// <param name="Rise">Rise of a box barrel.</param>
/// <param name="Length">Barrel length.</param>
/// <param name="N">Manning roughness.</param>
/// <param name="EntranceLoss">Entrance loss coefficient.</param>
/// <param name="Barrel">The barrel shape.</param>
public readonly record struct Culvert(double Diameter, double Span, double Rise, double Length, double N, double EntranceLoss, BarrelKind Barrel)
{
    /// <summary>A round culvert.</summary>
    /// <param name="diameter">The diameter.</param>
    /// <param name="length">The length.</param>
    /// <param name="n">Manning roughness.</param>
    /// <param name="entranceLoss">Entrance loss coefficient.</param>
    /// <returns>The culvert.</returns>
    public static Culvert Circular(double diameter, double length, double n, double entranceLoss) => new(diameter, 0, 0, length, n, entranceLoss, BarrelKind.Circular);

    /// <summary>A box culvert.</summary>
    /// <param name="span">The span.</param>
    /// <param name="rise">The rise.</param>
    /// <param name="length">The length.</param>
    /// <param name="n">Manning roughness.</param>
    /// <param name="entranceLoss">Entrance loss coefficient.</param>
    /// <returns>The culvert.</returns>
    public static Culvert Box(double span, double rise, double length, double n, double entranceLoss) => new(0, span, rise, length, n, entranceLoss, BarrelKind.Box);

    internal NativeCulvert ToNative() => new(Diameter, Span, Rise, Length, N, EntranceLoss, (int)Barrel);

    internal NativeCulvertF32 ToNativeF32() => new((float)Diameter, (float)Span, (float)Rise, (float)Length, (float)N, (float)EntranceLoss, (int)Barrel);
}

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct NativeSection(double Width, double BottomWidth, double SideSlope, double Diameter, int Kind);

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct NativeSectionF32(float Width, float BottomWidth, float SideSlope, float Diameter, int Kind);

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct NativeReach(double Discharge, double N, double Slope, double K, double G);

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct NativeReachF32(float Discharge, float N, float Slope, float K, float G);

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct NativeCulvert(double Diameter, double Span, double Rise, double Length, double N, double EntranceLoss, int Barrel);

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct NativeCulvertF32(float Diameter, float Span, float Rise, float Length, float N, float EntranceLoss, int Barrel);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}
