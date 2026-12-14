import type { Functions } from "../../wasm/js/fluid-channel.d.ts";

/** The Excel error codes that a custom function raises. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

/** The part of the loaded wrapper that the custom functions use. */
export interface Engine {
  readonly f64: Functions;
}

/** Builds the error of the host (`CustomFunctions.Error` in Excel). */
export type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

/** The error used when no host factory is set. */
export class ExcelError extends Error {
  readonly code: ExcelErrorCode;
  constructor(code: ExcelErrorCode, message: string) {
    super(message);
    this.code = code;
  }
}

interface WrapperError extends Error {
  code: string;
  input: string;
  reason: string;
}

let current: Engine | undefined;
let factory: ErrorFactory = (code, message) => new ExcelError(code, message);

/** Sets the loaded wrapper. */
export function setEngine(value: Engine): void {
  current = value;
}

/** Sets the factory of the host errors. */
export function setErrorFactory(value: ErrorFactory): void {
  factory = value;
}

/** Returns the wrapper; throws before `setEngine`. */
export function engine(): Engine {
  if (current === undefined) {
    throw new Error("the engine is not set: call setEngine first");
  }
  return current;
}

function isWrapperError(error: unknown): error is WrapperError {
  return error instanceof Error && error.name === "FluidChannelError";
}

/** Runs one wrapper call; maps `FluidChannelError` to an Excel error. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!isWrapperError(error)) {
      throw error;
    }
    if (error.code === "invalid_input" || error.code === "no_value") {
      throw factory("#NUM!", `${error.code}: ${error.input}: ${error.reason}`);
    }
    throw factory("#VALUE!", `${error.code}: ${error.reason}`);
  }
}
