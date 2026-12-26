// src/engine/errors.ts
var CODES = [
	"invalid-request",
	"unsupported",
	"target-not-reached",
	"no-solution",
	"not-unique",
	"internal"
];
function isCode(value) {
	return typeof value === "string" && CODES.includes(value);
}
/** Builds the `Error` an `Engine` method rejects with. */
function createEngineError(code, message) {
	return Object.assign(new Error(message), { code });
}
/**
* Reads the error code from whatever an `Engine` method rejected with. A
* value without a known code counts as `"internal"`.
*/
function engineErrorCode(error) {
	if (typeof error === "object" && error !== null && "code" in error && isCode(error.code)) return error.code;
	return "internal";
}
/**
* Turns anything an engine may throw into the `Error` an `Engine` method
* rejects with: an `Error` with a known code is passed through, a plain
* `EngineError` object thrown by the WebAssembly functions is wrapped, and
* everything else becomes an `"internal"` failure.
*/
function toEngineError(thrown) {
	const code = engineErrorCode(thrown);
	if (thrown instanceof Error) return "code" in thrown && thrown.code === code ? thrown : createEngineError(code, thrown.message);
	if (typeof thrown === "object" && thrown !== null && "message" in thrown) {
		const { message } = thrown;
		if (typeof message === "string") return createEngineError(code, message);
	}
	return createEngineError(code, typeof thrown === "string" ? thrown : "unknown engine failure");
}
export { createEngineError, engineErrorCode, toEngineError };
