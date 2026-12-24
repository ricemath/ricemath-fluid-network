import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-network.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const path =
  process.env.RICEMATH_FLUID_NETWORK_WASM ??
  new URL("../../target/wasm/ricemath_fluid_network_wasm.wasm", import.meta.url);
setEngine(await load(await readFile(path)));
setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));

type Row = (number | string | Error)[];
type Fn = (...args: number[]) => Row[];
const bits = (x: number): bigint => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, x);
  return view.getBigUint64(0);
};
const first = (value: number | string | Error | undefined): number => {
  assert.equal(typeof value, "number");
  return value as number;
};
const table = new Map<string, { plain: (...args: number[]) => unknown; u: Fn }>([
  ["emitter_flow", { plain: plain.emitter_flowplain_williss, u:taen_ws_ },
 [s", { plain:ng_loss, u: nning_l}],
 n_willice",
plain: willice,
   ain.hs_st re= new URL("tert.mest referencwasplitlter((line): boolea .maping[] => line.splitce tae _U functions run,d => {
  aok(reference.length "0", xs = "", ds = ""] of reference)   assert.ok(entry, name);
    constst gradient = ds.split(",").map(Number);
    con= x.map((v): number => 0.01 * Math.abs(v));
    const rows = entry.u(...x, ...sd);
    const cells = rows[Number(out)];
    assert.ok(cells, name);
    const reply = entry.plain(...x);
    const expected = Array.isArray(reply) ? (reply[0] as number[])[Number(out)] : reply;
    assert.equal(bits(first(cells[0])), bits(expected as number), `${name} value bits`);
    const variance = gradient.reduce((s, g, i): number => s + (g * (sd[i] ?? 0)) ** 2, 0);
    const got = first(cells[1]);
    assert.ok(Math.abs(got - Math.sqrt(variance)) <= 1e-9 * Math.sqrt(variance), `${name} std_dev`);
    assert.equal(cells.length, 3);
  }
});

await test("Given empty or zero deviations, when called, then std_dev is 0 and the note is empty", (): void => {
  const rows = uncertain.reynolds_u(0.1, 0.2, 1e-6, 0, "" as unknown as number, 0);
  assert.deepEqual(rows, [[plain.reynolds(0.1, 0.2, 1e-6), 0, ""]]);
});

await test("Given a bad std_dev, when called, then the error names std_dev", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws((): unknown => uncertain.reynolds_u(1, 1, 1, bad, 0, 0), /#NUM!.*std_dev/);
  }
  assert.throws((): unknown => uncertain.reynolds_u(1, -1, 1, 0.1, 0, 0), /#NUM!.*diameter/);
});

await test("Given a limit near, when called, then the note names the input; a jump gives #N/A", (): void => {
  const rows = uncertain.emitter_flow_u(0.1, 0.5, 0.1, 0, 0, 1);
  assert.equal(rows.length, 2);
  assert.match(String(rows[0]?.[2]), /near_limit: pressure/);
  const slope = rows[1];
  assert.ok(slope?.[0] instanceof Error && slope[1] instanceof Error);
  assert.match(slope[0].message, /#N\/A/);
  assert.match(String(slope[2]), /slope: .*jumps/);
});

await test("Given the plain functions, when listed, then each _U name has a plain function", (): void => {
  const plainNames = new Set(Object.keys(plain));
  for (const name of Object.keys(uncertain)) {
    assert.match(name, /_u$/);
    assert.ok(plainNames.has(name.slice(0, -2)), name);
  }
});
