using System.Runtime.InteropServices;

namespace RiceMath.FluidChannel;

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_fluid_channel_capi";

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_error_kind(int code);

    [LibraryImport(Library)]
    internal static partial IntPtr rm_fluidchannel_error_kind_name(int code);

    [LibraryImport(Library)]
    internal static partial IntPtr rm_fluidchannel_version();

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_manning_discharge(in NativeSection section, double depth, double n, double slope, double k, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_manning_discharge_f32(in NativeSectionF32 section, float depth, float n, float slope, float k, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_chezy_discharge(in NativeSection section, double depth, double c, double slope, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_chezy_discharge_f32(in NativeSectionF32 section, float depth, float c, float slope, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_critical_slope(in NativeSection section, double discharge, double n, double k, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_critical_slope_f32(in NativeSectionF32 section, float discharge, float n, float k, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_normal_depth(in NativeSection section, double discharge, double n, double slope, double k, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_normal_depth_f32(in NativeSectionF32 section, float discharge, float n, float slope, float k, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_chezy_normal_depth(in NativeSection section, double discharge, double c, double slope, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_chezy_normal_depth_f32(in NativeSectionF32 section, float discharge, float c, float slope, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_friction_slope(in NativeSection section, double depth, double discharge, double n, double k, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_friction_slope_f32(in NativeSectionF32 section, float depth, float discharge, float n, float k, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_gvf_slope(in NativeSection section, double depth, double discharge, double n, double slope, double k, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_gvf_slope_f32(in NativeSectionF32 section, float depth, float discharge, float n, float slope, float k, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_standard_step_depth(in NativeSection section, in NativeReach reach, double depth, double dx, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_standard_step_depth_f32(in NativeSectionF32 section, in NativeReachF32 reach, float depth, float dx, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_direct_step_length(in NativeSection section, in NativeReach reach, double depthStart, double depthEnd, uint steps, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_direct_step_length_f32(in NativeSectionF32 section, in NativeReachF32 reach, float depthStart, float depthEnd, uint steps, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_culvert_full_flow_loss(in NativeCulvert culvert, double discharge, double k, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_culvert_full_flow_loss_f32(in NativeCulvertF32 culvert, float discharge, float k, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_culvert_outlet_control_headwater(in NativeCulvert culvert, double discharge, double k, double g, double outletDepth, double slope, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_culvert_outlet_control_headwater_f32(in NativeCulvertF32 culvert, float discharge, float k, float g, float outletDepth, float slope, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_flow_area(in NativeSection section, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_flow_area_f32(in NativeSectionF32 section, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_wetted_perimeter(in NativeSection section, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_wetted_perimeter_f32(in NativeSectionF32 section, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_top_width(in NativeSection section, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_top_width_f32(in NativeSectionF32 section, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_hydraulic_radius(in NativeSection section, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_hydraulic_radius_f32(in NativeSectionF32 section, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_centroid_depth(in NativeSection section, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_centroid_depth_f32(in NativeSectionF32 section, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_froude_number(in NativeSection section, double depth, double discharge, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_froude_number_f32(in NativeSectionF32 section, float depth, float discharge, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_critical_depth(in NativeSection section, double discharge, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_critical_depth_f32(in NativeSectionF32 section, float discharge, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_specific_energy(in NativeSection section, double depth, double discharge, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_specific_energy_f32(in NativeSectionF32 section, float depth, float discharge, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_alternate_depth(in NativeSection section, double depth, double discharge, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_alternate_depth_f32(in NativeSectionF32 section, float depth, float discharge, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_specific_force(in NativeSection section, double depth, double discharge, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_specific_force_f32(in NativeSectionF32 section, float depth, float discharge, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_sequent_depth(in NativeSection section, double depth, double discharge, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_sequent_depth_f32(in NativeSectionF32 section, float depth, float discharge, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_jump_head_loss(in NativeSection section, double depth, double discharge, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_jump_head_loss_f32(in NativeSectionF32 section, float depth, float discharge, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_rectangular_weir_discharge(double width, double head, double cd, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_rectangular_weir_discharge_f32(float width, float head, float cd, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_v_notch_weir_discharge(double angle, double head, double cd, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_v_notch_weir_discharge_f32(float angle, float head, float cd, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_broad_crested_weir_discharge(double width, double head, double cd, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_broad_crested_weir_discharge_f32(float width, float head, float cd, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_rectangular_weir_head(double width, double discharge, double cd, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_rectangular_weir_head_f32(float width, float discharge, float cd, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_culvert_full_flow_discharge(in NativeCulvert culvert, double loss, double k, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_culvert_full_flow_discharge_f32(in NativeCulvertF32 culvert, float loss, float k, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_culvert_outlet_control_discharge(in NativeCulvert culvert, double headwater, double k, double g, double outletDepth, double slope, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_culvert_outlet_control_discharge_f32(in NativeCulvertF32 culvert, float headwater, float k, float g, float outletDepth, float slope, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_minimum_specific_energy(in NativeSection section, double discharge, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_minimum_specific_energy_f32(in NativeSectionF32 section, float discharge, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_energy_discharge(in NativeSection section, double depth, double energy, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_energy_discharge_f32(in NativeSectionF32 section, float depth, float energy, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_max_discharge_at_energy(in NativeSection section, double energy, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_max_discharge_at_energy_f32(in NativeSectionF32 section, float energy, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_profile_class(in NativeSection section, double depth, double discharge, double n, double slope, double k, double g, out int result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_profile_class_f32(in NativeSectionF32 section, float depth, float discharge, float n, float slope, float k, float g, out int result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_standard_step_profile(in NativeSection section, in NativeReach reach, double depth, double* stations, nuint stationsLen, nuint depthsLen, double* result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_standard_step_profile_f32(in NativeSectionF32 section, in NativeReachF32 reach, float depth, float* stations, nuint stationsLen, nuint depthsLen, float* result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_manning_roughness(in NativeSection section, double depth, double discharge, double slope, double k, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_manning_roughness_f32(in NativeSectionF32 section, float depth, float discharge, float slope, float k, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_chezy_coefficient(in NativeSection section, double depth, double discharge, double slope, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_chezy_coefficient_f32(in NativeSectionF32 section, float depth, float discharge, float slope, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_mean_boundary_shear_stress(in NativeSection section, double depth, double slope, double density, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_mean_boundary_shear_stress_f32(in NativeSectionF32 section, float depth, float slope, float density, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_trapezoidal_weir_discharge(double width, double sideSlope, double head, double cd, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_trapezoidal_weir_discharge_f32(float width, float sideSlope, float head, float cd, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_trapezoidal_weir_head(double width, double sideSlope, double discharge, double cd, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_trapezoidal_weir_head_f32(float width, float sideSlope, float discharge, float cd, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_v_notch_weir_head(double angle, double discharge, double cd, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_v_notch_weir_head_f32(float angle, float discharge, float cd, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_parabola_area(double c, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_parabola_area_f32(float c, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_parabola_wetted_perimeter(double c, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_parabola_wetted_perimeter_f32(float c, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_parabola_top_width(double c, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_parabola_top_width_f32(float c, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_parabola_hydraulic_radius(double c, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_parabola_hydraulic_radius_f32(float c, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_flow_area(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_flow_area_f32(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_wetted_perimeter(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_wetted_perimeter_f32(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_top_width(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_top_width_f32(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_hydraulic_radius(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_hydraulic_radius_f32(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_conveyance_dcm(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, double nMain, double nPlain, double k, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_conveyance_dcm_f32(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, float nMain, float nPlain, float k, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_conveyance_scm(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, double nMain, double nPlain, double k, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_compound_conveyance_scm_f32(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, float nMain, float nPlain, float k, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_shields_parameter(double shearStress, double sedimentDensity, double waterDensity, double grainDiameter, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_shields_parameter_f32(float shearStress, float sedimentDensity, float waterDensity, float grainDiameter, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_critical_shear_stress(double criticalShields, double sedimentDensity, double waterDensity, double grainDiameter, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_critical_shear_stress_f32(float criticalShields, float sedimentDensity, float waterDensity, float grainDiameter, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_bedload_mpm(double shearStress, double criticalShields, double sedimentDensity, double waterDensity, double grainDiameter, double g, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_bedload_mpm_f32(float shearStress, float criticalShields, float sedimentDensity, float waterDensity, float grainDiameter, float g, out float result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_bedload_eb(double shearStress, double criticalShields, double sedimentDensity, double waterDensity, double grainDiameter, double g, double viscosity, out double result, out NativeDetail detail);

    [LibraryImport(Library)]
    internal static partial int rm_fluidchannel_bedload_eb_f32(float shearStress, float criticalShields, float sedimentDensity, float waterDensity, float grainDiameter, float g, float viscosity, out float result, out NativeDetail detail);
}
