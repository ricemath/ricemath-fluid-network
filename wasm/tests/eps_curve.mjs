// Tank volume curves in the extended-period run, through the JavaScript wrapper.
// node wasm/tests/eps_curve.mjs <module.wasm> <reference.tsv>
// The reference is tests/data/eps_curve.tsv (mpmath), read in place; the tolerance is that of tests/eps_curve.rs.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { FluidNetworkError, load } from "../js/fluid-network.js";

const [wasmPath = "target/wasm/ricemath_fluid_network_wasm.wasm", tsvPath = "tests/data/eps_curve.tsv"] = process.argv.slice(2);
const loaded = await load(await readFile(wasmPath));
// The curve of the Rust test (test numbers): level m, volume m^3.
const CURVE = [[0, 0], [2, 10], [3, 30], [6, 45]];
const run = (name, level, dt, curve) => {
  const model = [1, 0, 0, 1, 60, 1, 40, level, 0, 6, 3, 2, 1, 0, 400, 0.3, 120, 0, 1, 0, 2, 400, 0.3, 120, 0, 1, 0, 0, 1, 1, dt, dt, 1];
  const curves = [1, curve.length, ...curve.flat()];
  const buffers = [32, ...new Array(32).fill(0), 1, 0, 0, 2, 0, 0, 0, 0];
  const results = [1, 0, 2, 0, 0, 0, 0];
  return loaded.f64[name](model, curves, [1e-12, 100], buffers, results).values[4];
};
const rows = (await readFile(tsvPath, "utf8")).split("\n").filter((l) => l && !l.startsWith("#")).slice(1).map((l) => l.split("\t").map(Number));
assert.equal(rows.length, 4);
const close = (got, want) => assert.ok(Math.abs(got - want) <= 1e-8 * Math.abs(want), `${got} != ${want}`);
for (const [level, dt, euler, trap] of rows) {
  close(run("epsRunCurveEuler", level, dt, CURVE), euler);
  close(run("epsRunCurveTrap", level, dt, CURVE), trap);
}
for (const name of ["epsRunCurveEuler", "epsRunCurveTrap"]) {
  assert.throws(() => run(name, 2, 10, [[0, 0], [5, 9]]), (e) => e instanceof FluidNetworkError && e.code === "invalid_input" && e.input === "curves");
}
console.log(`wasm eps_curve: ${rows.length} reference rows, 2 functions`);
