/*
 * The contract file of the engine as the tests of this directory see it:
 * the calls with their answers that the Rust side pins in
 * crates/guchopa-wasm/tests/fixtures/contract.json, and the types that
 * every call has to fit.
 *
 * The types are checked by the compiler, not by a cast: the script
 * `scripts/generate-contract.js` writes the file out as a module of
 * literals, each held to one of the types below, and the type check of the
 * package compiles it. `readContract` relies on that check.
 */
import type { EngineError, EngineErrorCode, Hand, Puzzle } from "guchopa-player";
import { readFileSync } from "node:fs";
import type { EngineCalls } from "../src/engine/protocol.js";

/**
 * The calls of the module: those that the app makes through its worker, and
 * `solve`. That one is for other hosts, because the puzzles of the app come
 * with their solutions.
 */
export interface ModuleCalls extends EngineCalls {
  solve: { params: { puzzle: Puzzle }; result: Hand[][] };
}

/** The name of a call. */
export type ModuleMethod = keyof ModuleCalls;

/** A call that the engine answers: its parameters and its result have the types of the method. */
export interface Answered<M extends ModuleMethod> {
  method: M;
  params: ModuleCalls[M]["params"];
  result: ModuleCalls[M]["result"];
}

/**
 * A call that the engine refuses although it could read the request: the
 * parameters have the type of the method all the same.
 */
export interface Refused<M extends ModuleMethod> {
  method: M;
  params: ModuleCalls[M]["params"];
  error: EngineError & { code: Exclude<EngineErrorCode, "invalid-request"> };
}

/**
 * A call whose request the engine could not read or make sense of. Its
 * parameters can be anything, which is the point of such a call.
 */
export interface Unreadable<M extends ModuleMethod> {
  method: M;
  params: unknown;
  error: EngineError & { code: "invalid-request" };
}

/** A call of the contract file. */
export type Call<M extends ModuleMethod = ModuleMethod> = M extends ModuleMethod
  ? Answered<M> | Refused<M> | Unreadable<M>
  : never;

/**
 * A type with every part read-only, at every depth. A literal `as const`
 * is read-only throughout, so it is held to this form of a type; nothing
 * else about the type changes.
 */
export type DeepReadonly<T> = unknown extends T
  ? unknown
  : T extends object
    ? { readonly [K in keyof T]: DeepReadonly<T[K]> }
    : T;

const FILE = new URL("../../../crates/guchopa-wasm/tests/fixtures/contract.json", import.meta.url);

/** The calls of the contract file by their names, in the order of the file. */
export function readContract(): Record<string, Call> {
  return JSON.parse(readFileSync(FILE, "utf8")) as Record<string, Call>;
}

/** The calls of one method that have a result, with their names. */
export function answered<M extends ModuleMethod>(method: M): [string, Answered<M>][] {
  return Object.entries(readContract()).flatMap(([name, call]): [string, Answered<M>][] =>
    call.method === method && "result" in call ? [[name, call as Answered<M>]] : [],
  );
}
