import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-network.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.env.RICEMATH_FLUID_NETWORK_WASM;
assert.ok(path, "RICEMATH_FLUID_NETWORK_WASM must name the wasm module");
const loaded = await load(await readFile(path));
setEngine(loaded);

await test("Given each unit code, when the length and diameter functions run, then they equal the Rust wasm results", (): void => {
  for (let units = 0; units < 10; units++) {
    assert.equal(functions.inp_length_factor(units), loaded.f64.inpLengthFactor(units));
    assert.equal(functions.inp_diameter_factor(units), loaded.f64.inpDiameterFactor(units));
  }
});

await test("Given a times section, when inp_times_read runs, then the row equals the Rust wasm result", (): void => {
  const text = "[TIMES]\nDuration 24:00\nHydraulic Timestep 1:00\nPattern Timestep 2:00\n";
  const bytes = Array.from(new TextEncoder().encode(text));
  const want = loaded.f64.inpTimesRead([bytes.length, bytes]);
  assert.deepEqual(functions.inp_times_read(text), [
    [want.duration, want.hydraulicStep, want.patternStep],
  ]);
});
