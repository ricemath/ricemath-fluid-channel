// Example for docs/wasm.md: node wasm/js/example.mjs <path to the .wasm file>
import { readFileSync } from 'node:fs';
import { load, FluidChannelError } from './fluid-channel.js';

const m = await load(readFileSync(process.argv[2]));
const section = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
const f = m.f64;
const g = 9.81;

console.log('version', m.version);
console.log('flowArea', f.flowArea(section, 1));
console.log('manningDischarge', f.manningDischarge(section, 1, 0.013, 0.001, 1));
console.log('criticalDepth', f.criticalDepth(section, 3, g));
console.log('rectangularWeirDischarge', f.rectangularWeirDischarge(1.5, 0.2, 0.62, g));
console.log('froudeNumber (f32)', m.f32.froudeNumber(section, 1, 3, g));
try {
  f.flowArea({ ...section, width: 0 }, 1);
} catch (e) {
  if (!(e instanceof FluidChannelError)) throw e;
  console.log('error', e.status, e.code, e.input, e.reason);
}
