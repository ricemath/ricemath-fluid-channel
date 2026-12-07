# @ricemath/fluid-channel

Open-channel hydraulics compiled to WebAssembly: Manning and Chezy discharge, normal and critical
depth, hydraulic jumps, direct and standard steps, weirs, and culvert outlet control, in f64 and f32.
The JavaScript file only marshals the arguments; the WebAssembly module does every computation.

## Install

```sh
npm install @ricemath/fluid-channel
```

Node 22 or later. The package has no dependencies.

## Example (Node)

```js
import { load } from '@ricemath/fluid-channel';

// With no argument, load() reads the fluid-channel.wasm file of the package.
const m = await load();
const section = { width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0 };
// Discharge of a 3 m rectangular channel, depth 1 m, n 0.013, slope 0.001, SI units (k = 1).
const q = m.f64.manningDischarge(section, 1, 0.013, 0.001, 1);
console.log('version', m.version);
console.log('discharge', q);
```

`load(bytes)` also accepts the module bytes (`ArrayBuffer`, typed array) or a compiled
`WebAssembly.Module`. In a browser, `load()` fetches `fluid-channel.wasm` next to `fluid-channel.js`.

## Documentation

The functions, the records, the errors and the f32 calls are described in
[docs/wasm.md](https://github.com/ricemath/ricemath-fluid-channel-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
