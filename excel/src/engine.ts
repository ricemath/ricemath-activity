import { ActivityError, STATUS } from "../../wasm/js/activity.js";
import type { Activity } from "../../wasm/js/activity.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: Activity | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Activity): void {
  current = value;
}

export function engine(): Activity {
  if (!current) throw new Error("Activity engine is not initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** A cell that shows an Excel error; the message is the reason. */
export function errorCell(code: ExcelErrorCode, message: string): unknown {
  return errorFactory(code, message);
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof ActivityError)) throw error;
    const kind = error.status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
