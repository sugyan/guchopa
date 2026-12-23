// @vitest-environment node
/*
 * The type check of the contract file, checked itself. The type check of
 * the package compiles the calls of the file as literals against the types
 * of the player. That only means something if the compiler really refuses a
 * call that does not fit, so this test hands it the file as it is, which has
 * to pass, and copies with one wrong detail each, which all have to fail at
 * that detail.
 *
 * The wrong details are made from the calls of the file, not written out
 * here, so the test goes on working when the Rust side writes the file anew.
 */
import ts from "typescript";
import { beforeAll, describe, expect, it } from "vitest";
import { contractModule } from "../scripts/generate-contract.js";
import { readContract } from "./fixture.js";

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
type Entries = Record<string, Record<string, Json>>;

/** A copy of the contract file that the test may change. */
function contract(): Entries {
  return JSON.parse(JSON.stringify(readContract())) as Entries;
}

function isObject(value: Json | undefined): value is Record<string, Json> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Every object inside a value, the value itself included, outermost first. */
function objectsIn(value: Json | undefined): Record<string, Json>[] {
  if (Array.isArray(value)) return value.flatMap(objectsIn);
  if (!isObject(value)) return [];
  return [value, ...Object.values(value).flatMap(objectsIn)];
}

/** The first object of the file, inside the calls that `where` picks, that `test` accepts. */
function find(
  entries: Entries,
  where: (entry: Record<string, Json>) => boolean,
  test: (value: Record<string, Json>) => boolean,
): Record<string, Json> {
  const found = Object.values(entries).filter(where).flatMap(objectsIn).find(test);
  if (found === undefined) throw new Error("the contract file has no call for this case");
  return found;
}

const answeredBy =
  (method: string) =>
  (entry: Record<string, Json>): boolean =>
    entry.method === method && "result" in entry;
const anyCall = (): boolean => true;
const kind =
  (name: string) =>
  (value: Record<string, Json>): boolean =>
    value.kind === name;

/** One wrong detail: what it is, and how to put it into the file. */
interface Flaw {
  name: string;
  spoil(entries: Entries): void;
  /** A part of what the compiler says about it. */
  message: RegExp;
}

const FLAWS: Flaw[] = [
  {
    name: "a difficulty that does not exist",
    spoil: (entries) => {
      find(entries, answeredBy("generate"), (value) => "difficulty" in value).difficulty = "tricky";
    },
    message: /"tricky"/,
  },
  {
    name: "a result without one of its fields",
    spoil: (entries) => {
      delete find(entries, answeredBy("generate"), (value) => "attempts" in value).attempts;
    },
    message: /'attempts' is missing/,
  },
  {
    name: "a puzzle with a field that the types do not know",
    spoil: (entries) => {
      find(entries, answeredBy("generate"), (value) => "givens" in value).unique = true;
    },
    message: /unique\W+ does not exist/,
  },
  {
    name: "a field with a misspelt name",
    spoil: (entries) => {
      const result = find(entries, answeredBy("generate"), (value) => "generatorVersion" in value);
      result.generator_version = result.generatorVersion ?? null;
      delete result.generatorVersion;
    },
    message: /generator_version\W+ does not exist/,
  },
  {
    name: "a hand that no game has",
    spoil: (entries) => {
      const result = find(entries, answeredBy("generate"), (value) => "solution" in value);
      result.solution = [[3]];
    },
    message: /Type '3' is not assignable/,
  },
  {
    name: "a seed that is a number in a request that was answered",
    spoil: (entries) => {
      find(entries, answeredBy("generate"), (value) => "seed" in value && "rules" in value).seed =
        7;
    },
    message: /'number' is not assignable to type 'string'/,
  },
  {
    name: "a sign with another name",
    spoil: (entries) => {
      find(entries, anyCall, kind("sign")).sign = "equal";
    },
    message: /"equal"/,
  },
  {
    name: "a technique that the ladder does not have",
    spoil: (entries) => {
      find(entries, answeredBy("hint"), (value) => "technique" in value).technique = "guess";
    },
    message: /"guess"/,
  },
  {
    name: "a reason of an unknown kind",
    spoil: (entries) => {
      find(entries, answeredBy("hint"), kind("quota-full")).kind = "quota";
    },
    message: /"quota"/,
  },
  {
    name: "a pair of three cells",
    spoil: (entries) => {
      const pair = find(entries, answeredBy("hint"), kind("pair"));
      if (!Array.isArray(pair.cells)) throw new Error("a pair has no cells");
      pair.cells = [...pair.cells, { row: 0, col: 0 }];
    },
    message: /Source has 3 element\(s\) but target allows only 2/,
  },
  {
    name: "a last-pair without what its trial breaks",
    spoil: (entries) => {
      delete find(entries, answeredBy("hint"), kind("last-pair")).witness;
    },
    message: /'witness' is missing/,
  },
  {
    name: "a group-count without one of its lists of groups",
    spoil: (entries) => {
      delete find(entries, answeredBy("hint"), kind("group-count")).triples;
    },
    message: /'triples' is missing/,
  },
  {
    name: "a capped pair without its cap",
    spoil: (entries) => {
      delete find(entries, answeredBy("hint"), (value) => "cap" in value && !("kind" in value)).cap;
    },
    message: /'cap' is missing/,
  },
  {
    name: "an action of an unknown kind",
    spoil: (entries) => {
      find(entries, answeredBy("hint"), kind("eliminate")).kind = "strike";
    },
    message: /"strike"/,
  },
  {
    name: "a last-hand that rules out one of the two other hands only",
    spoil: (entries) => {
      const reason = find(entries, answeredBy("hint"), kind("last-hand"));
      if (!Array.isArray(reason.excluded)) throw new Error("a last-hand excludes nothing");
      reason.excluded = reason.excluded.slice(0, 1);
    },
    message: /Source has 1 element\(s\) but target requires 2/,
  },
  {
    name: "an exclusion of an unknown kind",
    spoil: (entries) => {
      find(entries, answeredBy("hint"), kind("pair-capped")).kind = "capped";
    },
    message: /"capped"/,
  },
  {
    name: "a look through a sign that leads to no cell",
    spoil: (entries) => {
      delete find(entries, answeredBy("hint"), kind("linked")).via;
    },
    message: /'via' is missing/,
  },
  {
    name: "a unit with two states",
    spoil: (entries) => {
      const unit = find(entries, answeredBy("hint"), (value) => "states" in value);
      if (!Array.isArray(unit.states)) throw new Error("a unit has no states");
      unit.states = unit.states.slice(0, 2);
    },
    message: /Source has 2 element\(s\) but target requires 3/,
  },
  {
    name: "a state that is out and does not say why",
    spoil: (entries) => {
      delete find(entries, answeredBy("hint"), (value) => value.status === "dead").dead;
    },
    message: /'dead' is missing/,
  },
  {
    name: "a hand-fit without its ways",
    spoil: (entries) => {
      delete find(entries, answeredBy("hint"), kind("hand-fit")).fits;
    },
    message: /'fits' is missing/,
  },
  {
    name: "a contradiction of an unknown kind",
    spoil: (entries) => {
      find(entries, answeredBy("hint"), kind("no-place")).kind = "no-room";
    },
    message: /"no-room"/,
  },
  {
    name: "a note that is a hand and no list of hands",
    spoil: (entries) => {
      find(entries, answeredBy("hint"), (value) => "notes" in value).notes = [[1]];
    },
    message: /Type 'number' is not assignable/,
  },
  {
    name: "a round that is a text",
    spoil: (entries) => {
      find(entries, answeredBy("hint"), (value) => "round" in value).round = "1";
    },
    message: /'string' is not assignable to type 'number'/,
  },
  {
    name: "a hint of an unknown kind",
    spoil: (entries) => {
      find(entries, answeredBy("hint"), kind("solved")).kind = "done";
    },
    message: /"done"/,
  },
  {
    name: "a board under another name in a request for a hint",
    spoil: (entries) => {
      const params = find(entries, answeredBy("hint"), (value) => "board" in value);
      params.grid = params.board ?? null;
      delete params.board;
    },
    message: /grid\W+ does not exist/,
  },
  {
    name: "a board in a request to solve",
    spoil: (entries) => {
      find(entries, answeredBy("solve"), (value) => "puzzle" in value).board = { cells: [[0]] };
    },
    message: /board\W+ does not exist/,
  },
  {
    name: "a solution with an empty cell",
    spoil: (entries) => {
      find(entries, answeredBy("solve"), (value) => "result" in value).result = [[0, null]];
    },
    message: /Type 'null' is not assignable/,
  },
  {
    name: "a tier of the ladder that does not exist",
    spoil: (entries) => {
      find(entries, answeredBy("info"), (value) => "technique" in value).difficulty = "trivial";
    },
    message: /"trivial"/,
  },
  {
    name: "a technique in the ladder of a game that does not exist",
    spoil: (entries) => {
      const game = find(
        entries,
        answeredBy("info"),
        (value) => "sizes" in value && "techniques" in value,
      );
      find({ game }, anyCall, (value) => "technique" in value).technique = "last-guess";
    },
    message: /"last-guess"/,
  },
  {
    name: "an error code that the contract does not have",
    spoil: (entries) => {
      find(entries, anyCall, (value) => value.code === "unsupported").code = "not-offered";
    },
    message: /"not-offered"/,
  },
  {
    name: "a method that the engine does not have",
    spoil: (entries) => {
      find(entries, answeredBy("info"), (value) => "method" in value).method = "rate";
    },
    message: /"rate"/,
  },
  {
    name: "a call without an answer",
    spoil: (entries) => {
      delete find(entries, answeredBy("generate"), (value) => "result" in value).result;
    },
    message: /'result' is missing/,
  },
];

/** The compiler's findings for modules of calls, by the name of the module. */
function compile(modules: Record<string, string>): Record<string, string[]> {
  const directory = new URL(".", import.meta.url);
  const config = ts.getParsedCommandLineOfConfigFile(
    ts.sys.resolvePath(new URL("../tsconfig.contract.json", directory).pathname),
    undefined,
    { ...ts.sys, onUnRecoverableConfigFileDiagnostic: () => undefined },
  );
  if (config === undefined) throw new Error("tsconfig.contract.json cannot be read");

  // The modules exist in memory only, next to where the script writes the real one.
  const paths = new Map(
    Object.entries(modules).map(([name, text]) => [
      ts.sys.resolvePath(new URL(`generated/${name}.ts`, directory).pathname),
      text,
    ]),
  );
  const options: ts.CompilerOptions = { ...config.options, incremental: false };
  delete options.tsBuildInfoFile;
  const disk = ts.createCompilerHost(options);
  const host: ts.CompilerHost = {
    ...disk,
    fileExists: (path) => paths.has(path) || disk.fileExists(path),
    readFile: (path) => paths.get(path) ?? disk.readFile(path),
    getSourceFile: (path, languageVersion, ...rest) => {
      const text = paths.get(path);
      return text === undefined
        ? disk.getSourceFile(path, languageVersion, ...rest)
        : ts.createSourceFile(path, text, languageVersion, true);
    },
  };

  const program = ts.createProgram({ rootNames: [...paths.keys()], options, host });
  return Object.fromEntries(
    [...paths.keys()].map((path, index) => {
      const source = program.getSourceFile(path);
      const found = [
        ...program.getSyntacticDiagnostics(source),
        ...program.getSemanticDiagnostics(source),
      ];
      const name = Object.keys(modules)[index] ?? "";
      return [name, found.map((item) => ts.flattenDiagnosticMessageText(item.messageText, "\n"))];
    }),
  );
}

describe("the compiler and the calls of the contract file", () => {
  let findings: Record<string, string[]> = {};

  beforeAll(() => {
    const modules: Record<string, string> = { intact: contractModule(contract()) };
    FLAWS.forEach((flaw, index) => {
      const entries = contract();
      flaw.spoil(entries);
      modules[`flaw-${index}`] = contractModule(entries);
    });
    findings = compile(modules);
  }, 120_000);

  it("accepts the file as it is", () => {
    expect(Object.keys(readContract()).length).toBeGreaterThan(0);
    expect(findings.intact).toEqual([]);
  });

  it.each(FLAWS.map((flaw, index) => ({ ...flaw, index })))(
    "refuses $name",
    ({ index, message }) => {
      const found = findings[`flaw-${index}`] ?? [];
      expect(found).not.toEqual([]);
      expect(found.join("\n")).toMatch(message);
    },
  );
});
