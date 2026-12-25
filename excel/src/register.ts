import { load, loadExpansion } from "../../wasm/js/fluid-channel.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as core from "./functions.ts";
import * as extra from "./expansion.ts";
import * as uncertain from "./uncertain.ts";

// The few parts of the host objects that this page uses; there is no typings package.
type ErrorCode = "invalidNumber" | "notAvailable" | "invalidValue";
interface HostError extends Error {
  readonly code: ErrorCode;
}
declare const Office: { onReady: () => Promise<unknown> };
declare const CustomFunctions: {
  associate: (id: string, fn: (...args: never[]) => unknown) => void;
  Error: new (code: ErrorCode, message?: string) => HostError;
  ErrorCode: Readonly<Record<ErrorCode, ErrorCode>>;
};

const MODULE_URL = "ricemath_fluid_channel_wasm.wasm";

const CODES: Readonly<Record<ExcelErrorCode, ErrorCode>> = {
  "#NUM!": "invalidNumber",
  "#N/A": "notAvailable",
  "#VALUE!": "invalidValue",
};

const f = { ...core, ...extra, ...uncertain };

// One map: the id in functions.json -> the function. The test keeps the two lists equal.
const FUNCTIONS: Readonly<Record<string, (...args: never[]) => unknown>> = {
  CULVERT_FULL_FLOW_LOSS: f.culvert_full_flow_loss,
  CULVERT_OUTLET_CONTROL_HEADWATER: f.culvert_outlet_control_headwater,
  CULVERT_FULL_FLOW_DISCHARGE: f.culvert_full_flow_discharge,
  CULVERT_OUTLET_CONTROL_DISCHARGE: f.culvert_outlet_control_discharge,
  FLOW_AREA: f.flow_area,
  WETTED_PERIMETER: f.wetted_perimeter,
  TOP_WIDTH: f.top_width,
  HYDRAULIC_RADIUS: f.hydraulic_radius,
  CENTROID_DEPTH: f.centroid_depth,
  FROUDE_NUMBER: f.froude_number,
  CRITICAL_DEPTH: f.critical_depth,
  SPECIFIC_ENERGY: f.specific_energy,
  ALTERNATE_DEPTH: f.alternate_depth,
  MINIMUM_SPECIFIC_ENERGY: f.minimum_specific_energy,
  ENERGY_DISCHARGE: f.energy_discharge,
  MAX_DISCHARGE_AT_ENERGY: f.max_discharge_at_energy,
  SPECIFIC_FORCE: f.specific_force,
  SEQUENT_DEPTH: f.sequent_depth,
  JUMP_HEAD_LOSS: f.jump_head_loss,
  NORMAL_DEPTH: f.normal_depth,
  CHEZY_NORMAL_DEPTH: f.chezy_normal_depth,
  FRICTION_SLOPE: f.friction_slope,
  GVF_SLOPE: f.gvf_slope,
  DIRECT_STEP_LENGTH: f.direct_step_length,
  PROFILE_CLASS: f.profile_class,
  STANDARD_STEP_DEPTH: f.standard_step_depth,
  STANDARD_STEP_PROFILE: f.standard_step_profile,
  MANNING_DISCHARGE: f.manning_discharge,
  CHEZY_DISCHARGE: f.chezy_discharge,
  CRITICAL_SLOPE: f.critical_slope,
  MANNING_ROUGHNESS: f.manning_roughness,
  CHEZY_COEFFICIENT: f.chezy_coefficient,
  MEAN_BOUNDARY_SHEAR_STRESS: f.mean_boundary_shear_stress,
  RECTANGULAR_WEIR_DISCHARGE: f.rectangular_weir_discharge,
  V_NOTCH_WEIR_DISCHARGE: f.v_notch_weir_discharge,
  BROAD_CRESTED_WEIR_DISCHARGE: f.broad_crested_weir_discharge,
  RECTANGULAR_WEIR_HEAD: f.rectangular_weir_head,
  TRAPEZOIDAL_WEIR_DISCHARGE: f.trapezoidal_weir_discharge,
  TRAPEZOIDAL_WEIR_HEAD: f.trapezoidal_weir_head,
  V_NOTCH_WEIR_HEAD: f.v_notch_weir_head,
  PARABOLA_AREA: f.parabola_area,
  PARABOLA_WETTED_PERIMETER: f.parabola_wetted_perimeter,
  PARABOLA_TOP_WIDTH: f.parabola_top_width,
  PARABOLA_HYDRAULIC_RADIUS: f.parabola_hydraulic_radius,
  COMPOUND_FLOW_AREA: f.compound_flow_area,
  COMPOUND_WETTED_PERIMETER: f.compound_wetted_perimeter,
  COMPOUND_TOP_WIDTH: f.compound_top_width,
  COMPOUND_HYDRAULIC_RADIUS: f.compound_hydraulic_radius,
  COMPOUND_CONVEYANCE_DCM: f.compound_conveyance_dcm,
  COMPOUND_CONVEYANCE_SCM: f.compound_conveyance_scm,
  SHIELDS_PARAMETER: f.shields_parameter,
  CRITICAL_SHEAR_STRESS: f.critical_shear_stress,
  BEDLOAD_MPM: f.bedload_mpm,
  BEDLOAD_EB: f.bedload_eb,
  PARABOLA_AREA_U: f.parabola_area_u,
  PARABOLA_WETTED_PERIMETER_U: f.parabola_wetted_perimeter_u,
  PARABOLA_TOP_WIDTH_U: f.parabola_top_width_u,
  PARABOLA_HYDRAULIC_RADIUS_U: f.parabola_hydraulic_radius_u,
  COMPOUND_FLOW_AREA_U: f.compound_flow_area_u,
  COMPOUND_WETTED_PERIMETER_U: f.compound_wetted_perimeter_u,
  COMPOUND_TOP_WIDTH_U: f.compound_top_width_u,
  COMPOUND_HYDRAULIC_RADIUS_U: f.compound_hydraulic_radius_u,
  COMPOUND_CONVEYANCE_DCM_U: f.compound_conveyance_dcm_u,
  COMPOUND_CONVEYANCE_SCM_U: f.compound_conveyance_scm_u,
  SHIELDS_PARAMETER_U: f.shields_parameter_u,
  CRITICAL_SHEAR_STRESS_U: f.critical_shear_stress_u,
  BEDLOAD_MPM_U: f.bedload_mpm_u,
  BEDLOAD_EB_U: f.bedload_eb_u,
  MANNING_DISCHARGE_U: f.manning_discharge_u,
  CHEZY_DISCHARGE_U: f.chezy_discharge_u,
  CRITICAL_SLOPE_U: f.critical_slope_u,
  NORMAL_DEPTH_U: f.normal_depth_u,
  CHEZY_NORMAL_DEPTH_U: f.chezy_normal_depth_u,
  FRICTION_SLOPE_U: f.friction_slope_u,
  GVF_SLOPE_U: f.gvf_slope_u,
  STANDARD_STEP_DEPTH_U: f.standard_step_depth_u,
  CULVERT_FULL_FLOW_LOSS_U: f.culvert_full_flow_loss_u,
  CULVERT_OUTLET_CONTROL_HEADWATER_U: f.culvert_outlet_control_headwater_u,
  CULVERT_FULL_FLOW_DISCHARGE_U: f.culvert_full_flow_discharge_u,
  CULVERT_OUTLET_CONTROL_DISCHARGE_U: f.culvert_outlet_control_discharge_u,
  FLOW_AREA_U: f.flow_area_u,
  WETTED_PERIMETER_U: f.wetted_perimeter_u,
  TOP_WIDTH_U: f.top_width_u,
  HYDRAULIC_RADIUS_U: f.hydraulic_radius_u,
  CENTROID_DEPTH_U: f.centroid_depth_u,
  FROUDE_NUMBER_U: f.froude_number_u,
  CRITICAL_DEPTH_U: f.critical_depth_u,
  SPECIFIC_ENERGY_U: f.specific_energy_u,
  ALTERNATE_DEPTH_U: f.alternate_depth_u,
  SPECIFIC_FORCE_U: f.specific_force_u,
  SEQUENT_DEPTH_U: f.sequent_depth_u,
  JUMP_HEAD_LOSS_U: f.jump_head_loss_u,
  RECTANGULAR_WEIR_DISCHARGE_U: f.rectangular_weir_discharge_u,
  V_NOTCH_WEIR_DISCHARGE_U: f.v_notch_weir_discharge_u,
  BROAD_CRESTED_WEIR_DISCHARGE_U: f.broad_crested_weir_discharge_u,
  RECTANGULAR_WEIR_HEAD_U: f.rectangular_weir_head_u,
  TRAPEZOIDAL_WEIR_DISCHARGE_U: f.trapezoidal_weir_discharge_u,
  TRAPEZOIDAL_WEIR_HEAD_U: f.trapezoidal_weir_head_u,
  V_NOTCH_WEIR_HEAD_U: f.v_notch_weir_head_u,
  MINIMUM_SPECIFIC_ENERGY_U: f.minimum_specific_energy_u,
  ENERGY_DISCHARGE_U: f.energy_discharge_u,
  MAX_DISCHARGE_AT_ENERGY_U: f.max_discharge_at_energy_u,
  MANNING_ROUGHNESS_U: f.manning_roughness_u,
  CHEZY_COEFFICIENT_U: f.chezy_coefficient_u,
  MEAN_BOUNDARY_SHEAR_STRESS_U: f.mean_boundary_shear_stress_u,
};

await Office.onReady();
const response = await fetch(MODULE_URL);
const bytes = await response.arrayBuffer();
setEngine(await load(bytes));
extra.setExpansion(await loadExpansion(bytes));
setErrorFactory(
  (code, message) => new CustomFunctions.Error(CustomFunctions.ErrorCode[CODES[code]], message),
);
for (const [id, fn] of Object.entries(FUNCTIONS)) {
  CustomFunctions.associate(id, fn);
}
