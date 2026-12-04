import assert from "node:assert/strict";
import {
  cpSync,
  mkdtempSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
  rmSync,
  existsSync,
} from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
function sandbox(run: (root: string) => void): void {
  const root = mkdtempSync(join(tmpdir(), "fluid-addin-"));
  try {
    cpSync(new URL("../", import.meta.url), join(root, "excel"), { recursive: true });
    cpSync(new URL("../../wasm/js", import.meta.url), join(root, "wasm/js"), { recursive: true });
    run(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
function command(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(root, "excel/tools/addin.mjs"), ...args], {
    cwd: root,
    encoding: "utf8",
    timeout: 10000,
  });
}
function edit(root: string, file: string, from: string, to: string): void {
  const path = join(root, "excel", file);
  writeFileSync(path, readFileSync(path, "utf8").replace(from, to));
}
await test("Given JSDoc, when checked, then 33 functions match and changes name the function", (): void => {
  sandbox((root): void => {
    assert.equal(command(root, "functions-json", "--check").status, 0);
    edit(root, "src/functions.ts", "Finite coefficient >= 0", "Changed coefficient >= 0");
    const result = command(root, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /EMITTER_FLOW.*line/i);
    assert.equal(command(root, "functions-json").status, 0);
    assert.equal(command(root, "functions-json", "--check").status, 0);
    edit(
      root,
      "src/functions.ts",
      "@param coefficient Changed coefficient >= 0, m^3/s at 1 m of head.",
      "@param coefficient",
    );
    assert.match(String(command(root, "functions-json").stderr), /EMITTER_FLOW/);
  });
});
await test("Given missing descriptions, when generated, then the function is named", (): void => {
  sandbox((root): void => {
    edit(root, "src/functions.ts", "Emitter flow and its derivative by pressure head.", "");
    assert.match(String(command(root, "functions-json").stderr), /EMITTER_FLOW/);
  });
});
await test("Given a manifest, when checked, then invalid namespace, resources and XML fail", (): void => {
  sandbox((root): void => {
    assert.equal(command(root, "check-manifest").status, 0);
    for (const [from, to] of [
      ["FLUIDNETWORK", "WRONG"],
      ["functions.html", "missing.html"],
      ["https://localhost:3000/excel/src/functions.html", "http://localhost:3000/missing.html"],
      ["https://localhost:3000/excel/src/functions.html", "missing.html"],
      [
        'DefaultValue="https://localhost:3000/excel/src/functions.html"',
        "DefaultValue='https://localhost:3000/excel/src/missing.html'",
      ],
      ["</Id>", "</Bad>"],
      ["0.1.0.0", "0.2.0.0"],
    ]) {
      const file = join(root, "excel/manifest.xml");
      const original = readFileSync(file, "utf8");
      writeFileSync(file, original.replace(from ?? "", to ?? ""));
      assert.notEqual(command(root, "check-manifest").status, 0);
      writeFileSync(file, original);
    }
  });
});
await test("Given metadata, when registering, then the map contains exactly every id", (): void => {
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const source = readFileSync(new URL("../src/register.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_]+): functions\./gm)].map(
    (match): string => match[1] ?? "",
  );
  assert.equal(metadata.functions.length, 33);
  assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
});
await test("Given tsc, when built without wasm, then layout and resources exist", (): void => {
  sandbox((root): void => {
    const result = command(root, "build", "dist");
    assert.equal(result.status, 0, String(result.stderr));
    assert.match(String(result.stdout), /SKIPPED:.*wasm/);
    for (const file of [
      "excel/src/register.js",
      "excel/src/functions.js",
      "excel/src/engine.js",
      "wasm/js/fluid-network.js",
      "excel/src/functions.html",
      "excel/generated/functions.json",
      "excel/manifest.xml",
    ]) {
      assert.ok(existsSync(join(root, "dist", file)), file);
    }
    edit(root, "manifest.xml", "functions.html", "missing.html");
    assert.notEqual(command(root, "build", "bad-dist").status, 0);
    edit(root, "manifest.xml", "missing.html", "functions.html");
    mkdirSync(join(root, "target/wasm"), { recursive: true });
    const wasm = "ricemath_fluid_network_wasm.wasm";
    writeFileSync(join(root, "target/wasm", wasm), "module copy test");
    assert.equal(command(root, "build", "dist").status, 0);
    assert.equal(readFileSync(join(root, "dist/excel/src", wasm), "utf8"), "module copy test");
  });
});
await test("Given Excel globals, when ready, then wasm loads before all ids are associated", async (t): Promise<void> => {
  const path = process.env.RICEMATH_FLUID_NETWORK_WASM;
  if (!path) {
    t.skip("wasm not built");
    return;
  }
  let ready = (): Promise<void> => Promise.reject(new Error("Office.onReady was not called"));
  const ids: string[] = [];
  const original = globalThis.fetch;
  Object.assign(globalThis, {
    Office: {
      onReady: (fn: () => Promise<void>): void => {
        ready = fn;
      },
    },
    CustomFunctions: {
      associate: (id: string): void => {
        ids.push(id);
      },
      Error,
      ErrorCode: {},
    },
  });
  globalThis.fetch = (): Promise<Response> => Promise.resolve(new Response(readFileSync(path)));
  try {
    await import("../src/register.ts");
    assert.equal(ids.length, 0);
    await ready();
    assert.equal(new Set(ids).size, 33);
  } finally {
    globalThis.fetch = original;
  }
});
