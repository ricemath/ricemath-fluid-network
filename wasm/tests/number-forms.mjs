import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/fluid-network.js';

const m = await load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_fluid_network_wasm.wasm'));
assert.equal(typeof m.f64.reynoldsF32, 'function', 'generated F32 form missing');
assert.equal(typeof m.f64.reynoldsRatio, 'function', 'generated Ratio form missing');
assert.throws(() => m.f64.reynoldsRatio(9007199254740993n, 1n, 1n));
