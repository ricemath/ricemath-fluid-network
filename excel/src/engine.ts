import { FluidNetworkError } from "../../wasm/js/fluid-network.js";
import type { Loaded } from "../../wasm/js/fluid-network.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Loaded | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Loaded): void {
  current = value;
}

export function engine(): Loaded {
  if (!current) throw new Error("Fluid network engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** An error value for one cell of a result row; the reason is in the text. */
export function cellError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof FluidNetworkError)) throw error;
    const code = error.code === "invalid_input" || error.code === "no_value" ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
