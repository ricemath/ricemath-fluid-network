import { FluidNetworkError, STATUS } from "../../wasm/js/fluid-network.js";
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

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof FluidNetworkError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
