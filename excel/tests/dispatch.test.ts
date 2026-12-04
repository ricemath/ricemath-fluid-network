import assert from "node:assert/strict";
import { readFile, readdir, mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { FluidNetworkError, load, STATUS } from "../../wasm/js/fluid-network.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { emitter_flow, pressure_demand, ldlt_solve, work_len } from "../src/functions.ts";

await test("Given no engine, when read, then initialization fails", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_FLUID_NETWORK_WASM;
assert.ok(path, "RICEMATH_FLUID_NETWORK_WASM must name the wasm module");
const loaded = await load(await readFile(path));
setEngine(loaded);

await test("Given f64 inputs, when dispatched, then wrapper bits and Excel shapes match", (): void => {
  for (const pressure of [-1, 0, 10, 20]) {
    const e = loaded.f64.emitterFlow(0.001, 0.5, pressure);
    assert.deepEqual(emitter_flow(0.001, 0.5, pressure), [[e.flow, e.slope]]);
    const p = loaded.f64.pressureDemand(0.01, 0, 20, pressure, 0.5);
    assert.deepEqual(pressure_demand(0.01, 0, 20, pressure, 0.5), [[p.flow, p.slope]]);
  }
  const a = [
    [4, 2],
    [2, 3],
  ];
  const b = [[6], [5]];
  const expected = loaded.f64.ldltSolve([4, a], b).values;
  assert.deepEqual(
    ldlt_solve(a, b),
    expected.map((v: number): number[] => [v]),
  );
  assert.equal(work_len(2, 3), loaded.f64.workLen(2, 3));
  assert.equal(work_len(0, 0), loaded.f64.workLen(0, 0));
});

await test("Given invalid inputs, when called, then Excel errors name the input", (): void => {
  assert.throws((): unknown => emitter_flow(-1, 0.5, 10), /#NUM!.*coefficient/);
  assert.throws((): unknown => ldlt_solve([[0]], [[1]]), /#VALUE!/);
  assert.throws((): unknown => emitter_flow(Number.MAX_VALUE, 2, 2), /#NUM!/);
  for (const value of [-1, 0.5, NaN, Infinity, 2 ** 32]) {
    assert.throws((): unknown => work_len(value, 1), /#NUM!.*junctions/);
    assert.throws((): unknown => work_len(1, value), /#NUM!.*pipes/);
  }
});

await test("Given error kinds, when mapped, then factory receives Excel codes", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.SINGULAR, STATUS.PARSE]) {
    const kind =
      status === STATUS.INVALID_INPUT
        ? "invalid_input"
        : status === STATUS.NO_VALUE
          ? "no_value"
          : "singular";
    const failure = new FluidNetworkError(status, kind, "input", "reason");
    assert.throws(
      (): unknown =>
        call((): never => {
          throw failure;
        }),
      status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE
        ? /#NUM!.*input/
        : /#VALUE!.*input/,
    );
  }
  const other = new Error("unchanged");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw other;
      }),
    (e: unknown): boolean => e === other,
  );
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelGate = gate.slice(gate.indexOf("excel_start=$SECONDS"));
const withoutTools = `set -euo pipefail
JS_TOOLS="$RICEMATH_JS_TOOLS"
step() { :; }
tsc() { :; }
${excelGate}`;
const missingTools = `set -euo pipefail
step() { :; }
tsc() { echo "required tool tsc is not installed" >&2; exit 1; }
${excelGate}`;

await test("Given missing tools, when Excel gate runs, then it fails and no source changes", async (): Promise<void> => {
  const folder = new URL("../", import.meta.url);
  const files = await readdir(folder, { recursive: true, withFileTypes: true });
  const paths = files
    .filter((entry): boolean => entry.isFile())
    .map((entry): string => `${entry.parentPath}/${entry.name}`);
  const before = await Promise.all(paths.map((file): Promise<Buffer> => readFile(file)));
  const result = spawnSync("bash", ["-c", missingTools], {
    cwd: new URL("../../", import.meta.url),
    env: { ...process.env, RICEMATH_JS_TOOLS: "/nonexistent-excel-tools" },
    encoding: "utf8",
    timeout: 5000,
  });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /required tool tsc is not installed/);
  assert.doesNotMatch(result.stdout, /SKIPPED: tsc/);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
  assert.deepEqual(await readdir(folder, { recursive: true, withFileTypes: true }), files);
  assert.deepEqual(await Promise.all(paths.map((file): Promise<Buffer> => readFile(file))), before);
});

await test("Given malformed lint exceptions, when Excel gate runs, then names file and line", async (): Promise<void> => {
  const directory = await mkdtemp(join(tmpdir(), "fluidnetwork-excel-"));
  try {
    await mkdir(join(directory, "excel"));
    const disable = ["eslint", "disable"].join("-");
    for (const comment of [
      `// ${disable}`,
      `// ${disable}-next-line no-console`,
      `// ${disable}-next-line -- reason`,
    ]) {
      await writeFile(join(directory, "excel", "bad.ts"), `${comment}\n`);
      const result = spawnSync("bash", ["-c", withoutTools], {
        cwd: directory,
        env: { ...process.env, RICEMATH_JS_TOOLS: "/nonexistent-excel-tools" },
        encoding: "utf8",
        timeout: 5000,
      });
      assert.equal(result.status, 1);
      assert.match(result.stdout, /excel\/bad.ts:1:/);
    }
  } finally {
    await rm(directory, { recursive: true });
  }
});
