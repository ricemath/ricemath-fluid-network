import {
  readFileSync,
  writeFileSync,
  readdirSync,
  mkdirSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: type === "Range" ? "number" : type === "Cells" ? "any" : type.replace(/\[\]/g, ""),
  dimensionality: type === "Range" || type === "Cells" || type.includes("[]") ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export\s+(?:function\s+(\w+)\s*|const\s+(\w+)\s*=\s*)\(([^)]*)\)\s*:\s*([\w[\]]+)/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split(/\s*@/)[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = match[4]
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => {
          const [name, type] = p.split(/\s*:\s*/);
          const text = new RegExp(`@param\\s+${name}([^\\n]*)`).exec(doc)?.[1].trim();
          if (!text) fail(`${id}: missing @param text for ${name}`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((fn) => fn.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[5]) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = JSON.stringify(data, null, 2) + "\n";
  const path = resolve(root, "excel/generated/functions.json");
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
    return;
  }
  const old = readFileSync(path, "utf8").split("\n");
  const lines = text.split("\n");
  const index = lines.findIndex((line, i) => line !== old[i]);
  if (index < 0 && lines.length === old.length) return;
  const line = index < 0 ? lines.length : index;
  const prefix = lines.slice(0, line + 1).join("\n");
  const id = [...prefix.matchAll(/"id": "([^"]+)"/g)].at(-1)?.[1] ?? "metadata";
  fail(`${id}: functions.json differs at line ${line + 1}`);
}
// Validate the deliberately small XML vocabulary without a package or external entities.
function xml(text) {
  const stack = [];
  let roots = 0;
  const clean = text.replace(/<!--[\s\S]*?-->/g, "").replace(/^<\?xml[^?]*\?>\s*/, "");
  const tokens = clean.match(/<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== clean) fail("Malformed XML");
  for (const token of tokens) {
    if (/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token))
      fail("Malformed XML entity");
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("Malformed XML text");
      continue;
    }
    const tag =
      /^<(\/?)([A-Za-z_:][\w:.-]*)((?:\s+[A-Za-z_:][\w:.-]*\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*(\/?)>$/.exec(
        token,
      );
    if (!tag) fail("Malformed XML tag");
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("Mismatched XML tag");
    } else {
      if (!stack.length && ++roots !== 1) fail("Multiple XML roots");
      const attrs = [...tag[3].matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
      if (new Set(attrs).size !== attrs.length) fail("Duplicate XML attribute");
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1) fail("Incomplete XML");
}
const assets = [
  "excel/src/functions.html",
  "excel/generated/functions.json",
  "excel/manifest.xml",
  "wasm/js/fluid-network.js",
];
const outputs = assets.concat([
  "excel/src/register.js",
  "excel/src/functions.js",
  "excel/src/engine.js",
]);
function manifest() {
  const text = read("excel/manifest.xml");
  xml(text);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(text))
    fail("Manifest Id must be a GUID");
  if (!text.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("Manifest Version mismatch");
  const ns = /<Namespace resid="([^"]+)"\s*\//.exec(text)?.[1];
  if (ns !== "Namespace" || !/<bt:String id="Namespace" DefaultValue="FLUIDNETWORK"/.test(text))
    fail("Manifest namespace must be FLUIDNETWORK");
  const ids = new Set([...text.matchAll(/\bid="([^"\s]+)"/g)].map((m) => m[1]));
  for (const match of text.matchAll(/\bresid="([^"\s]+)"/g))
    if (!ids.has(match[1])) fail(`Manifest resource missing: ${match[1]}`);
  const urls = [
    ...text.matchAll(
      /<(?:bt:Url|SourceLocation|IconUrl|HighResolutionIconUrl|SupportUrl)\b[^>]*\bDefaultValue\s*=\s*(['"])(.*?)\1/g,
    ),
  ].map((m) => m[2]);
  for (const url of urls) {
    if (!url.startsWith("https://localhost:3000/") || !outputs.includes(url.slice(23)))
      fail(`Manifest resource missing: ${url}`);
  }
  for (const asset of assets)
    if (!existsSync(resolve(root, asset))) fail(`Manifest file missing: ${asset}`);
  return urls.map((url) => url.slice(23));
}
function build(out) {
  if (!out) fail("build requires an output directory");
  const resources = manifest();
  functionsJson(true);
  const dest = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("tsc failed");
  for (const asset of assets) {
    const path = resolve(dest, asset);
    mkdirSync(dirname(path), { recursive: true });
    copyFileSync(resolve(root, asset), path);
  }
  const wasm = "ricemath_fluid_network_wasm.wasm";
  if (existsSync(resolve(root, "target/wasm", wasm)))
    copyFileSync(resolve(root, "target/wasm", wasm), resolve(dest, "excel/src", wasm));
  else console.log(`SKIPPED: ${wasm} is not built`);
  for (const path of resources)
    if (!existsSync(resolve(dest, path))) fail(`Manifest resource missing: ${path}`);
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest") manifest();
  else if (command === "build") build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
