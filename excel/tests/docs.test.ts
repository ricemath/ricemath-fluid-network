import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const exampleUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): { text: string; line: number } {
  const start = document.indexOf(marker);
  assert.ok(start >= 0, "docs/excel.md: missing example marker");
  const fence = `\u0060\u0060\u0060${language}\n`;
  const opening = document.indexOf(fence, start);
  assert.ok(opening >= 0, `docs/excel.md: missing ${language} block`);
  const content = opening + fence.length;
  const end = document.indexOf("\u0060\u0060\u0060", content);
  assert.ok(end >= 0, `docs/excel.md: unclosed ${language} block`);
  return {
    text: document.slice(content, end),
    line: document.slice(0, content).split("\n").length,
  };
}

function checkOutput(document: string, output: string): void {
  const expected = block(document, "text");
  const lines = expected.text.split("\n");
  const actual = output.split("\n");
  for (let i = 0; i < Math.max(lines.length, actual.length); i++) {
    assert.equal(actual[i], lines[i], `docs/excel.md: line ${String(expected.line + i)}`);
  }
}

await test("Given the guide, when read, then sections and manual sideload steps are complete", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `Missing section: ${section}`);
  }
  assert.match(document, /Do these steps by hand on your computer:/);
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.doesNotMatch(document, /TODO/);
});

await test("Given function metadata, when the guide is checked, then every id is documented", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`| \u0060FLUIDNETWORK.${id}\u0060 |`), `Missing function: ${id}`);
  }
});

await test("Given the example source, when the guide is checked, then its ts block matches exactly", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  assert.equal(block(document, "ts").text, await readFile(exampleUrl, "utf8"));
});

await test("Given a changed output line, when compared, then the failure names that document line", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const expected = block(document, "text");
  const changed = document.replace(
    expected.text,
    `changed output\n${expected.text.split("\n").slice(1).join("\n")}`,
  );
  assert.throws(
    (): void => {
      checkOutput(changed, expected.text);
    },
    {
      message: new RegExp(`docs/excel\\.md: line ${String(expected.line)}`),
    },
  );
  checkOutput(document, expected.text);
  assert.throws((): void => {
    checkOutput(document, `${expected.text}extra\n`);
  }, /docs\/excel\.md: line/);
});

await test("Given the wasm module, when the example runs, then every printed line equals the guide", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const path = process.env.RICEMATH_FLUID_NETWORK_WASM;
  assert.ok(path, "RICEMATH_FLUID_NETWORK_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(exampleUrl), path],
    {
      encoding: "utf8",
      timeout: 10000,
    },
  );
  assert.equal(result.status, 0, result.stderr);
  checkOutput(document, result.stdout);
});
