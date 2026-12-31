import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import * as exports from "../js/fluid-network.js";

const source = await readFile(new URL("../js/fluid-network.js", import.meta.url), "utf8");
const declarations = await readFile(new URL("../js/fluid-network.d.ts", import.meta.url), "utf8");
const names = (text, pattern) => [...new Set([...text.matchAll(pattern)].map(m => m[1]))].sort();
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const values = /export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/g;
assert.deepEqual(names(source, values), Object.keys(exports).sort());
assert.deepEqual(names(declarations, values), Object.keys(exports).sort());
const m = await exports.load(await readFile(process.argv[2] ?? "target/wasm/ricemath_fluid_network_wasm.wasm"));
const body = declarations.match(/export interface Functions\s*\{([^}]+)\}/s);
assert.ok(body, "Functions interface missing");
const forms = await readFile(new URL("../js/number-forms.d.ts", import.meta.url), "utf8");
const members = names(body[1] + forms, /^\s*(\w+)\(/gm);
assert.deepEqual(members, Object.keys(m.f64).sort());
assert.deepEqual(members, Object.keys(m.f32).sort());
const pkg = JSON.parse(await readFile(new URL("../js/package.json", import.meta.url), "utf8"));
assert.equal("private" in pkg, false);
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"])
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
console.log(`types check: ${Object.keys(exports).length} value exports, ${members.length} Functions members`);

// Run number-form coverage at the existing wasm gate step, after the module is built.
await import('./number-forms.mjs');
