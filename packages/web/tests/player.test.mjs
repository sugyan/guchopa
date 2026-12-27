// The installed player against the engine of this repository. The engine sends a
// hint as data and the player has the words for it, but the player comes from
// another repository. Here it tells every step of the contract file, and it has
// to have a text for every name that the engine sends.
//
// The module is built first, and `npm ci` installs it with the player:
//
//     wasm-pack build crates/guchopa-wasm --target web --release
//     cd packages/web && npm ci && npm test

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, it } from "node:test";

import { info, initSync } from "guchopa-wasm";
import { defaultMessages, handSymbols, hintFrames } from "puzzle-players/guchopa";

const TEACH_THE_PLAYER =
  "The player has to learn this first, in web/players/guchopa of the repository sugyan/rizume. " +
  "Then put the tag of a build that knows it into packages/web/package.json, as the version of " +
  "puzzle-players, and bring the lock file up to date with npm install.";

const crate = new URL("../../../crates/guchopa-wasm/", import.meta.url);
const read = (path) => readFileSync(new URL(path, crate));

initSync({ module: read("pkg/guchopa_wasm_bg.wasm") });
const engine = info();

/** The games with their ladders. That of the two-hand game stands at the top of `info`. */
const games = engine.games.map(({ rules, sizes, techniques = engine.techniques }) => ({
  hands: rules.hands,
  techniques,
  styles: sizes.flatMap(({ styles }) => styles),
}));

/** The calls of the contract file that a step answers, with their names. */
const hints = Object.entries(JSON.parse(read("tests/fixtures/contract.json"))).filter(
  ([, { method, result }]) => method === "hint" && result?.kind === "step",
);

/** Every text and number in what a frame says, and what is missing there as `undefined`. */
const valuesIn = (said) =>
  typeof said === "object" && said !== null ? Object.values(said).flatMap(valuesIn) : [said];

/** Whether a value is what a field that is missing or has another name leaves. */
const isGap = (value) => value === "" || /undefined|NaN/.test(String(value));

describe("the player tells every step of the contract file", () => {
  for (const [name, { params, result }] of hints) {
    const { puzzle, board } = params;
    const { step } = result;

    it(name, () => {
      const failure = (what) =>
        `The player does not understand the step of "${name}", a ${step.technique} ` +
        `with ${puzzle.rules.hands} hands: ${what}. ${TEACH_THE_PLAYER}`;

      let frames;
      try {
        frames = hintFrames(step, {
          puzzle,
          cells: board.cells,
          symbols: handSymbols,
          messages: defaultMessages,
        });
      } catch (error) {
        assert.fail(failure(error.message));
      }

      // The first frame says where to look, and what follows explains the step.
      assert.ok(frames.length >= 2, failure(`it makes ${frames.length} frames of it`));
      for (const { title, pieces } of frames) {
        assert.ok(pieces.length > 0, failure(`the frame "${title}" is empty`));
        for (const value of valuesIn([title, pieces])) {
          assert.ok(!isGap(value), failure(`the frame "${title}" says "${value}"`));
        }
      }
      // The last frame offers the step, so its board shows what the step does.
      const shown = frames.at(-1).highlight.ghosts;
      assert.deepEqual(shown, step.actions, failure("its last frame does not show the actions"));
    });
  }

  for (const { hands, techniques } of games) {
    it(`with ${hands} hands these are steps of every technique`, () => {
      const told = new Set(
        hints
          .filter(([, { params }]) => params.puzzle.rules.hands === hands)
          .map(([, { result }]) => result.step.technique),
      );
      const missing = techniques
        .map(({ technique }) => technique)
        .filter((name) => !told.has(name));
      assert.ok(
        missing.length === 0,
        `The contract file has no step with ${hands} hands for ${missing.join(", ")}, so nothing ` +
          "shows whether the player understands one. Add a hint with such a step to the calls of " +
          "crates/guchopa-wasm/tests/contract.rs and write the file anew.",
      );
    });
  }
});

describe("the player has a text for every name of the engine", () => {
  const { app, difficulty, hints: words } = defaultMessages;
  const styles = games.flatMap((game) => game.styles);
  const techniques = games.flatMap((game) => game.techniques);

  const check = (kind, names, text) => {
    it(`for every ${kind}`, () => {
      const missing = [...new Set(names)].filter((name) => !text(name));
      assert.ok(
        missing.length === 0,
        `The player has no text for the ${kind} ${missing.join(", ")}. ${TEACH_THE_PLAYER}`,
      );
    });
  };

  check(
    "technique",
    techniques.map(({ technique }) => technique),
    (name) => words.technique[name]?.name && words.technique[name].description,
  );
  check(
    "difficulty",
    [...techniques.map((entry) => entry.difficulty), ...styles.flatMap((s) => s.difficulties)],
    (name) => difficulty[name],
  );
  check(
    "style",
    styles.map(({ style }) => style),
    (name) => app.styleName[name],
  );
});
