using System.Runtime.InteropServices;

namespace RiceMath.FluidChannel;

/// <summary>Open channel hydraulics: sections, flow, depths, jumps, weirs, culverts.</summary>
public static unsafe partial class FluidChannel
{
    static FluidChannel()
    {
        Loader.Install();
    }

    /// <summary>Gives the version text of the C library.</summary>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8(Native.rm_fluidchannel_version()) ?? string.Empty;
    }

    private static void Check(int code, in NativeDetail detail)
    {
        if (code != 0)
        {
            throw FluidChannelException.From(code, in detail);
        }
    }

    /// <summary>Calls <c>rm_fluidchannel_manning_discharge</c>.</summary>
    public static double ManningDischarge(Section section, double depth, double n, double slope, double k)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_manning_discharge(in sectionNative, depth, n, slope, k, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_manning_discharge_f32</c>.</summary>
    public static float ManningDischarge(Section section, float depth, float n, float slope, float k)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_manning_discharge_f32(in sectionNative, depth, n, slope, k, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_chezy_discharge</c>.</summary>
    public static double ChezyDischarge(Section section, double depth, double c, double slope)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_chezy_discharge(in sectionNative, depth, c, slope, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_chezy_discharge_f32</c>.</summary>
    public static float ChezyDischarge(Section section, float depth, float c, float slope)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_chezy_discharge_f32(in sectionNative, depth, c, slope, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_critical_slope</c>.</summary>
    public static double CriticalSlope(Section section, double discharge, double n, double k, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_critical_slope(in sectionNative, discharge, n, k, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_critical_slope_f32</c>.</summary>
    public static float CriticalSlope(Section section, float discharge, float n, float k, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_critical_slope_f32(in sectionNative, discharge, n, k, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_normal_depth</c>.</summary>
    public static double NormalDepth(Section section, double discharge, double n, double slope, double k)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_normal_depth(in sectionNative, discharge, n, slope, k, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_normal_depth_f32</c>.</summary>
    public static float NormalDepth(Section section, float discharge, float n, float slope, float k)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_normal_depth_f32(in sectionNative, discharge, n, slope, k, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_chezy_normal_depth</c>.</summary>
    public static double ChezyNormalDepth(Section section, double discharge, double c, double slope)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_chezy_normal_depth(in sectionNative, discharge, c, slope, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_chezy_normal_depth_f32</c>.</summary>
    public static float ChezyNormalDepth(Section section, float discharge, float c, float slope)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_chezy_normal_depth_f32(in sectionNative, discharge, c, slope, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_friction_slope</c>.</summary>
    public static double FrictionSlope(Section section, double depth, double discharge, double n, double k)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_friction_slope(in sectionNative, depth, discharge, n, k, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_friction_slope_f32</c>.</summary>
    public static float FrictionSlope(Section section, float depth, float discharge, float n, float k)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_friction_slope_f32(in sectionNative, depth, discharge, n, k, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_gvf_slope</c>.</summary>
    public static double GvfSlope(Section section, double depth, double discharge, double n, double slope, double k, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_gvf_slope(in sectionNative, depth, discharge, n, slope, k, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_gvf_slope_f32</c>.</summary>
    public static float GvfSlope(Section section, float depth, float discharge, float n, float slope, float k, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_gvf_slope_f32(in sectionNative, depth, discharge, n, slope, k, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_standard_step_depth</c>.</summary>
    public static double StandardStepDepth(Section section, Reach reach, double depth, double dx)
    {
        var sectionNative = section.ToNative();
        var reachNative = reach.ToNative();
        int code = Native.rm_fluidchannel_standard_step_depth(in sectionNative, in reachNative, depth, dx, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_standard_step_depth_f32</c>.</summary>
    public static float StandardStepDepth(Section section, Reach reach, float depth, float dx)
    {
        var sectionNative = section.ToNativeF32();
        var reachNative = reach.ToNativeF32();
        int code = Native.rm_fluidchannel_standard_step_depth_f32(in sectionNative, in reachNative, depth, dx, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_direct_step_length</c>.</summary>
    public static double DirectStepLength(Section section, Reach reach, double depthStart, double depthEnd, uint steps)
    {
        var sectionNative = section.ToNative();
        var reachNative = reach.ToNative();
        int code = Native.rm_fluidchannel_direct_step_length(in sectionNative, in reachNative, depthStart, depthEnd, steps, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_direct_step_length_f32</c>.</summary>
    public static float DirectStepLength(Section section, Reach reach, float depthStart, float depthEnd, uint steps)
    {
        var sectionNative = section.ToNativeF32();
        var reachNative = reach.ToNativeF32();
        int code = Native.rm_fluidchannel_direct_step_length_f32(in sectionNative, in reachNative, depthStart, depthEnd, steps, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_culvert_full_flow_loss</c>.</summary>
    public static double CulvertFullFlowLoss(Culvert culvert, double discharge, double k, double g)
    {
        var culvertNative = culvert.ToNative();
        int code = Native.rm_fluidchannel_culvert_full_flow_loss(in culvertNative, discharge, k, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_culvert_full_flow_loss_f32</c>.</summary>
    public static float CulvertFullFlowLoss(Culvert culvert, float discharge, float k, float g)
    {
        var culvertNative = culvert.ToNativeF32();
        int code = Native.rm_fluidchannel_culvert_full_flow_loss_f32(in culvertNative, discharge, k, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_culvert_outlet_control_headwater</c>.</summary>
    public static double CulvertOutletControlHeadwater(Culvert culvert, double discharge, double k, double g, double outletDepth, double slope)
    {
        var culvertNative = culvert.ToNative();
        int code = Native.rm_fluidchannel_culvert_outlet_control_headwater(in culvertNative, discharge, k, g, outletDepth, slope, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_culvert_outlet_control_headwater_f32</c>.</summary>
    public static float CulvertOutletControlHeadwater(Culvert culvert, float discharge, float k, float g, float outletDepth, float slope)
    {
        var culvertNative = culvert.ToNativeF32();
        int code = Native.rm_fluidchannel_culvert_outlet_control_headwater_f32(in culvertNative, discharge, k, g, outletDepth, slope, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_flow_area</c>.</summary>
    public static double FlowArea(Section section, double depth)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_flow_area(in sectionNative, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_flow_area_f32</c>.</summary>
    public static float FlowArea(Section section, float depth)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_flow_area_f32(in sectionNative, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_wetted_perimeter</c>.</summary>
    public static double WettedPerimeter(Section section, double depth)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_wetted_perimeter(in sectionNative, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_wetted_perimeter_f32</c>.</summary>
    public static float WettedPerimeter(Section section, float depth)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_wetted_perimeter_f32(in sectionNative, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_top_width</c>.</summary>
    public static double TopWidth(Section section, double depth)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_top_width(in sectionNative, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_top_width_f32</c>.</summary>
    public static float TopWidth(Section section, float depth)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_top_width_f32(in sectionNative, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_hydraulic_radius</c>.</summary>
    public static double HydraulicRadius(Section section, double depth)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_hydraulic_radius(in sectionNative, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_hydraulic_radius_f32</c>.</summary>
    public static float HydraulicRadius(Section section, float depth)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_hydraulic_radius_f32(in sectionNative, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_centroid_depth</c>.</summary>
    public static double CentroidDepth(Section section, double depth)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_centroid_depth(in sectionNative, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_centroid_depth_f32</c>.</summary>
    public static float CentroidDepth(Section section, float depth)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_centroid_depth_f32(in sectionNative, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_froude_number</c>.</summary>
    public static double FroudeNumber(Section section, double depth, double discharge, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_froude_number(in sectionNative, depth, discharge, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_froude_number_f32</c>.</summary>
    public static float FroudeNumber(Section section, float depth, float discharge, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_froude_number_f32(in sectionNative, depth, discharge, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_critical_depth</c>.</summary>
    public static double CriticalDepth(Section section, double discharge, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_critical_depth(in sectionNative, discharge, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_critical_depth_f32</c>.</summary>
    public static float CriticalDepth(Section section, float discharge, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_critical_depth_f32(in sectionNative, discharge, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_specific_energy</c>.</summary>
    public static double SpecificEnergy(Section section, double depth, double discharge, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_specific_energy(in sectionNative, depth, discharge, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_specific_energy_f32</c>.</summary>
    public static float SpecificEnergy(Section section, float depth, float discharge, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_specific_energy_f32(in sectionNative, depth, discharge, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_alternate_depth</c>.</summary>
    public static double AlternateDepth(Section section, double depth, double discharge, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_alternate_depth(in sectionNative, depth, discharge, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_alternate_depth_f32</c>.</summary>
    public static float AlternateDepth(Section section, float depth, float discharge, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_alternate_depth_f32(in sectionNative, depth, discharge, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_specific_force</c>.</summary>
    public static double SpecificForce(Section section, double depth, double discharge, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_specific_force(in sectionNative, depth, discharge, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_specific_force_f32</c>.</summary>
    public static float SpecificForce(Section section, float depth, float discharge, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_specific_force_f32(in sectionNative, depth, discharge, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_sequent_depth</c>.</summary>
    public static double SequentDepth(Section section, double depth, double discharge, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_sequent_depth(in sectionNative, depth, discharge, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_sequent_depth_f32</c>.</summary>
    public static float SequentDepth(Section section, float depth, float discharge, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_sequent_depth_f32(in sectionNative, depth, discharge, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_jump_head_loss</c>.</summary>
    public static double JumpHeadLoss(Section section, double depth, double discharge, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_jump_head_loss(in sectionNative, depth, discharge, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_jump_head_loss_f32</c>.</summary>
    public static float JumpHeadLoss(Section section, float depth, float discharge, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_jump_head_loss_f32(in sectionNative, depth, discharge, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_rectangular_weir_discharge</c>.</summary>
    public static double RectangularWeirDischarge(double width, double head, double cd, double g)
    {
        int code = Native.rm_fluidchannel_rectangular_weir_discharge(width, head, cd, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_rectangular_weir_discharge_f32</c>.</summary>
    public static float RectangularWeirDischarge(float width, float head, float cd, float g)
    {
        int code = Native.rm_fluidchannel_rectangular_weir_discharge_f32(width, head, cd, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_v_notch_weir_discharge</c>.</summary>
    public static double VNotchWeirDischarge(double angle, double head, double cd, double g)
    {
        int code = Native.rm_fluidchannel_v_notch_weir_discharge(angle, head, cd, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_v_notch_weir_discharge_f32</c>.</summary>
    public static float VNotchWeirDischarge(float angle, float head, float cd, float g)
    {
        int code = Native.rm_fluidchannel_v_notch_weir_discharge_f32(angle, head, cd, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_broad_crested_weir_discharge</c>.</summary>
    public static double BroadCrestedWeirDischarge(double width, double head, double cd, double g)
    {
        int code = Native.rm_fluidchannel_broad_crested_weir_discharge(width, head, cd, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_broad_crested_weir_discharge_f32</c>.</summary>
    public static float BroadCrestedWeirDischarge(float width, float head, float cd, float g)
    {
        int code = Native.rm_fluidchannel_broad_crested_weir_discharge_f32(width, head, cd, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_rectangular_weir_head</c>.</summary>
    public static double RectangularWeirHead(double width, double discharge, double cd, double g)
    {
        int code = Native.rm_fluidchannel_rectangular_weir_head(width, discharge, cd, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_rectangular_weir_head_f32</c>.</summary>
    public static float RectangularWeirHead(float width, float discharge, float cd, float g)
    {
        int code = Native.rm_fluidchannel_rectangular_weir_head_f32(width, discharge, cd, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_culvert_full_flow_discharge</c>.</summary>
    public static double CulvertFullFlowDischarge(Culvert culvert, double loss, double k, double g)
    {
        var culvertNative = culvert.ToNative();
        int code = Native.rm_fluidchannel_culvert_full_flow_discharge(in culvertNative, loss, k, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_culvert_full_flow_discharge_f32</c>.</summary>
    public static float CulvertFullFlowDischarge(Culvert culvert, float loss, float k, float g)
    {
        var culvertNative = culvert.ToNativeF32();
        int code = Native.rm_fluidchannel_culvert_full_flow_discharge_f32(in culvertNative, loss, k, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_culvert_outlet_control_discharge</c>.</summary>
    public static double CulvertOutletControlDischarge(Culvert culvert, double headwater, double k, double g, double outletDepth, double slope)
    {
        var culvertNative = culvert.ToNative();
        int code = Native.rm_fluidchannel_culvert_outlet_control_discharge(in culvertNative, headwater, k, g, outletDepth, slope, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_culvert_outlet_control_discharge_f32</c>.</summary>
    public static float CulvertOutletControlDischarge(Culvert culvert, float headwater, float k, float g, float outletDepth, float slope)
    {
        var culvertNative = culvert.ToNativeF32();
        int code = Native.rm_fluidchannel_culvert_outlet_control_discharge_f32(in culvertNative, headwater, k, g, outletDepth, slope, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_minimum_specific_energy</c>.</summary>
    public static double MinimumSpecificEnergy(Section section, double discharge, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_minimum_specific_energy(in sectionNative, discharge, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_minimum_specific_energy_f32</c>.</summary>
    public static float MinimumSpecificEnergy(Section section, float discharge, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_minimum_specific_energy_f32(in sectionNative, discharge, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_energy_discharge</c>.</summary>
    public static double EnergyDischarge(Section section, double depth, double energy, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_energy_discharge(in sectionNative, depth, energy, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_energy_discharge_f32</c>.</summary>
    public static float EnergyDischarge(Section section, float depth, float energy, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_energy_discharge_f32(in sectionNative, depth, energy, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_max_discharge_at_energy</c>.</summary>
    public static double MaxDischargeAtEnergy(Section section, double energy, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_max_discharge_at_energy(in sectionNative, energy, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_max_discharge_at_energy_f32</c>.</summary>
    public static float MaxDischargeAtEnergy(Section section, float energy, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_max_discharge_at_energy_f32(in sectionNative, energy, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_profile_class</c>.</summary>
    public static ProfileClass ProfileClass(Section section, double depth, double discharge, double n, double slope, double k, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_profile_class(in sectionNative, depth, discharge, n, slope, k, g, out int result, out NativeDetail detail);
        Check(code, in detail);
        return (ProfileClass)(result - 1);
    }

    /// <summary>Calls <c>rm_fluidchannel_profile_class_f32</c>.</summary>
    public static ProfileClass ProfileClass(Section section, float depth, float discharge, float n, float slope, float k, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_profile_class_f32(in sectionNative, depth, discharge, n, slope, k, g, out int result, out NativeDetail detail);
        Check(code, in detail);
        return (ProfileClass)(result - 1);
    }

    /// <summary>Calls <c>rm_fluidchannel_standard_step_profile</c>.</summary>
    public static double[] StandardStepProfile(Section section, Reach reach, double depth, ReadOnlySpan<double> stations)
    {
        var sectionNative = section.ToNative();
        var reachNative = reach.ToNative();
        var values = new double[stations.Length];
        int code;
        NativeDetail detail;
        fixed (double* stationsPtr = stations)
        fixed (double* resultPtr = values)
        {
            code = Native.rm_fluidchannel_standard_step_profile(in sectionNative, in reachNative, depth, stationsPtr, (nuint)stations.Length, (nuint)stations.Length, resultPtr, out detail);
        }
        Check(code, in detail);
        return values;
    }

    /// <summary>Calls <c>rm_fluidchannel_standard_step_profile_f32</c>.</summary>
    public static float[] StandardStepProfile(Section section, Reach reach, float depth, ReadOnlySpan<float> stations)
    {
        var sectionNative = section.ToNativeF32();
        var reachNative = reach.ToNativeF32();
        var values = new float[stations.Length];
        int code;
        NativeDetail detail;
        fixed (float* stationsPtr = stations)
        fixed (float* resultPtr = values)
        {
            code = Native.rm_fluidchannel_standard_step_profile_f32(in sectionNative, in reachNative, depth, stationsPtr, (nuint)stations.Length, (nuint)stations.Length, resultPtr, out detail);
        }
        Check(code, in detail);
        return values;
    }

    /// <summary>Calls <c>rm_fluidchannel_manning_roughness</c>.</summary>
    public static double ManningRoughness(Section section, double depth, double discharge, double slope, double k)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_manning_roughness(in sectionNative, depth, discharge, slope, k, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_manning_roughness_f32</c>.</summary>
    public static float ManningRoughness(Section section, float depth, float discharge, float slope, float k)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_manning_roughness_f32(in sectionNative, depth, discharge, slope, k, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_chezy_coefficient</c>.</summary>
    public static double ChezyCoefficient(Section section, double depth, double discharge, double slope)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_chezy_coefficient(in sectionNative, depth, discharge, slope, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_chezy_coefficient_f32</c>.</summary>
    public static float ChezyCoefficient(Section section, float depth, float discharge, float slope)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_chezy_coefficient_f32(in sectionNative, depth, discharge, slope, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_mean_boundary_shear_stress</c>.</summary>
    public static double MeanBoundaryShearStress(Section section, double depth, double slope, double density, double g)
    {
        var sectionNative = section.ToNative();
        int code = Native.rm_fluidchannel_mean_boundary_shear_stress(in sectionNative, depth, slope, density, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_mean_boundary_shear_stress_f32</c>.</summary>
    public static float MeanBoundaryShearStress(Section section, float depth, float slope, float density, float g)
    {
        var sectionNative = section.ToNativeF32();
        int code = Native.rm_fluidchannel_mean_boundary_shear_stress_f32(in sectionNative, depth, slope, density, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_trapezoidal_weir_discharge</c>.</summary>
    public static double TrapezoidalWeirDischarge(double width, double sideSlope, double head, double cd, double g)
    {
        int code = Native.rm_fluidchannel_trapezoidal_weir_discharge(width, sideSlope, head, cd, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_trapezoidal_weir_discharge_f32</c>.</summary>
    public static float TrapezoidalWeirDischarge(float width, float sideSlope, float head, float cd, float g)
    {
        int code = Native.rm_fluidchannel_trapezoidal_weir_discharge_f32(width, sideSlope, head, cd, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_trapezoidal_weir_head</c>.</summary>
    public static double TrapezoidalWeirHead(double width, double sideSlope, double discharge, double cd, double g)
    {
        int code = Native.rm_fluidchannel_trapezoidal_weir_head(width, sideSlope, discharge, cd, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_trapezoidal_weir_head_f32</c>.</summary>
    public static float TrapezoidalWeirHead(float width, float sideSlope, float discharge, float cd, float g)
    {
        int code = Native.rm_fluidchannel_trapezoidal_weir_head_f32(width, sideSlope, discharge, cd, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_v_notch_weir_head</c>.</summary>
    public static double VNotchWeirHead(double angle, double discharge, double cd, double g)
    {
        int code = Native.rm_fluidchannel_v_notch_weir_head(angle, discharge, cd, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_v_notch_weir_head_f32</c>.</summary>
    public static float VNotchWeirHead(float angle, float discharge, float cd, float g)
    {
        int code = Native.rm_fluidchannel_v_notch_weir_head_f32(angle, discharge, cd, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_parabola_area</c>.</summary>
    public static double ParabolaArea(double c, double depth)
    {
        int code = Native.rm_fluidchannel_parabola_area(c, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_parabola_area_f32</c>.</summary>
    public static float ParabolaArea(float c, float depth)
    {
        int code = Native.rm_fluidchannel_parabola_area_f32(c, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_parabola_wetted_perimeter</c>.</summary>
    public static double ParabolaWettedPerimeter(double c, double depth)
    {
        int code = Native.rm_fluidchannel_parabola_wetted_perimeter(c, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_parabola_wetted_perimeter_f32</c>.</summary>
    public static float ParabolaWettedPerimeter(float c, float depth)
    {
        int code = Native.rm_fluidchannel_parabola_wetted_perimeter_f32(c, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_parabola_top_width</c>.</summary>
    public static double ParabolaTopWidth(double c, double depth)
    {
        int code = Native.rm_fluidchannel_parabola_top_width(c, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_parabola_top_width_f32</c>.</summary>
    public static float ParabolaTopWidth(float c, float depth)
    {
        int code = Native.rm_fluidchannel_parabola_top_width_f32(c, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_parabola_hydraulic_radius</c>.</summary>
    public static double ParabolaHydraulicRadius(double c, double depth)
    {
        int code = Native.rm_fluidchannel_parabola_hydraulic_radius(c, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_parabola_hydraulic_radius_f32</c>.</summary>
    public static float ParabolaHydraulicRadius(float c, float depth)
    {
        int code = Native.rm_fluidchannel_parabola_hydraulic_radius_f32(c, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_flow_area</c>.</summary>
    public static double CompoundFlowArea(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth)
    {
        int code = Native.rm_fluidchannel_compound_flow_area(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_flow_area_f32</c>.</summary>
    public static float CompoundFlowArea(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth)
    {
        int code = Native.rm_fluidchannel_compound_flow_area_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_wetted_perimeter</c>.</summary>
    public static double CompoundWettedPerimeter(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth)
    {
        int code = Native.rm_fluidchannel_compound_wetted_perimeter(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_wetted_perimeter_f32</c>.</summary>
    public static float CompoundWettedPerimeter(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth)
    {
        int code = Native.rm_fluidchannel_compound_wetted_perimeter_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_top_width</c>.</summary>
    public static double CompoundTopWidth(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth)
    {
        int code = Native.rm_fluidchannel_compound_top_width(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_top_width_f32</c>.</summary>
    public static float CompoundTopWidth(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth)
    {
        int code = Native.rm_fluidchannel_compound_top_width_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_hydraulic_radius</c>.</summary>
    public static double CompoundHydraulicRadius(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth)
    {
        int code = Native.rm_fluidchannel_compound_hydraulic_radius(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_hydraulic_radius_f32</c>.</summary>
    public static float CompoundHydraulicRadius(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth)
    {
        int code = Native.rm_fluidchannel_compound_hydraulic_radius_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_conveyance_dcm</c>.</summary>
    public static double CompoundConveyanceDcm(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, double nMain, double nPlain, double k)
    {
        int code = Native.rm_fluidchannel_compound_conveyance_dcm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_conveyance_dcm_f32</c>.</summary>
    public static float CompoundConveyanceDcm(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, float nMain, float nPlain, float k)
    {
        int code = Native.rm_fluidchannel_compound_conveyance_dcm_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_conveyance_scm</c>.</summary>
    public static double CompoundConveyanceScm(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, double nMain, double nPlain, double k)
    {
        int code = Native.rm_fluidchannel_compound_conveyance_scm(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_compound_conveyance_scm_f32</c>.</summary>
    public static float CompoundConveyanceScm(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, float nMain, float nPlain, float k)
    {
        int code = Native.rm_fluidchannel_compound_conveyance_scm_f32(bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_shields_parameter</c>.</summary>
    public static double ShieldsParameter(double shearStress, double sedimentDensity, double waterDensity, double grainDiameter, double g)
    {
        int code = Native.rm_fluidchannel_shields_parameter(shearStress, sedimentDensity, waterDensity, grainDiameter, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_shields_parameter_f32</c>.</summary>
    public static float ShieldsParameter(float shearStress, float sedimentDensity, float waterDensity, float grainDiameter, float g)
    {
        int code = Native.rm_fluidchannel_shields_parameter_f32(shearStress, sedimentDensity, waterDensity, grainDiameter, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_critical_shear_stress</c>.</summary>
    public static double CriticalShearStress(double criticalShields, double sedimentDensity, double waterDensity, double grainDiameter, double g)
    {
        int code = Native.rm_fluidchannel_critical_shear_stress(criticalShields, sedimentDensity, waterDensity, grainDiameter, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_critical_shear_stress_f32</c>.</summary>
    public static float CriticalShearStress(float criticalShields, float sedimentDensity, float waterDensity, float grainDiameter, float g)
    {
        int code = Native.rm_fluidchannel_critical_shear_stress_f32(criticalShields, sedimentDensity, waterDensity, grainDiameter, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_bedload_mpm</c>.</summary>
    public static double BedloadMpm(double shearStress, double criticalShields, double sedimentDensity, double waterDensity, double grainDiameter, double g)
    {
        int code = Native.rm_fluidchannel_bedload_mpm(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_bedload_mpm_f32</c>.</summary>
    public static float BedloadMpm(float shearStress, float criticalShields, float sedimentDensity, float waterDensity, float grainDiameter, float g)
    {
        int code = Native.rm_fluidchannel_bedload_mpm_f32(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_bedload_eb</c>.</summary>
    public static double BedloadEb(double shearStress, double criticalShields, double sedimentDensity, double waterDensity, double grainDiameter, double g, double viscosity)
    {
        int code = Native.rm_fluidchannel_bedload_eb(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity, out double result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_fluidchannel_bedload_eb_f32</c>.</summary>
    public static float BedloadEb(float shearStress, float criticalShields, float sedimentDensity, float waterDensity, float grainDiameter, float g, float viscosity)
    {
        int code = Native.rm_fluidchannel_bedload_eb_f32(shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity, out float result, out NativeDetail detail);
        Check(code, in detail);
        return result;
    }
}
