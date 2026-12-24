import type { EngineErrorCode } from "./types.js";
/** What `Engine` methods reject with: an `Error` that carries the engine's error code. */
export type EngineFailure = Error & {
    code: EngineErrorCode;
};
/** Builds the `Error` an `Engine` method rejects with. */
export declare function createEngineError(code: EngineErrorCode, message: string): EngineFailure;
/**
 * Reads the error code from whatever an `Engine` method rejected with. A
 * value without a known code counts as `"internal"`.
 */
export declare function engineErrorCode(error: unknown): EngineErrorCode;
/**
 * Turns anything an engine may throw into the `Error` an `Engine` method
 * rejects with: an `Error` with a known code is passed through, a plain
 * `EngineError` object thrown by the WebAssembly functions is wrapped, and
 * everything else becomes an `"internal"` failure.
 */
export declare function toEngineError(thrown: unknown): EngineFailure;
