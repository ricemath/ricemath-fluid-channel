import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/fluid-channel.js";
import { ExcelError, setEngine } from "../src/engine.ts";
import {
  culvert_full_flow_loss,
  flow_area,
  froude_number,
  manning_discharge,
  rectangular_weir_discharge,
} from "../src/functions.ts";

type Cell = () => number;

/** Shows a number as Excel shows it with 12 significant digits. */
function show(value: number): string {
  return String(Number(value.toPrecision(12)));
}

/** Evaluates one cell: a number, or the error code with its hover message. */
function evaluate(cell: Cell): string {
  try {
    return show(cell());
  } catch (error) {
    if (error instanceof ExcelError) {
      return `${error.code} (${error.message})`;
    }
    throw error;
  }
}

const modulePath = process.argv[2];
if (modulePath === undefined) {
  throw new Error("usage: node --experimental-strip-types example.ts <module.wasm>");
}
setEngine(await load(readFileSync(modulePath)));

const trapezoid = [[0, 2, 1.5, 0, 1]];
const rows: [string, Cell][] = [
  ["=FLUIDCHANNEL.FLOW_AREA(A1:E1, 1.2)", (): number => flow_area(trapezoid, 1.2)],
  [
    "=FLUIDCHANNEL.FROUDE_NUMBER(A1:E1, 1.2, 6, 9.81)",
    (): number => froude_number(trapezoid, 1.2, 6, 9.81),
  ],
  [
    "=FLUIDCHANNEL.MANNING_DISCHARGE(A1:E1, 1.2, 0.014, 0.001, 1)",
    (): number => manning_discharge(trapezoid, 1.2, 0.014, 0.001, 1),
  ],
  [
    "=FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE(2, 0.3, 0.62, 9.81)",
    (): number => rectangular_weir_discharge(2, 0.3, 0.62, 9.81),
  ],
  [
    "=FLUIDCHANNEL.CULVERT_FULL_FLOW_LOSS(A2:G2, 2, 1, 9.81)",
    (): number => culvert_full_flow_loss([[1.2, 0, 0, 30, 0.013, 0.5, 0]], 2, 1, 9.81),
  ],
  ["=FLUIDCHANNEL.FLOW_AREA(A1:E1, -1)", (): number => flow_area(trapezoid, -1)],
  ["=FLUIDCHANNEL.FLOW_AREA(A1:D1, 1.2)", (): number => flow_area([[0, 2, 1.5, 0]], 1.2)],
];

for (const [formula, cell] of rows) {
  console.log(`${formula} -> ${evaluate(cell)}`);
}
