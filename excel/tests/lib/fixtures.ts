import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export function decode(bits: string): number[] {
  if (bits === "-") return [];
  const view = new DataView(new ArrayBuffer(8));
  return bits.split(",").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export async function rows(path: string | URL): Promise<string[][]> {
  return (await readFile(path, "utf8"))
    .trimEnd()
    .split("\n")
    .filter((line): boolean => !!line && !line.startsWith("#") && !line.startsWith("function\t"))
    .map((line): string[] => line.split("\t"));
}

export async function references(): Promise<string[][]> {
  const path = process.env.RICEMATH_FLUID_NETWORK_RESULTS;
  assert.ok(path, "RICEMATH_FLUID_NETWORK_RESULTS must name native fixture results");
  const all = await rows(path);
  const end = all.pop();
  assert.equal(end?.[0], `END ${String(all.length)}`);
  all.forEach((row, i): void => {
    assert.equal(row.length, 8);
    assert.equal(row[0], "R");
    assert.equal(Number(row[3]), i);
  });
  return all.filter((row): boolean => row[1] === "f64");
}
