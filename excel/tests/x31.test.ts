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

await test("Given flows and volumes, when the mixing functions run, then they equal the wasm results", (): void => {
  assert.equal(functions.node_mix([[1, 3]], [[2, 6]]), loaded.f64.nodeMix([2, 1, 3], [2, 2, 6]));
  assert.equal(functions.tank_fifo_outflow([[5, 5]], [[1, 9]], 5), 1);
  assert.equal(functions.tank_lifo_outflow([[5, 5]], [[1, 9]], 5), 9);
  assert.equal(functions.event_step(60, 20, 1), 20);
  assert.equal(functions.event_step(60, 0, 0), 60);
});
await test("Given an invalid input, when a new function runs, then it throws the error of the folder", (): void => {
  assert.throws(() => functions.node_mix([[-1, 3]], [[2, 6]]));
  assert.throws(() => functions.tank_fifo_outflow([[5, 5]], [[1, 9]], -1));
  assert.throws(() => functions.event_step(-1, 0, 0));
  assert.throws(() => functions.inp_pump_read("[PUMPS]\nC N1 N2 bogus 1", 0));
  assert.throws(() => functions.inp_valve_read("[VALVES]\nV A B 1 PRV", 0));
  assert.throws(() => functions.bulk_decay(-1, 0.5, 3));
  assert.throws(() => functions.pipe_travel_time(100, -0.3, 0.05));
});
await test("Given quality inputs, when the water quality functions run, then they equal the wasm results", (): void => {
  assert.equal(functions.bulk_decay(2, 0.5, 3), loaded.f64.bulkDecay(2, 0.5, 3));
  assert.equal(
    functions.wall_rate_first_order(0.2, 0.4, 0.05),
    loaded.f64.wallRateFirstOrder(0.2, 0.4, 0.05),
  );
  assert.equal(
    functions.pipe_travel_time(100, 0.3, 0.05),
    loaded.f64.pipeTravelTime(100, 0.3, 0.05),
  );
  assert.equal(functions.pipe_step_outlet_lag(1, 3, 0, 10, 0), 1);
  assert.equal(functions.tank_cmix_step(100, 2, 5, 0, 0, 60), 2);
});
await test("Given a tank, when the event time runs, then the row is [time, found]", (): void => {
  const tank = [[0, 2, 0, 10, 4]];
  const want = loaded.f64.tankEventTimeLin(tank, 2, 6, 0.5);
  assert.deepEqual(functions.tank_event_time_lin(tank, 2, 6, 0.5), [[want.time, want.found]]);
  assert.deepEqual(
    functions.curve_tank_event_time_lin(
      [
        [0, 0],
        [5, 40],
        [10, 90],
      ],
      2,
      6,
      0,
    )[0]?.[1],
    0,
  );
});
await test("Given input text, when the readers and the writer run, then rows and text match", (): void => {
  const pumps = "[PUMPS]\nA N1 N2 head C1\nB N2 N3 power 7.5 speed 0.8";
  assert.deepEqual(functions.inp_pump_read(pumps, 0), [[1, "A", "N1", "N2", "C1", 0, 1]]);
  assert.deepEqual(functions.inp_pump_read(pumps, 1)[0]?.slice(5), [7.5, 0.8]);
  assert.equal(functions.inp_pump_read(pumps, 5)[0]?.[0], 0);
  const valves = "[VALVES]\nV1 A B 300 prv 40";
  assert.deepEqual(functions.inp_valve_read(valves, 0), [[1, "V1", "A", "B", 0, 300, 40, 0]]);
  assert.deepEqual(functions.inp_pattern_read("[PATTERNS]\nP1 1 2\nP1 3", "P1", 5), [
    [1],
    [2],
    [3],
  ]);
  const net =
    "[JUNCTIONS]\nJ1 10.5 3\n[RESERVOIRS]\nR1 50\n[PIPES]\nP1 R1 J1 1000 12 100 0.25 OPEN\n[END]\n";
  const written = functions.inp_write(net);
  assert.equal(functions.inp_write(written), written);
});
await test("Given curve text, when inp_curve_read runs, then it gives the points as rows", (): void => {
  const text = "[CURVES]\nC1 0 10\nC1 5 8\nC2 1 1";
  assert.deepEqual(functions.inp_curve_read(text, "C1", 4), [
    [0, 10],
    [5, 8],
  ]);
  assert.deepEqual(functions.inp_curve_read(text, "C2", 4), [[1, 1]]);
  assert.deepEqual(functions.inp_curve_read(text, "C9", 4), []);
});
await test("Given the C header, when a function is missing in excel/, then the coverage test names it", async (): Promise<void> => {
  const header = await readFile(
    new URL("../../capi/include/ricemath_fluidnetwork.h", import.meta.url),
    "utf8",
  );
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const reasons: Record<string, string> = {
    gga_solve: "takes a callback; a callback cannot be an Excel function",
    sparse_pcg_solve:
      "takes a callback-free sparse system in caller buffers; no range form is designed",
    error_kind: "reads an error code; Excel shows the error in the cell",
    error_kind_name: "reads an error code; Excel shows the error in the cell",
    version: "reads the library version; no cell use",
    controls_apply_pressure:
      "writes link states into caller buffers; a cell function has no buffer",
    controls_apply_rules: "writes link states into caller buffers; a cell function has no buffer",
    controls_apply_time: "writes link states into caller buffers; a cell function has no buffer",
    inp_convert_si: "converts the tables of a network in place; a cell cannot change another cell",
  };
  const names = [
    ...new Set(
      [...header.matchAll(/rm_fluidnetwork_([a-z0-9_]+)\(/g)].map((m): string => m[1] ?? ""),
    ),
  ].filter((n): boolean => !n.endsWith("_f32") && !n.endsWith("_propagate"));
  const missing = (have: (n: string) => boolean): string[] =>
    names.filter((n): boolean => !have(n) && !(n in reasons));
  const has = (n: string): boolean => source.includes(`@customfunction ${n.toUpperCase()}\n`);
  assert.deepEqual(missing(has), []);
  assert.deepEqual(
    missing((n): boolean => n !== "node_mix" && has(n)),
    ["node_mix"],
  );
});
await test("Given the tank curve reference rows, when the curve runs are called, then they equal tests/data/eps_curve.tsv", async (): Promise<void> => {
  // The reference is read in place; the tolerance is that of tests/eps_curve.rs.
  const text = await readFile(new URL("../../tests/data/eps_curve.tsv", import.meta.url), "utf8");
  const reference = text
    .split("\n")
    .filter((l): boolean => l !== "" && !l.startsWith("#"))
    .slice(1)
    .map((l): number[] => l.split("\t").map(Number));
  assert.equal(reference.length, 4);
  const curve = [[0, 0, 2, 10, 3, 30, 6, 45]];
  const call = (
    fn: typeof functions.eps_run_curve_euler,
    level: number,
    dt: number,
    table: number[][],
  ): number[][] =>
    fn(
      [
        [
          1,
          0,
          0,
          1,
          60,
          1,
          40,
          level,
          0,
          6,
          3,
          2,
          1,
          0,
          400,
          0.3,
          120,
          0,
          1,
          0,
          2,
          400,
          0.3,
          120,
          0,
          1,
          0,
          0,
          1,
          1,
          dt,
          dt,
          1,
        ],
      ],
      table,
      [[1e-12, 100]],
      [[32, ...new Array<number>(32).fill(0), 1, 0, 0, 2, 0, 0]],
      [[1, 0, 2, 0, 0, 0, 0]],
    );
  const curveRow = curve[0] ?? [];
  for (const [level = 0, dt = 0, euler = 0, trap = 0] of reference) {
    const e = call(functions.eps_run_curve_euler, level, dt, [[1, 4, ...curveRow]])[4]?.[0] ?? NaN;
    const t = call(functions.eps_run_curve_trap, level, dt, [[1, 4, ...curveRow]])[4]?.[0] ?? NaN;
    assert.ok(Math.abs(e - euler) <= 1e-8 * euler, "euler");
    assert.ok(Math.abs(t - trap) <= 1e-8 * trap, "trap");
  }
  assert.throws(() => call(functions.eps_run_curve_euler, 2, 10, [[1, 2, 0, 0, 5, 9]]));
  assert.throws(() => call(functions.eps_run_curve_trap, 2, 10, [[1, 2, 0, 0, 5, 9]]));
});
