#ifndef TYPE_S2
#define ARGS_SECTION XLOPER12 *input, double depth
#define ARGS_LOSS XLOPER12 *input, double discharge, double k, double g
#define ARGS_HEAD ARGS_LOSS, double outlet_depth, double slope
#define ARGS_S2 XLOPER12 *input, double a, double b
#define PASS_S2 input, a, b
#define TYPE_S2 "QQBB$"
#define ARGS_S3 XLOPER12 *input, double a, double b, double c
#define PASS_S3 input, a, b, c
#define TYPE_S3 "QQBBB$"
#define ARGS_S4 XLOPER12 *input, double a, double b, double c, double d
#define PASS_S4 input, a, b, c, d
#define TYPE_S4 "QQBBBB$"
#define ARGS_S6 XLOPER12 *input, double a, double b, double c, double d, double e, double f
#define PASS_S6 input, a, b, c, d, e, f
#define TYPE_S6 "QQBBBBBB$"
#define ARGS_STEP XLOPER12 *input, double a, double b, double c, double d, double e, double f, double h
#define PASS_STEP input, a, b, c, d, e, f, h
#define TYPE_STEP "QQBBBBBBB$"
#define ARGS_DIRECT XLOPER12 *input, double a, double b, double c, double d, double e, XLOPER12 *depths, double steps
#define PASS_DIRECT input, a, b, c, d, e, depths, steps
#define TYPE_DIRECT "QQBBBBBQB$"
#define ARGS_PROFILE XLOPER12 *input, double a, double b, double c, double d, double e, double depth, XLOPER12 *stations
#define PASS_PROFILE input, a, b, c, d, e, depth, stations
#define TYPE_PROFILE "QQBBBBBBQ$"
#define ARGS_WEIR double a, double b, double c, double d
#define PASS_WEIR a, b, c, d
#define TYPE_WEIR "QBBBB$"
#define ARGS_WEIR5 double a, double b, double c, double d, double e
#define PASS_WEIR5 a, b, c, d, e
#define TYPE_WEIR5 "QBBBBB$"
#endif
UDF(culvert_full_flow_loss, CULVERT_FULL_FLOW_LOSS, LOSS, "Full-barrel loss (length); culvert: diameter,span,rise,length,n,entrance_loss,barrel; discharge (volume/time),k,g (length/time^2).")
UDF(culvert_outlet_control_headwater, CULVERT_OUTLET_CONTROL_HEADWATER, HEAD, "Headwater (length); culvert: diameter,span,rise,length,n,entrance_loss,barrel; discharge (volume/time),k,g (length/time^2),outlet_depth (length),slope (dimensionless).")
UDF(flow_area, FLOW_AREA, SECTION, "Area (length^2); section: width,bottom_width,side_slope,diameter,kind; depth (length).")
UDF(wetted_perimeter, WETTED_PERIMETER, SECTION, "Wetted perimeter (length); section: width,bottom_width,side_slope,diameter,kind; depth (length).")
UDF(manning_discharge, MANNING_DISCHARGE, S4, "manning discharge; section, depth, n, slope, k; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(chezy_discharge, CHEZY_DISCHARGE, S3, "chezy discharge; section, depth, c, slope; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(critical_slope, CRITICAL_SLOPE, S4, "critical slope; section, discharge, n, k, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(normal_depth, NORMAL_DEPTH, S4, "normal depth; section, discharge, n, slope, k; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(chezy_normal_depth, CHEZY_NORMAL_DEPTH, S3, "chezy normal depth; section, discharge, c, slope; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(friction_slope, FRICTION_SLOPE, S4, "friction slope; section, depth, discharge, n, k; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(gvf_slope, GVF_SLOPE, S6, "gvf slope; section, depth, discharge, n, slope, k, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(standard_step_depth, STANDARD_STEP_DEPTH, STEP, "standard step depth; section, reach, depth, dx; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(direct_step_length, DIRECT_STEP_LENGTH, DIRECT, "direct step length; section, reach, depth_start, depth_end, steps; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(standard_step_profile, STANDARD_STEP_PROFILE, PROFILE, "standard step profile; section, reach, depth; stations: a range of distances (one column), gives the depth at each station as a column; length L, discharge L^3/T, g L/T^2, angle rad; consistent units. At most 256 stations.")
UDF(top_width, TOP_WIDTH, SECTION, "top width; section, depth; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(hydraulic_radius, HYDRAULIC_RADIUS, SECTION, "hydraulic radius; section, depth; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(centroid_depth, CENTROID_DEPTH, SECTION, "centroid depth; section, depth; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(froude_number, FROUDE_NUMBER, S3, "froude number; section, depth, discharge, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(critical_depth, CRITICAL_DEPTH, S2, "critical depth; section, discharge, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(specific_energy, SPECIFIC_ENERGY, S3, "specific energy; section, depth, discharge, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(alternate_depth, ALTERNATE_DEPTH, S3, "alternate depth; section, depth, discharge, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(specific_force, SPECIFIC_FORCE, S3, "specific force; section, depth, discharge, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(sequent_depth, SEQUENT_DEPTH, S3, "sequent depth; section, depth, discharge, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(jump_head_loss, JUMP_HEAD_LOSS, S3, "jump head loss; section, depth, discharge, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(rectangular_weir_discharge, RECTANGULAR_WEIR_DISCHARGE, WEIR, "rectangular weir discharge; width, head, cd, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(v_notch_weir_discharge, V_NOTCH_WEIR_DISCHARGE, WEIR, "v notch weir discharge; angle, head, cd, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(broad_crested_weir_discharge, BROAD_CRESTED_WEIR_DISCHARGE, WEIR, "broad crested weir discharge; width, head, cd, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(rectangular_weir_head, RECTANGULAR_WEIR_HEAD, WEIR, "rectangular weir head; width, discharge, cd, g; length L, discharge L^3/T, g L/T^2, angle rad; consistent units.")
UDF(culvert_full_flow_discharge, CULVERT_FULL_FLOW_DISCHARGE, LOSS, "Full-barrel discharge (volume/time); culvert: diameter,span,rise,length,n,entrance_loss,barrel; head loss (length),k,g (length/time^2).")
UDF(culvert_outlet_control_discharge, CULVERT_OUTLET_CONTROL_DISCHARGE, HEAD, "Outlet-control discharge (volume/time); culvert: diameter,span,rise,length,n,entrance_loss,barrel; headwater (length),k,g (length/time^2),outlet_depth (length),slope (dimensionless).")
UDF(minimum_specific_energy, MINIMUM_SPECIFIC_ENERGY, S2, "Minimum specific energy (length); section: width,bottom_width,side_slope,diameter,kind; discharge (volume/time), g (length/time^2).")
UDF(energy_discharge, ENERGY_DISCHARGE, S3, "Discharge at a given energy and depth (volume/time); section: width,bottom_width,side_slope,diameter,kind; depth (length), energy (length), g (length/time^2).")
UDF(max_discharge_at_energy, MAX_DISCHARGE_AT_ENERGY, S2, "Largest discharge at an energy (volume/time); section: width,bottom_width,side_slope,diameter,kind; energy (length), g (length/time^2).")
UDF(manning_roughness, MANNING_ROUGHNESS, S4, "Manning roughness n; section: width,bottom_width,side_slope,diameter,kind; depth (length), discharge (volume/time), slope (dimensionless), k.")
UDF(chezy_coefficient, CHEZY_COEFFICIENT, S3, "Chezy coefficient (length^(1/2)/time); section: width,bottom_width,side_slope,diameter,kind; depth (length), discharge (volume/time), slope (dimensionless).")
UDF(mean_boundary_shear_stress, MEAN_BOUNDARY_SHEAR_STRESS, S4, "Mean boundary shear stress (force/area); section: width,bottom_width,side_slope,diameter,kind; depth (length), slope (dimensionless), density (mass/volume), g (length/time^2).")
UDF(trapezoidal_weir_discharge, TRAPEZOIDAL_WEIR_DISCHARGE, WEIR5, "Trapezoidal weir discharge (volume/time); bottom width (length), side_slope, head (length), cd, g (length/time^2).")
UDF(trapezoidal_weir_head, TRAPEZOIDAL_WEIR_HEAD, WEIR5, "Trapezoidal weir head (length); bottom width (length), side_slope, discharge (volume/time), cd, g (length/time^2).")
UDF(v_notch_weir_head, V_NOTCH_WEIR_HEAD, WEIR, "V-notch weir head (length); angle (rad), discharge (volume/time), cd, g (length/time^2).")
