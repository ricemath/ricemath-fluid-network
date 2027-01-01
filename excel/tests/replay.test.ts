import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-network.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { decode, references, rows } from "./lib/fixtures.ts";
type Input = number | string | number[][];
type Binding = (...args: Input[]) => number | number[][] | boolean;
const bindings = functions as unknown as Record<string, Binding>;
const refs = await references();
// Number forms have their own worksheet task. Keep the suffix reasons separate
// from ordinary members so an unknown plain wrapper member still fails coverage.
const numberFormReasons: Record<string, string> = {
  F32: "Excel cells carry doubles; an explicit single-precision custom function is not provided",
  Ratio: "Excel cells cannot pass bigint or records with bigint numerator and denominator",
};
// X33: sparse_pcg_solve has no Excel function; the two new laws have no replay fixture yet; the XLL harness covers the first 34 functions only.
const x33Members = new Set([
  "eps_run_curve_euler",
  "eps_run_curve_trap",
  "sparse_pcg_solve",
  "hazen_williams_loss_rhw",
  "darcy_weisbach_loss_cw",
]);
const x32Members = new Set([
  "inp_pattern_read",
  "inp_curve_read",
  "inp_pump_read",
  "inp_valve_read",
  "inp_times_read",
  "inp_length_factor",
  "inp_diameter_factor",
  "inp_convert_si",
  "inp_write",
]);
// X31 and X32 functions have no fixture rows (tests/fixtures holds none); excel/tests/x31.test.ts compares them with the wasm results.
const x31Members = new Set([
  "bulk_decay",
  "wall_rate_first_order",
  "node_mix",
  "pipe_travel_time",
  "pipe_step_outlet_lag",
  "tank_cmix_step",
  "tank_fifo_outflow",
  "tank_lifo_outflow",
  "tank_event_time_lin",
  "curve_tank_event_time_lin",
  "event_step",
]);
const path = process.env.RICEMATH_FLUID_NETWORK_WASM;
assert.ok(path, "RICEMATH_FLUID_NETWORK_WASM must name the wasm module");
const loaded = await load(await readFile(path));
setEngine(loaded);
function inputs(name: string, a: number[]): Input[] {
  let pos = 0;
  const take = (n: number): number[][] => [a.slice(pos, (pos += n))];
  const list = (width = 1): number[][] => take((a[pos++] ?? 0) * width);
  const records = (width: number): number[][] => take(1 + (a[pos] ?? 0) * width);
  if (name === "inp_counts") return [new TextDecoder().decode(Uint8Array.from(a))];
  if (name === "inp_read")
    return [new TextDecoder().decode(Uint8Array.from(list().flat())), take(4)];
  if (name === "ldlt_solve") return [list(), take(a.length - pos)];
  if (name === "check_slices")
    return [
      [records(2), records(1), records(7)].flat(2).map((v): number[] => [v]),
      list(),
      list(),
      take(a.length - pos),
    ];
  if (name === "eps_run") {
    const net = [records(2), records(1), records(5), records(7)].flat(2);
    const model = [...net, ...take(2).flat(), ...records(1).flat(), ...take(3).flat()];
    const options = take(2);
    const buffers = [records(1), records(2), records(1)].flat(2);
    return [[model], options, [buffers], take(a.length - pos)];
  }
  if (name === "pipe_loss") return [take(2), take(7), a[pos] ?? NaN];
  if (name === "pattern_factor") return [list(), ...a.slice(pos)];
  if (name.startsWith("curve_tank_")) return [list(2), ...a.slice(pos)];
  if (name === "pump_curve_three_points") return [[a]];
  if (name === "pump_gain" || name === "pump_flow_at_head") return [take(3), ...a.slice(pos)];
  if (name.startsWith("tank_")) return [take(5), ...a.slice(pos)];
  return a;
}
await test("Given wrapper members, when checked, then each has a custom function or a number-form reason", async (): Promise<void> => {
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of Object.keys(loaded.f64)) {
    if (member === "call" || member === "ggaSolve") continue;
    const form = /^(.*)(F32|Ratio)$/.exec(member);
    if (form) {
      const base = form[1] ?? "";
      const suffix = form[2] ?? "";
      assert.ok(numberFormReasons[suffix], `no worksheet omission reason for ${member}`);
      for (const api of [loaded.f64, loaded.f32]) {
        const members = api as unknown as Record<string, unknown>;
        assert.equal(typeof members[base], "function", `missing plain function for ${member}`);
        assert.equal(typeof members[member], "function", `missing number form ${member}`);
      }
      continue;
    }
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    if (name.startsWith("controls_apply_")) continue;
    if (x31Members.has(name) || x32Members.has(name) || x33Members.has(name)) continue;
    assert.equal(typeof bindings[name], "function", `missing custom function for ${member}`);
    assert.ok(source.includes(`@customfunction ${name.toUpperCase()}`), member);
    assert.ok(
      refs.some((r): boolean => loaded.functionNames[Number(r[2])] === name),
      `no replay for ${member}`,
    );
  }
});
await test("Given native R lines, when custom functions run, then bits and Excel errors match", (): void => {
  let replayed = 0,
    callbacks = 0;
  for (const row of refs) {
    const name = loaded.functionNames[Number(row[2])];
    assert.ok(name);
    if (name === "gga_solve") {
      callbacks++;
      continue;
    }
    if (name.startsWith("controls_apply_")) continue;
    const fn = bindings[name];
    assert.ok(fn, `missing custom function ${name}`);
    const args = inputs(name, decode(row[4] ?? ""));
    if (row[6] !== "0") {
      const kind = Number(row[6]) & 255;
      const code = kind === 1 || kind === 4 ? "#NUM!" : "#VALUE!";
      assert.throws((): unknown => fn(...args), new RegExp(code), `${name} ${row[3] ?? "missing"}`);
    } else {
      const actual = fn(...args);
      assert.deepEqual(
        typeof actual === "number" ? [actual] : typeof actual === "boolean" ? [] : actual.flat(),
        decode(row[5] ?? ""),
        `${name} ${row[3] ?? "missing"}`,
      );
    }
    replayed++;
  }
  console.log(
    `Excel replay: ${String(replayed)} f64 R lines with equal bits; ${String(callbacks)} callback lines excluded; 0 unbound`,
  );
});
await test("Given fixture tables, when read, then every row has a native reference", async (): Promise<void> => {
  const files =
    "fixtures/values data/colebrook data/friction_explicit data/pump_inverse data/tank_curve data/tank_time".split(
      " ",
    );
  let count = 0;
  for (const file of files) {
    const f64 = await rows(new URL(`../../tests/${file}.tsv`, import.meta.url));
    const f32 = await rows(new URL(`../../tests/${file}_f32.tsv`, import.meta.url));
    assert.equal(f64.length, f32.length);
    count += f64.length;
  }
  assert.equal(refs.length, count + 3, "fixture rows plus protocol probes");
  assert.deepEqual(decode("-"), []);
});
