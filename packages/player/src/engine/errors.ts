import type { EngineErrorCode } from "./types.js";

const CODES: readonly string[] = [
  "invalid-request",
  "unsupported",
  "target-not-reached",
  "no-solution",
  "not-unique",
  "internal",
] satisfies EngineErrorCode[];

/** What `Engine` methods reject with: an `Error` that carries the engine's error code. */
export type EngineFailure = Error & { code: EngineErrorCode };

function isCode(value: unknown): value is EngineErrorCode {
  return typeof value === "string" && CODES.includes(value);
}

/** Builds the `Error` an `Engine` method rejects with. */
export function createEngineError(code: EngineErrorCode, message: string): EngineFailure {
  return Object.assign(new Error(message), { code });
}

/**
 * Reads the error code from whatever an `Engine` method rejected with. A
 * value without a known code counts as `"internal"`.
 */
export function engineErrorCode(error: unknown): EngineErrorCode {
  if (typeof error === "object" && error !== null && "code" in error && isCode(error.code)) {
    return error.code;
  }
  return "internal";
}

/**
 * Turns anything an engine may throw into the `Error` an `Engine` method
 * rejects with: an `Error` with a known code is passed through, a plain
 * `EngineError` object thrown by the WebAssembly functions is wrapped, and
 * everything else becomes an `"internal"` failure.
 */
export function toEngineError(thrown: unknown): EngineFailure {
  const code = engineErrorCode(thrown);
  if (thrown instanceof Error) {
    return "code" in thrown && thrown.code === code
      ? (thrown as EngineFailure)
      : createEngineError(code, thrown.message);
  }
  if (typeof thrown === "object" && thrown !== null && "message" in thrown) {
    const { message } = thrown;
    if (typeof message === "string") return createEngineError(code, message);
  }
  return createEngineError(code, typeof thrown === "string" ? thrown : "unknown engine failure");
}
