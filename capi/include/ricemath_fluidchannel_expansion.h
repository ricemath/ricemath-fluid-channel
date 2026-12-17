/*
 * Parabola, compound-section and sediment functions of ricemath fluid channel.
 * Result codes, detail struct and pointer rules are those of ricemath_fluidchannel.h.
 * The parabola is x = c * sqrt(y). A compound section is a trapezoidal main channel
 * (bottom_width, side_slope, bank_height) with a flat floodplain on each side
 * (left_width, right_width). k is the Manning factor. Sediment values use SI units.
 */
#ifndef RICEMATH_FLUIDCHANNEL_EXPANSION_H
#define RICEMATH_FLUIDCHANNEL_EXPANSION_H
#include "ricemath_fluidchannel.h"
#ifdef __cplusplus
extern "C" {
#endif
int32_t rm_fluidchannel_parabola_area(double c, double depth, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_parabola_area_f32(float c, float depth, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_parabola_wetted_perimeter(double c, double depth, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_parabola_wetted_perimeter_f32(float c, float depth, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_parabola_top_width(double c, double depth, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_parabola_top_width_f32(float c, float depth, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_parabola_hydraulic_radius(double c, double depth, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_parabola_hydraulic_radius_f32(float c, float depth, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_flow_area(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_flow_area_f32(float bottom_width, float side_slope, float bank_height, float left_width, float right_width, float depth, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_wetted_perimeter(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_wetted_perimeter_f32(float bottom_width, float side_slope, float bank_height, float left_width, float right_width, float depth, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_top_width(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_top_width_f32(float bottom_width, float side_slope, float bank_height, float left_width, float right_width, float depth, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_hydraulic_radius(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_hydraulic_radius_f32(float bottom_width, float side_slope, float bank_height, float left_width, float right_width, float depth, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_conveyance_dcm(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double n_main, double n_plain, double k, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_conveyance_dcm_f32(float bottom_width, float side_slope, float bank_height, float left_width, float right_width, float depth, float n_main, float n_plain, float k, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_conveyance_scm(double bottom_width, double side_slope, double bank_height, double left_width, double right_width, double depth, double n_main, double n_plain, double k, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_compound_conveyance_scm_f32(float bottom_width, float side_slope, float bank_height, float left_width, float right_width, float depth, float n_main, float n_plain, float k, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_shields_parameter(double shear_stress, double sediment_density, double water_density, double grain_diameter, double g, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_shields_parameter_f32(float shear_stress, float sediment_density, float water_density, float grain_diameter, float g, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_critical_shear_stress(double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_critical_shear_stress_f32(float critical_shields, float sediment_density, float water_density, float grain_diameter, float g, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_bedload_mpm(double shear_stress, double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_bedload_mpm_f32(float shear_stress, float critical_shields, float sediment_density, float water_density, float grain_diameter, float g, float *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_bedload_eb(double shear_stress, double critical_shields, double sediment_density, double water_density, double grain_diameter, double g, double viscosity, double *out, rm_fluidchannel_error_detail *detail);
int32_t rm_fluidchannel_bedload_eb_f32(float shear_stress, float critical_shields, float sediment_density, float water_density, float grain_diameter, float g, float viscosity, float *out, rm_fluidchannel_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
