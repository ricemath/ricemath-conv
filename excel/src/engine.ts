import { ConvError, STATUS } from "../../wasm/js/conv.js";
import type { ConvModule } from "../../wasm/js/conv.js";

export const ExcelErrorCode = Object.freeze({ NUM: "#NUM!", NA: "#N/A", VALUE: "#VALUE!" });
export type ExcelErrorCode = (typeof ExcelErrorCode)[keyof typeof ExcelErrorCode];
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: ConvModule | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

/** Supply the loaded wasm wrapper. */
export function setEngine(value: ConvModule): void {
  current = value;
}

/** Return the wrapper after initialization. */
export function engine(): ConvModule {
  if (!current) throw new Error("Excel engine has not been set");
  return current;
}

/** Supply the Office.js CustomFunctions.Error adapter. */
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** Map wrapper failures to spreadsheet errors, preserving other exceptions. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof ConvError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? ExcelErrorCode.NUM
        : ExcelErrorCode.VALUE;
    throw errorFactory(code, `${error.input || "length"}: ${error.reason || error.code}`);
  }
}

/** Check a whole number before passing it to the wasm32 wrapper. */
export function integer(value: number, name: string, min = 1, max = 2 ** 32 - 1): number {
  if (!Number.isInteger(value) || value < min || value > max) {
    throw new ConvError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      `expected integer ${String(min)}..${String(max)}`,
    );
  }
  return value;
}
