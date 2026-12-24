// Measured inputs through the JavaScript wrapper: node wasm/tests/uncertain.mjs <module.wasm> <reference.tsv>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import * as lib from "../js/fluid-network.js";

const [wasmPath = "target/wasm/ricemath_fluid_network_wasm.wasm", tsvPath = "tests/data/uncertain_reference.tsv"] = process.argv.slice(2);
const loaded = await lib.load(await readFile(wasmPath));
const f = loaded.f64;
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const bits = (x) => { const b = new DataView(new ArrayBuffer(8)); b.setFloat64(0, x); return b.getBigUint64(0); };
const close = (a, b, tol) => assert.ok(Math.abs(a - b) <= tol * Math.max(Math.abs(b), 1e-300), `${a} vs ${b}`);
const outputNames = { emitter_flow: ["flow", "slope"], hazen_williams_loss: ["loss", "slope"], manning_loss: ["loss", "slope"], hazen_williams_resistance: [null] };
const rows = (await readFile(tsvPath, "utf8")).split("\n").filter((l) => l && !l.startsWith("#")).map((l) => l.split("\t"));
const warnings = [];
const realWarn = console.warn;
console.warn = (m) => warnings.push(m);

// Scenario "JavaScript reference results": value bits, stdDev and gradient; mixed plain numbers; zero deviations.
let checked = 0;
for (const [name, out, xs, ds] of rows) {
  const x = xs.split(",").map(Number);
  const reference = ds.split(",").map(Number);
  const plain = f[camel(name)](...x);
  const key = outputNames[name][Number(out)];
  const plainValue = key === null ? plain : plain[key];
  const u = x.map((v, i) => (i % 2 === 0 ? 0.01 * Math.abs(v) : 0)); // every second input is exact
  const args = x.map((v, i) => (i === 0 ? { value: v, stdDev: u[i] } : i % 2 === 0 ? { value: v, stdDev: u[i] } : v));
  const r = f[camel(name)](...args);
  const part = key === null ? r : r[key];
  assert.equal(bits(part.value), bits(plainValue), name);
  part.gradient.forEach((g, i) => close(g, reference[i], 1e-9));
  const variance = part.gradient.reduce((s, g, i) => s + (g * u[i]) ** 2, 0); // independent inputs
  close(part.stdDev, Math.sqrt(variance), 1e-12);
  checked += 1;
}
assert.ok(checked >= 60, "reference rows");
const exact = f.reynolds({ value: 0.1, stdDev: 0 }, 0.2, 1e-6);
assert.equal(exact.stdDev, 0);
assert.equal(bits(exact.value), bits(f.reynolds(0.1, 0.2, 1e-6)));

// Scenario "JavaScript variance propagation": correlated sum from the gradient.
const r = f.reynolds({ value: 0.1, stdDev: 0.002 }, { value: 0.2, stdDev: 0.001 }, { value: 1e-6, stdDev: 1e-8 });
const u = [0.002, 0.001, 1e-8];
const corr = [[1, 0.5, 0], [0.5, 1, 0], [0, 0, 1]];
let double = 0;
r.gradient.forEach((gi, i) => r.gradient.forEach((gj, j) => { double += gi * gj * u[i] * u[j] * corr[i][j]; }));
const independent = r.gradient.reduce((s, g, i) => s + (g * u[i]) ** 2, 0);
close(r.stdDev ** 2, independent, 1e-12);
assert.ok(Number.isFinite(double) && double !== independent);

// Scenario "JavaScript input errors".
const fails = (call, code, input) => assert.throws(call, (e) => e instanceof lib.FluidNetworkError && e.code === code && e.input === input);
for (const bad of [-1, Infinity, Number.NaN]) fails(() => f.reynolds({ value: 1, stdDev: bad }, 1, 1), "invalid_input", "std_dev");
class Uncertain { constructor() { this.value = 1; } add() { return this; } }
assert.throws(() => f.reynolds(new Uncertain(), 1, 1), (e) => e instanceof lib.FluidNetworkError && /correlation loss/.test(e.reason));
fails(() => f.reynolds({ value: 1, stdDev: 0.1 }, -1, 1), "invalid_input", "diameter");
assert.throws(() => f.reynolds(1, -1, 1), (e) => e.input === "diameter"); // the plain error is the same

// Scenario "JavaScript limit warnings": the result comes back and names the input twice.
const near = f.emitterFlow(0.1, 0.5, { value: 0.1, stdDev: 1 });
assert.ok(near.warnings.includes("near_limit: pressure"));
assert.ok(warnings.includes("near_limit: pressure"));

// Scenario "JavaScript corners and jumps": a jump names the affected output only, or fails when none remain.
assert.equal(near.slope, null);
assert.match(near.unavailable.slope, /jumps/);
assert.ok(near.flow !== null && Number.isFinite(near.flow.stdDev));
fails(() => f.pipeStepOutletLag(1, 0.5, 1e-5, 100, { value: 100, stdDev: 1 }), "no_value", "");

// Scenario "Plain JavaScript compatibility": the plain path is untouched and f32 works the same way.
assert.equal(typeof f.reynolds(0.1, 0.2, 1e-6), "number");
assert.equal(Array.isArray(f.call("reynolds", [0.1, 0.2, 1e-6])), true);
assert.equal(Number.isFinite(loaded.f32.reynolds(1, { value: 2, stdDev: 0.1 }, 3).stdDev), true);
console.warn = realWarn;
console.log(`measured inputs: ${checked} reference rows`);
