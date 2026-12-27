// The types that check.mjs holds the calls of the contract file to. All of them are
// made of the types that the player exports.

import type {
  BoardState,
  EngineError,
  EngineErrorCode,
  EngineInfo,
  GenerateRequest,
  GenerateResult,
  Hand,
  Hint,
  Puzzle,
} from "puzzle-players/guchopa";

/**
 * The functions of the module: what each takes and what it answers with. The
 * player never calls `solve`, but it has the types of a puzzle and of a solution.
 */
interface Calls {
  generate: { params: GenerateRequest; result: GenerateResult };
  hint: { params: { puzzle: Puzzle; board: BoardState }; result: Hint };
  info: { params: null; result: EngineInfo };
  solve: { params: { puzzle: Puzzle }; result: Hand[][] };
}

/** A call with a result. */
export interface Answered<Method extends keyof Calls> {
  method: Method;
  params: Calls[Method]["params"];
  result: Calls[Method]["result"];
}

/** A call that the engine refuses although its request is well formed. */
export interface Refused<Method extends keyof Calls> {
  method: Method;
  params: Calls[Method]["params"];
  error: EngineError & { code: Exclude<EngineErrorCode, "invalid-request"> };
}

/** A call that the engine cannot make sense of. Its request can be anything. */
export interface Unreadable<Method extends keyof Calls> {
  method: Method;
  params: unknown;
  error: EngineError & { code: "invalid-request" };
}
