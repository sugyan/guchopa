# guchopa-player

React components for playing [guchopa](../../README.md) puzzles: a board with pointer, touch and
keyboard input, undo and redo, live rule feedback, a check against the solution and a completion
banner. The package also holds the engine contract, the JSON shapes and the `Engine` interface
that a puzzle generator implements, so a host can connect any engine to the player.

## Usage

```tsx
import { Player, type GenerateResult } from "guchopa-player";
import "guchopa-player/styles.css";

function Game({ result, onNewPuzzle }: { result: GenerateResult; onNewPuzzle: () => void }) {
  return (
    <Player
      puzzle={result.puzzle}
      solution={result.solution}
      difficulty={result.difficulty}
      onNewPuzzle={onNewPuzzle}
      onSolved={({ assists }) => console.log("solved", assists)}
    />
  );
}
```

`result` is what `Engine.generate` resolves to. React 19 is a peer dependency. The style sheet is
imported once by the host; the components themselves import no CSS.

A new `puzzle` or `solution` object starts a new game, so keep both stable while a game is in
progress.

### Properties of `Player`

| Property       | Type                              | Meaning                                                                                                                                      |
| -------------- | --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `puzzle`       | `Puzzle`                          | The puzzle to play.                                                                                                                          |
| `solution`     | `Hand[][]`                        | Its unique solution, used for the check and to detect completion.                                                                            |
| `difficulty`   | `Difficulty`                      | Optional. Shown as a badge above the board.                                                                                                  |
| `onNewPuzzle`  | `() => void`                      | Optional. Adds a "New puzzle" button above the board and to the completion banner.                                                           |
| `onSolved`     | `(result) => void`                | Optional. Called each time the board becomes solved, with the number of checks and hints used.                                               |
| `symbols`      | `SymbolSet`                       | Optional. How the hands are drawn and named: `handSymbols` (default) or `letterSymbols`, or a set of your own.                               |
| `messages`     | `Messages`                        | Optional. Every string of the user interface; `defaultMessages` is English.                                                                  |
| `ruleFeedback` | `"live"` \| `"check"`             | Optional. `live` (default) marks rule violations while the board is filled; `check` marks them only around entries that a check has flagged. |
| `theme`        | `"auto"` \| `"light"` \| `"dark"` | Optional. `auto` (default) follows the colour scheme of the system.                                                                          |
| `className`    | `string`                          | Optional. An additional class for the outer element.                                                                                         |

### Input

A tap or click selects a cell and advances it to its next hand: empty, rock, paper (scissors with
three hands) and empty again. Givens can be selected but never change.

The keyboard works while the focus is inside the player, so several players can share a page.

| Key                                 | Action                                                        |
| ----------------------------------- | ------------------------------------------------------------- |
| Arrow keys                          | Move the selection.                                           |
| `1` or `R`, `2` or `P`, `3` or `S`  | Place rock, paper, scissors (scissors only with three hands). |
| `0`, Backspace, Delete              | Empty the cell.                                               |
| Space, Enter                        | Advance the cell like a tap.                                  |
| Ctrl+Z or Cmd+Z                     | Undo.                                                         |
| Ctrl+Shift+Z, Cmd+Shift+Z or Ctrl+Y | Redo.                                                         |
| Escape                              | Remove the selection.                                         |

### Theming

Every rule of the style sheet sits in the cascade layer `guchopa` and under the root class
`.guchopa-player`; all classes start with `guchopa-`. Nothing leaks into the page, and any
unlayered rule of the host wins over the player. That includes broad resets such as
`* { padding: 0 }`: keep those in a layer that is declared before `guchopa`, or scope them.

The look is controlled by custom properties on the root element. Set them in a rule for the class
you pass as `className`:

| Custom property                                                             | Meaning                                                                        |
| --------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `--guchopa-font`                                                            | Font family.                                                                   |
| `--guchopa-radius`                                                          | Corner radius of cells, buttons and panels.                                    |
| `--guchopa-cell-max`                                                        | Largest side of a cell.                                                        |
| `--guchopa-cell-min`                                                        | Smallest side of a cell; a board that does not fit even then scrolls sideways. |
| `--guchopa-board-max`                                                       | Largest width of the board.                                                    |
| `--guchopa-gap`                                                             | Space between two cells.                                                       |
| `--guchopa-color-bg`                                                        | Background of the player.                                                      |
| `--guchopa-color-surface`                                                   | Background of buttons, the dialog and the banner.                              |
| `--guchopa-color-text`                                                      | Text.                                                                          |
| `--guchopa-color-muted`                                                     | Secondary text.                                                                |
| `--guchopa-color-line`                                                      | Borders.                                                                       |
| `--guchopa-color-cell`                                                      | Background of a cell the player fills.                                         |
| `--guchopa-color-given`                                                     | Background of a given cell.                                                    |
| `--guchopa-color-rock`, `--guchopa-color-paper`, `--guchopa-color-scissors` | The hands.                                                                     |
| `--guchopa-color-sign`                                                      | The signs between cells.                                                       |
| `--guchopa-color-select`                                                    | Selection and focus rings.                                                     |
| `--guchopa-color-hint`                                                      | Highlights of a hint.                                                          |
| `--guchopa-color-error`                                                     | Rule violations and wrong entries.                                             |
| `--guchopa-color-success`                                                   | The completion banner.                                                         |

The colours have a light and a dark palette. The dark one applies when the system prefers a dark
colour scheme, or always with `theme="dark"`; `theme="light"` keeps the light one. Animations run
only when the system has no preference for reduced motion.

The board counts its columns from the left on every page, also on one that is written from right
to left. The text around the board follows the direction of the page.

## Building blocks

The player is assembled from parts that a host can also use on its own.

- `Board` draws a puzzle as an accessible grid and reports taps and focus. It shows what it is
  given: the hands, a selection, flagged entries, rule violations (`marks`) and a `highlight` of
  lines, cells, signs, target cells and translucent "ghost" hands, for example to illustrate a
  hint.
- `createGame` and `gameReducer` hold a game as plain, serialisable state: entries, selection,
  undo and redo, the entries flagged by a check, and how much help was used. The reducer is pure;
  actions carry their own timestamps.
- `violations` lists the rule breaks among the filled cells of a board in a fixed order, and
  `violationMarks` turns them into the cells and signs to mark.
- `handSymbols` and `letterSymbols` are the built-in symbol sets.
- The engine contract: `Engine`, `Puzzle`, `GenerateRequest`, `GenerateResult`, `Hint`, `Step` and
  the other shapes, with `engineErrorCode` to read the error code of a rejected call, and
  `isSeed`, `parseSeed` and `randomSeed` for seeds, which are decimal strings.

`guchopa-player/testing` has support for tests and demos: `fixtures`, a handful of puzzles with
their solutions; `createFixtureEngine`, an `Engine` that serves them without WebAssembly; and
`parsePuzzle` and `parseSolution`, which read the text format of the project.

## Development

Run these from the root of the repository:

```bash
npm install
npm run check   # lint, formatting, types and unit tests of every package
npm run build   # the library in packages/player/dist, then the web app
npm run e2e     # browser tests of the web app, against the production build
npm run dev     # development server of the web app; /gallery.html shows the player in many states
```

The sources are in `src/`: `engine/` (contract), `state/` (game state and rules), `symbols/`,
`components/`, `styles/` and `testing/`.
