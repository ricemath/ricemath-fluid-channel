import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-channel.js";
import { engine, ExcelError, setEngine } from "../src/engine.ts";
import {
  culvert_full_flow_discharge,
  culvert_full_flow_loss,
  culvert_outlet_control_discharge,
  culvert_outlet_control_headwater,
} from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_FLUID_CHANNEL_WASM;

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test("functions of the culvert row equal the wrapper bit for bit", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  const wrapper = await load(readFileSync(wasmPath));
  setEngine(wrapper);
  const f64 = wrapper.f64;
  const circle = {
    diameter: 1.2,
    span: 0,
    rise: 0,
    length: 30,
    n: 0.013,
    entrance_loss: 0.5,
    barrel: 0,
  };
  const range = [[1.2, 0, 0, 30, 0.013, 0.5, 0]];
  const same = (a: number, b: number): void => {
    assert.ok(Object.is(a, b), `${String(a)} is not ${String(b)}`);
  };
  same(culvert_full_flow_loss(range, 2, 1, 9.81), f64.culvertFullFlowLoss(circle, 2, 1, 9.81));
  same(
    culvert_outlet_control_headwater(range, 2, 1, 9.81, 0.4, 0.01),
    f64.culvertOutletControlHeadwater(circle, 2, 1, 9.81, 0.4, 0.01),
  );
  same(
    culvert_full_flow_discharge(range, 0.3, 1, 9.81),
    f64.culvertFullFlowDischarge(circle, 0.3, 1, 9.81),
  );
  same(
    culvert_outlet_control_discharge(range, 1.5, 1, 9.81, 0.4, 0.01),
    f64.culvertOutletControlDischarge(circle, 1.5, 1, 9.81, 0.4, 0.01),
  );
});

await test("one invalid input throws #NUM! naming the input", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  setEngine(await load(readFileSync(wasmPath)));
  assert.throws(
    () => culvert_full_flow_loss([[1.2, 0, 0, 30, 0.013, 0.5, 0]], 2, -1, 9.81),
    (error: unknown): boolean =>
      error instanceof ExcelError && error.code === "#NUM!" && error.message.includes("k"),
  );
});
