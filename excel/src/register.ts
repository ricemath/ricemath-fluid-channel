import { load } from "../../wasm/js/fluid-channel.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as f from "./functions.ts";

// The few parts of the host objects that this page uses; there is no typings package.
type ErrorCode = "invalidNumber" | "notAvailable" | "invalidValue";
interface HostError extends Error {
  readonly code: ErrorCode;
}
declare const Office: { onReady: (callback: () => void) => Promise<unknown> };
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
};

await Office.onReady(async () => {
  const response = await fetch(MODULE_URL);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory(
    (code, message) => new CustomFunctions.Error(CustomFunctions.ErrorCode[CODES[code]], message),
  );
  for (const [id, fn] of Object.entries(FUNCTIONS)) {
    CustomFunctions.associate(id, fn);
  }
});
