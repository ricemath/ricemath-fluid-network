import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/fluid-network.js";
import { setEngine } from "../src/engine.ts";
import {
  emitter_flow,
  hazen_williams_loss,
  ldlt_solve,
  pump_curve_one_point,
  reynolds,
  tank_area,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts module.wasm");
setEngine(await load(await readFile(path)));

type Cell = number | number[][];
function display(formula: string, calculate: () => Cell): void {
  try {
    const value = calculate();
    const text =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(" | "),
            )
            .join("; ");
    console.log(`${formula} => ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} => ${error.message}`);
  }
}

console.log("Formula => Cell values (spill columns separated by |)");
display("=FLUIDNETWORK.REYNOLDS(0.1,0.2,0.000001)", (): Cell => reynolds(0.1, 0.2, 0.000001));
display("=FLUIDNETWORK.HAZEN_WILLIAMS_LOSS(0.1,1000,0.3,130)", (): Cell =>
  hazen_williams_loss(0.1, 1000, 0.3, 130),
);
display("=FLUIDNETWORK.EMITTER_FLOW(0.001,0.5,20)", (): Cell => emitter_flow(0.001, 0.5, 20));
display("=FLUIDNETWORK.PUMP_CURVE_ONE_POINT(0.1,50)", (): Cell => pump_curve_one_point(0.1, 50));
display("=FLUIDNETWORK.TANK_AREA({0,1,0,5,2})", (): Cell => tank_area([[0, 1, 0, 5, 2]]));
display("=FLUIDNETWORK.REYNOLDS(0.1,0,0.000001)", (): Cell => reynolds(0.1, 0, 0.000001));
display("=FLUIDNETWORK.LDLT_SOLVE({0},{1})", (): Cell => ldlt_solve([[0]], [[1]]));
