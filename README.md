# guchopa-player

> This is the built package, as the branch `player-dist` of the guchopa repository holds it. It is
> assembled from `packages/player` of that repository. Where this text speaks of the workspace, of
> scripts or of the sources, as at the start of "Installing" and under "Development", it describes
> the repository and not this package.

React components for playing guchopa puzzles: a board with pointer, touch and
keyboard input, undo and redo, live rule feedback, a check against the solution, hints that explain
the next step, a description of the rules, and a completion banner. The game with three hands adds
notes and automatic candidates. `PuzzleApp` puts a form for new puzzles around the player. The
package also holds the engine contract, the JSON shapes and the `Engine` interface that a puzzle
generator implements, so a host can connect any engine to the player.

## Installing

Inside this repository the package is a member of the npm workspace: a package of the workspace
lists `"guchopa-player": "*"` among its dependencies, and `npm install` at the root links it.
`npm run build -w guchopa-player` builds it into `dist/`, which is what the entry points of the
package name.

Another project installs the built package from the branch `player-dist` of the repository, which
holds the ES modules, their type declarations and one style sheet, and needs no build step of its
own:

```bash
npm install github:<owner>/<repository>#player-dist
```

The branch is rebuilt by every change to the player on `main` and holds a single commit, the
latest build. The lock file of the project records the commit that it installed, and
`npm update guchopa-player` moves the project to the latest build.

Every build also has a tag that never moves: `player-dist-` followed by the first eight characters
of the commit of `main` that it was built from. The tag keeps a build in the repository after the
branch has gone on, so `npm ci` still finds the commit of a lock file, and a project that wants to
stay on one build names the tag in place of the branch:

```bash
npm install github:<owner>/<repository>#player-dist-<commit>
```

A build has no version number of its own; its tag names it. The modules are not minified and come
without source maps. `scripts/build-player-dist.sh` assembles the same package locally.

The host provides:

- React 19 and React DOM 19, the peer dependencies; the package bundles neither;
- an `Engine`, the asynchronous interface exported by the package that generates puzzles and
  answers hints. The package ships no engine for real play; `createFixtureEngine` of
  `guchopa-player/testing` serves a few fixed puzzles, which is enough to try the components;
- a bundler that resolves the imports of ES modules and takes a CSS file as an import, such as
  Vite.

The components keep state and use the hooks of React, and no module of the package is marked
`"use client"`. An application with React Server Components, such as the App Router of Next.js,
imports the package in a module of its own that starts with `"use client"`, creates the engine
there and lets its server components render what that module exports; the import fails in a server
component itself. Rendering on the server and hydrating in the browser need nothing else.

The package works with the TypeScript module resolutions `bundler` and `node16`. From version 6
on, TypeScript checks the import of the style sheet by default; the declaration for CSS files that
a bundler brings along, such as the types `vite/client`, satisfies it. A minimal host:

```tsx
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { PuzzleApp, type Engine } from "guchopa-player";
import { createFixtureEngine } from "guchopa-player/testing";
import "guchopa-player/styles.css";

// Any implementation of Engine will do; this one serves the fixture puzzles.
const engine: Engine = createFixtureEngine();

const root = document.getElementById("root");
if (root === null) throw new Error("The page has no #root element.");

createRoot(root).render(
  <StrictMode>
    <PuzzleApp engine={engine} initialRequest={{ rules: { hands: 2 }, size: 6, seed: "0" }} />
  </StrictMode>,
);
```

Every style of the sheet lies in the cascade layer `guchopa` and under the class `guchopa-player`
of the outer element of the components, so the sheet leaves the rest of the page alone.

## Usage

There are two ways in: `PuzzleApp` is the whole app around an engine, and `Player` plays one puzzle
that the host provides.

### The whole app

```tsx
import { PuzzleApp, type Engine } from "guchopa-player";
import "guchopa-player/styles.css";

function Game({ engine }: { engine: Engine }) {
  return <PuzzleApp engine={engine} onGenerated={(request) => console.log(request.seed)} />;
}
```

`PuzzleApp` asks the engine what it offers and builds a form from the answer: the size of the
board, the clue style, the difficulty and an optional seed. It offers only what the engine lists
for the chosen size and style. The choice of the game appears when the engine lists more than one, as
pictures of the hands of each game with its name for assistive technology and as a tooltip; a change
of the game settles the size, the style and the difficulty on what comes nearest in that game. The
form starts with the easiest puzzles of 6 by 6 cells with mixed clues, or what comes
nearest to them. Where another size or style does not have the chosen difficulty, the hardest one
below it takes its place, or the easiest one when none is below it.

The difficulties of that list are those that can be asked for. A puzzle that is asked for
without one, with the choice "Any", has whatever rating came up, and that can be a rating that
the list does not hold: the badge above the board then shows it, and the form stays as it was.
"Any" is chosen only by a person or by an initial request without a difficulty, never by the form
itself: the generator of this project makes a puzzle of either game comfortable, in the way that
How to play describes, when an easy or a medium one is
asked for, and a puzzle without a difficulty need not be, even when it turns out to be easy or medium.
There is one exception. A three-hand puzzle without a difficulty is made under the last difficulty of
its list, which is easy for 6 by 6 cells without signs, so those puzzles are comfortable as well.

"Generate" shows the puzzle in a `Player`, with the seed and the settings in a line under it; "New
puzzle" returns to the form with the settings kept and the seed field empty, so the next puzzle is
another one. The automatic candidates of the three-hand game stay on or off from one puzzle to the
next. When the engine turns a request down, the form says why, in the place of the help text under
the seed field, so the button that sends the form stays where it is.

While the engine works on a request, the button of the form is busy and a Cancel button stands
next to it; the rest of the form stays usable. Cancel withdraws the request, and so does any
change to the settings or the seed, because the form then asks for another puzzle. The engine is
not interrupted: the answer to a withdrawn request is dropped when it arrives.

While the engine has not said what it offers, the app shows a notice in place of the form. When
the engine fails to say it, or has not said it after six seconds, the notice offers to try again;
`onRetry` tells the host, whose engine may need a new start before the app asks again. The
notice for an initial request offers to cancel once the wait has lasted half a second: most
waits are shorter, and a button that appears where another one was just pressed must not catch
the second press of a double click.

The app is a group with a name for assistive technology: the puzzle on show with its settings
and its seed, or else a general one. It takes the focus when a press of a button replaces the
view under that button, for example when a puzzle arrives, so the puzzle is announced and the
keyboard stays where the next step is. A request that is cancelled from the form leaves the
focus on the button that sends the form, and the form announces that a puzzle is being generated
when that takes more than a moment.

| Property           | Type                               | Meaning                                                                                                                                                                    |
| ------------------ | ---------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `engine`           | `Engine`                           | Where the puzzles and the hints come from. Keep it stable; give the app a new `key` to change it.                                                                          |
| `initialRequest`   | `GenerateRequest` \| `null`        | Optional. A request to generate instead of showing the form, for example from a link. Read once, at mount; see below.                                                      |
| `onGenerated`      | `(request, result) => void`        | Optional. A puzzle is on show. The request is the one that the engine answered and holds the seed that was used, so the same request gives the same puzzle.                |
| `onCleared`        | `() => void`                       | Optional. The app went back to its form: "New puzzle" was pressed, or the initial request was cancelled.                                                                   |
| `onRetry`          | `() => void`                       | Optional. "Try again" was pressed: the engine could not say what it offers, or took too long. The app asks again right after the call; a host starts its engine anew here. |
| `onSolved`         | `(result) => void`                 | Optional. As for `Player`.                                                                                                                                                 |
| `celebrate`        | `boolean`                          | Optional. As for `Player`.                                                                                                                                                 |
| `completionBanner` | `"scroll"` \| `"show"` \| `"none"` | Optional. As for `Player`.                                                                                                                                                 |
| `hintPlacement`    | `"below"` \| `"beside"`            | Optional. Where the hint panel of the player goes; see [Hints](#hints).                                                                                                    |
| `symbols`          | `SymbolSet`                        | Optional. As for `Player`.                                                                                                                                                 |
| `messages`         | `Messages`                         | Optional. As for `Player`; the strings of the form are under `app`.                                                                                                        |
| `theme`            | `"auto"` \| `"light"` \| `"dark"`  | Optional. As for `Player`.                                                                                                                                                 |
| `className`        | `string`                           | Optional. An additional class for the outer element.                                                                                                                       |

An initial request is generated as soon as the engine has said what it offers, and it is held to
that list like the form: where the engine does not offer its game, its size, its style or its
difficulty, the nearest request that the engine offers is generated in its place, with the same
seed. The nearest size is taken, mixed clues or else the first style in place of a style that the
size does not have, and for a difficulty that the size and style do not offer the hardest one
below it, or the easiest one. A request without a difficulty stays one, so an old link leads to
the puzzle that it always led to. `onGenerated` reports the request that was generated.

The app keeps nothing outside itself: it never reads or writes the address bar or the storage of
the browser. A host that wants links to puzzles passes the request of a link as `initialRequest`
and writes the request it gets from `onGenerated` into the address, as the web app of this
repository does. To show another request later, give the app a new `key`.

### One puzzle

```tsx
import { Player, type Engine, type GenerateResult } from "guchopa-player";
import "guchopa-player/styles.css";

interface GameProps {
  engine: Engine;
  result: GenerateResult;
  onNewPuzzle: () => void;
}

function Game({ engine, result, onNewPuzzle }: GameProps) {
  return (
    <Player
      puzzle={result.puzzle}
      solution={result.solution}
      difficulty={result.difficulty}
      engine={engine}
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

The completion banner appears under the controls, in the place of the line that reports a check,
so the board and the buttons stay where they are when the last cell is filled. Both lie in the element
of the class `guchopa-outcome` under the controls. Where the window ends above that place, the page
scrolls just far enough to show the banner, and the line whenever it has something new to say; for
the line it never scrolls so far that the cell or the button that has the focus goes out of view,
unless the player stands in a shadow tree, where it does not learn what has the focus. The page
scrolls to both at once, and so it does to make room for a hint, also where it asks for smooth
scrolling. To a cell that is reached with the arrow keys the browser scrolls, in the way the page asks
for. For a host that wants the page to stay where it is when the board becomes solved, the property
`completionBanner` takes away the scroll to the banner (`show`), or the banner as well (`none`);
without the banner the line keeps its room, so an entry that solves the board does not make the
player lower. A hint that closes because it has solved the board still does, and so does a message
of two lines that goes away with the last entry.

### Properties of `Player`

| Property                 | Type                               | Meaning                                                                                                                                                                                                                                                                                                                                                                                     |
| ------------------------ | ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `puzzle`                 | `Puzzle`                           | The puzzle to play.                                                                                                                                                                                                                                                                                                                                                                         |
| `solution`               | `Hand[][]`                         | Its unique solution, used for the check and to detect completion.                                                                                                                                                                                                                                                                                                                           |
| `difficulty`             | `Difficulty`                       | Optional. Shown as a badge above the board.                                                                                                                                                                                                                                                                                                                                                 |
| `engine`                 | `Pick<Engine, "hint">`             | Optional. Where hints come from; adds the Hint button.                                                                                                                                                                                                                                                                                                                                      |
| `assist`                 | `"hint"` \| `"check"` \| `"none"`  | Optional. The buttons for help: `hint` (default) for Check and Hint, `check` for Check alone, `none` for neither; see [Hints](#hints).                                                                                                                                                                                                                                                      |
| `hintPlacement`          | `"below"` \| `"beside"`            | Optional. Where the hint panel goes; see [Hints](#hints).                                                                                                                                                                                                                                                                                                                                   |
| `onNewPuzzle`            | `() => void`                       | Optional. Adds a "New puzzle" button above the board and to the completion banner. While a game is in progress, the button above the board asks before it leaves it.                                                                                                                                                                                                                        |
| `howToPlay`              | `boolean`                          | Optional. `false` removes the "?" button above the board; see [How to play](#how-to-play).                                                                                                                                                                                                                                                                                                  |
| `autoCandidates`         | `boolean`                          | Optional. Three-hand game only: whether a game starts with [automatic candidates](#notes-and-automatic-candidates). Default: `false`. Read when a game starts.                                                                                                                                                                                                                              |
| `onAutoCandidatesChange` | `(on) => void`                     | Optional. The switch of the automatic candidates was used, for a host that keeps the choice from one puzzle to the next.                                                                                                                                                                                                                                                                    |
| `onSolved`               | `(result) => void`                 | Optional. Called each time the board becomes solved, with the number of checks and hints used.                                                                                                                                                                                                                                                                                              |
| `celebrate`              | `boolean`                          | Optional. `false` keeps the hands of a solved board from hopping, for a host that celebrates in its own way, from `onSolved`. Default: `true`.                                                                                                                                                                                                                                              |
| `completionBanner`       | `"scroll"` \| `"show"` \| `"none"` | Optional. What the player does under the controls when the board becomes solved: `scroll` (default) shows the completion banner and scrolls the page to it, `show` shows the banner and does not scroll to it, `none` does neither. For a host that shows the result of a game itself, from `onSolved`. In every case the board is marked and announced as solved and `onSolved` is called. |
| `onAction`               | `(action) => void`                 | Optional. Called with every action of the game, so that a host can record it; see [Recording a game](#recording-a-game).                                                                                                                                                                                                                                                                    |
| `onHintRequest`          | `() => void`                       | Optional. Called each time the person asks for a hint, before the engine answers and whether or not a hint comes of it.                                                                                                                                                                                                                                                                     |
| `symbols`                | `SymbolSet`                        | Optional. How the hands are drawn and named: `handSymbols` (default) or `letterSymbols`, or a set of your own.                                                                                                                                                                                                                                                                              |
| `messages`               | `Messages`                         | Optional. Every string of the user interface; `defaultMessages` is English. See [Languages](#languages).                                                                                                                                                                                                                                                                                    |
| `ruleFeedback`           | `"live"` \| `"check"`              | Optional. `live` (default) marks rule violations while the board is filled; `check` marks them only around entries that a check has flagged.                                                                                                                                                                                                                                                |
| `theme`                  | `"auto"` \| `"light"` \| `"dark"`  | Optional. `auto` (default) follows the colour scheme of the system.                                                                                                                                                                                                                                                                                                                         |
| `className`              | `string`                           | Optional. An additional class for the outer element.                                                                                                                                                                                                                                                                                                                                        |

### Input

With two hands, a tap or click selects a cell and advances it to its next hand: empty, rock, paper
and empty again. Givens can be selected but never change.

With three hands, a tap or click only selects the cell. A palette under the board fills it: a
button for every hand and one to erase. A hand replaces what the cell holds, and pressed once more
it is taken back. A button that would do nothing, because no cell is selected or the hand of the
cell is given, is disabled. Its description tells assistive technology why, and pressing it writes
the reason under the buttons.

The keyboard works while the focus is inside the player, so several players can share a page. While
the focus is there, the Escape key closes a `<dialog>` of the host only when the player has nothing
left that the key closes: no dialog of its own, no open hint and no selection. A press on an empty
place of the player, or on something of the host, takes the focus away, and the key is the host's
again. Code of the host that listens
for keys itself, as that of a dialog made of other elements does, hears every Escape. The player
calls `preventDefault` on every Escape that it uses: one that closes the rules, the question before a
reset or the question before leaving a game, one that closes a hint, and one that takes the selection
away. A listener of the host sees that mark when it runs after the player: a handler that React calls
for an element around the player (`onKeyDown`), or a listener on the document or on the window while
the event bubbles. A listener of the capture phase, and one that `addEventListener` puts on an element
inside the root of React, hear the key before the player does.

| Key                                 | Action                                                                                                            |
| ----------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Arrow keys                          | Move the selection.                                                                                               |
| `1` or `R`, `2` or `P`, `3` or `S`  | Place rock, paper, scissors (scissors only with three hands). With three hands, the same key takes the hand back. |
| `N`                                 | Turn the notes on or off, with three hands only. While they are on, the keys of the hands write notes.            |
| `0`, Backspace, Delete              | Empty the cell, or clear the note of an empty one.                                                                |
| Space, Enter                        | Advance the cell through empty, every hand and empty again.                                                       |
| Ctrl+Z or Cmd+Z                     | Undo.                                                                                                             |
| Ctrl+Shift+Z, Cmd+Shift+Z or Ctrl+Y | Redo.                                                                                                             |
| `H`                                 | Ask for a hint, when the player offers hints.                                                                     |
| Escape                              | Close an open hint; otherwise remove the selection.                                                               |

### Notes and automatic candidates

The harder puzzles with three hands ask for a list of the hands that a cell can still take. The
palette has two switches for that; both belong to the three-hand game only.

- **Notes** turns the hands of the palette, and their keys, into parts of the note of the selected
  empty cell: a hand is added, or taken out when the cell shows it already. Every change is a move
  for undo. A hand that is put into the cell clears its note, and undo brings the note back. A
  check never looks at notes.
- **Auto candidates** shows in every empty cell the hands that the filled cells leave to it. The
  page leaves out a hand when the row or the column of the cell has all it may of it, when it
  would be the third equal hand in a row, or when a neighbour behind a "differ" sign holds it. It
  looks through no other sign, which is left to the player and to the hints. With the notes on, a
  candidate can be struck out and brought back, except the last one of a cell and one that the
  filled cells rule out: those buttons are disabled. The switch is no move, so undo, redo and
  reset leave it as it is, and turning it off shows the notes as they were written.

The board draws the hands of an empty cell small, each in a place of its own: rock at the lower
left, paper above the middle and scissors at the lower right. The label of the cell names them as
its candidates.

What a cell shows is also what the engine is told when a hint is asked for, and a change of it
closes an open hint like any other change of the board.

### How to play

A "?" button above the board opens a description of the game in a dialog: the rules, each with a
small board as its picture, what the signs mean, how to enter hands by tap and by keyboard, and what
the check and the hints do. For three hands it also says which hand beats which and explains the
notes and the automatic candidates. It mentions the check and the hints only when the player offers
them, and the live marks only with `ruleFeedback="live"`. The button comes before the board in the
order of the Tab key. `howToPlay={false}` removes it, for a host that explains the game elsewhere.

### Hints

With an `engine`, the player has a Hint button. It asks `engine.hint` about the current board and
acts on the answer:

- A step opens the hint panel under the board and is disclosed in stages: the first frame names
  the technique and points at the row, column or cell to look at, the frames after it explain the
  step, and the last one offers to apply it, which is one move for undo.
- Wrong entries are flagged as by a check, and no hint is given until they are corrected.
- When the engine is stuck, the player offers to reveal one cell from the solution: the
  selected cell if it is empty, otherwise the first empty one. An engine is stuck when no
  technique applies and no what-if of any length refutes a hand, which has not been seen on a
  generated puzzle but is not ruled out.
- When the engine fails, the player says so and the game goes on.

A frame marks on the board what its text speaks of, and draws the hands that follow small. The
texts name cells by row and column, so the empty cells of the row or column that a frame marks
carry their number in a corner. With two hands most steps have one frame of explanation. These
have more to show:

- **A pair that is tried out** (`last-pair`), where a line needs two more of a hand and has two
  empty cells under an `=`. One frame shows what the line needs and the pair. The next one tries
  the hand in both cells, with the other hand in every other empty cell of the line, and marks the
  three in a row or the sign that this filling breaks. The last one concludes.
- **A count of groups** (`group-count`), with a frame for every kind of group in the line, two
  cells under an `x`, two cells next to a cell with the other hand, or three empty cells in a row,
  and a last frame that counts them against what the line may hold. The board draws an outline
  around every group, so that two groups side by side are seen as two. Pairs under an `x`
  (`cross-pair-count`) and blocks of four around an `=` (`balanced-block`) are counted in one
  frame, with the same outlines.
- **A list of all ways to complete a line** (`line-enumeration`), which shows the ways as rows of
  hands and names what they have to respect: how many cells each hand still needs, the signs with
  an empty end, which are marked, and the rule against three equal hands in a row.
- **A what-if**, which goes through its assumption, every move that the assumption forces, the
  contradiction and the conclusion, while the board collects the hands. A move is one deduction,
  a use of one technique, and has one frame for all the cells that it fills. A puzzle is rated
  with chains of 12 deductions at most, but the hint for a board that right entries have brought
  about can have a longer one, and the panel has a frame for each of them. The assumed cell wears a
  border of two lines and a question mark in every one of these frames, so it can be told from the
  cells that the chain has filled.

The frames of a what-if are true of the board that they are shown with. Moves that follow from
the same board are told one after the other; where one of them fills a cell that the next one
reasons about as empty, the board of the next one shows that cell empty again and the text says
so. Where the next one fills that very cell, which is a contradiction in the making, its frame
shows its own hand there and says that the cell is still empty for it. A move that rests on the
last missing hand of a line is told with what stops that hand in the cells that the move fills;
where no cell at all can take the hand, the frame shows what stops it in every empty cell of the
line and adds that the line cannot be completed. A move by an empty pair under an `=` is argued
for both cells of the pair; where the chain needs only one of them, the board outlines the pair
and the frame says that the other cell takes the same hand, unless a move of the chain fills it.

#### Hints of the three-hand game

With three hands most steps are about the hands that a cell can still take, so nearly every
argument has several frames. A hint can be read without a note on the board: a frame that speaks
of the hands of a cell draws them there for as long as it is shown, and crosses out those that it
or a frame before it has ruled out.

- **A hand is ruled out** by what stops it in the cell itself, such as a row that holds all it may of
  it, or by what it would force behind a sign. The first kind shares a frame. The second kind has a
  frame to itself, which follows the signs from the cell to the one that could not answer, with
  every sign on the way marked and every hand on the way crossed out in its cell. A hand that an
  earlier hint or the player has struck out before is told as just that.
- **The last hand of a cell** (`last-hand` and the two techniques that look through one sign or
  along several) goes through the two other hands and shows the one that is left. **The last
  places of a hand in a line** (`last-place` and its two further forms) says how many the line
  needs, goes through the cells that cannot take it, and shows the ones that are left.
- **Counting ways** (`line-count`) is about groups of empty cells that signs join, so that one hand
  decides the others; an empty cell without such a sign is a group of its own. The board outlines
  them, and the panel lists the three ways to fill each with the number of the counted hand. A
  frame each then tells the ways that are out from the
  start, the ways that do not add up to what the line needs, with the numbers that say so, and what
  is left. **Fitting one hand** (`hand-fit`) goes the same way, but shows all arrangements of the
  hand in the line, which are three at most, and names what goes with none of them.
- **Fitting a whole line** (`line-fit`) first tells which hands are out in the line, because the list
  of its completions is complete only without them, and then shows the list.
- **A what-if** rules out the hand that it assumed. It can end in a cell that has no hand left or in
  a line that has too few places for a hand; both are told like the steps above. A cell in which it
  ends with two different hands stays empty and shows both of them small. A move that looks
  through several signs has a frame for each of them, all with the number of the move, and the
  hand comes with the last one.

A step can rule hands out instead of filling cells, also some of each. Its last frame shows such a
hand crossed out in its cell, and applying the step writes the hands that are left into the note
of the cell, as one move for undo. The next hint goes on from there.

#### Around a hint

Any change of the board closes an open hint, and an answer that arrives for a board that has
changed in the meantime is dropped. `assists.hints` counts the hints that were shown, once per
board however often the hint is opened, and the cells that were revealed.

The panel lies under the board. When a hint opens, the page scrolls just far enough to keep both in
view with the longest frame of the hint, and then it stays where it is while the hint is read. (On a
page that is too short to scroll that far, the player leaves the room that it lacks under its
controls until the hint closes.) The panel is at most as high as the window leaves under the board,
so the cells that a hint marks stay visible on a short phone as well; a text that needs more scrolls
inside the panel, above its buttons. Only a window that is too low for the board and a few lines of
text lets the panel grow and the page scroll. While a hint is open the panel grows with a longer frame
and never shrinks with a shorter one: it keeps the largest height that a frame of this hint has had so
far, so Back and Next do not wander under the finger, and gives it up when the hint closes.

Where the player lies in an element of the host that scrolls by itself, all of this holds for that
element instead of the window, as long as the element fits into the window. It can also lie beyond an
open shadow root. In an element that is too low for the board and a few lines of text, the panel may
be as high as the window would leave it, up to the height of the element, which then scrolls to a
longer frame. In an element that starts at its end, such as the messages of a chat in a
`flex-direction: column-reverse`, the board stays where it is only in a browser that anchors what is
in view while the content grows.

A bar of the host that lies over the page, such as a header with `position: sticky`, would cover a
part of the board or of the panel. Give the element that scrolls (for the window that is `html`) the
height of the bar as its `scroll-padding`, and the player leaves it free, as long as the board and a
few lines of text fit beside it. The value counts where the browser reports it as a length or as a
plain percentage. An expression that keeps a percentage, such as `calc(2% + 45px)` or
`max(56px, 8%)`, does not count, and neither does a padding of half of the element or more, which is
no bar.

A dialog that stands in the middle of the window gets higher with the panel, and the board moves up
by half of that, whatever the player does. Let a dialog around the player scroll by itself
(`overflow-y: auto` with a `max-height`, which a `<dialog>` that is opened with `showModal()` has from
the browser), so that no part of the player is out of reach in a low window. In a dialog with a fixed
place that does not scroll, the player can only keep the panel low: where a long text would push the
buttons of the hint out of the window, the text scrolls inside the panel instead, which never gets
lower than a few lines of text. That also holds for a dialog that is drawn larger or smaller by a
scale in its `transform`. The panel gives way only where that brings the buttons into the window, or
enough of them to press one; in a dialog that hides what is too much, which the player scrolls
itself, it also gives way so that the board moves less while the hint is read. Where even a few
lines of text would leave the buttons below the window, no finger reaches them, and the panel keeps
the height that the window leaves under the board. This happens in a low window, sooner in a dialog
that hangs from its top or begins far down in it than in one that stands in the middle. A window
that is too low for the board and a few lines of text holds the panel to these lines in such a
dialog, and in an element that cuts off what is too much.

A column with `position: sticky` around the player has to fit into the window together with a hint, or
to scroll by itself (`overflow-y: auto` with a `max-height`). A column that is higher goes along with
the page, and the buttons of a hint come into view only where the column ends.

With `hintPlacement="beside"` the panel lies next to the board instead where the window is at least
80rem wide, so a large board and its explanation are visible together. Beside the board the panel is
outside the column of the player, on the side where a line of text ends: a host that asks for it
keeps 21rem free there.

The player never explains a step that it does not fully understand: it says that hints are not
available, as it does for an engine that has none for the game.

A host that ranks games by the help that was used can offer less of it. `assist="check"` takes the
Hint button away and `assist="none"` the Check button as well, together with their texts in the
description of the game. There are no hints without checks, because a hint on a board with wrong
entries is a check. `assist` may change during a game: hints that are taken away leave nothing
behind, neither an open one nor one that the engine still works on. The notes and the automatic
candidates of the three-hand game do not use the solution and are there in every case.

### Recording a game

`onAction` tells the host about every action of a game, in their order: what the person does with
taps, keys and buttons, and what the player sends on its own, which is the check in place of a hint
when entries are wrong and the count of a hint that was shown. The reducer makes the same game of
the same actions, so a host that keeps them can replay the game:

```tsx
import { createGame, gameReducer, Player, type GameAction } from "guchopa-player";

const actions: GameAction[] = [];

<Player puzzle={puzzle} solution={solution} onAction={(action) => actions.push(action)} />;

// Later: the board after every action.
let game = createGame(puzzle, solution);
for (const action of actions) {
  game = gameReducer(game, action);
  show(game.cells);
}
```

`createGame` has to start the game as the player did: with the same puzzle and solution and, for a
three-hand game, with the value that the property `autoCandidates` had at that moment, as in
`createGame(puzzle, solution, { autoCandidates })`. From then on the switch of the automatic
candidates is an action like any other. The switch of the notes is none, because the actions say
themselves whether a hand went into a cell or into its note. For a three-hand game,
`shownNotes(game)` tells what the empty cells show.

The actions are plain data. Some change nothing, such as a hand that is placed where it stands
already. Only a `cycle` carries a time, that of `performance.now()`, because quick taps on one cell
are one step for undo; a host that wants to know when an action came notes the time itself.

`onHintRequest` tells of every request for a hint when it is made. `assists.hints` counts something
else: the hints that were shown, once per board, and the cells that were revealed.

The host hears nothing from a player that is unmounted or hidden by an `<Activity>`, which gives up
a hint that the engine still works on. An error that `onAction`, `onHintRequest` or `onSolved`
throws is reported like an uncaught one, and the game goes on.

### Languages

The package has its texts in English only. For another language a host passes its own `messages`,
and `symbols` with the names of the hands, because the texts take those from the symbols:

```tsx
import { defaultMessages, handSymbols, Player } from "guchopa-player";
import type { Messages, SymbolSet } from "guchopa-player";

const messages: Messages = {
  ...defaultMessages, // English wherever there is no translation
  difficulty: {
    easy: "Facile",
    medium: "Moyen",
    hard: "Difficile",
    expert: "Expert",
    master: "Maître",
  },
};

const [rock, paper, scissors] = handSymbols.hands;
const symbols: SymbolSet = {
  hands: [
    { ...rock, label: "pierre" },
    { ...paper, label: "feuille" },
    { ...scissors, label: "ciseaux" },
  ],
};

<Player puzzle={puzzle} solution={solution} messages={messages} symbols={symbols} />;
```

`PuzzleApp` and the [building blocks](#building-blocks) with a text take the same two. A host may
change them at any time: the game goes on, and an open hint stays at its frame and is told in the
new words, for which the page makes room as it does when a hint opens. A reader who has scrolled
away from the hint, on the page or in an element that scrolls by itself, stays there. Both may also
be written in place, as new objects at every render of the host: an open hint goes by what they say,
and nothing happens to it while that stays the same. The components do not mark their texts with a
language, so the host sets the attribute `lang` on the page or on an element around them.

Every text on the page comes from these two, also the names that only assistive technology reads. A
number that stands alone is written with the digits 0 to 9: that of a cell along a marked line, the
count of a hand in a list of ways and those of the rules. The keys go by the letter that is typed
and are the same in every language; the texts that describe them are a part of the messages.

`Messages` is complete, and TypeScript names what a full set of a host lacks after an update of the
package. A set from before these members existed has to add them:

| Member                           | What it is                                                                                                                                                                           |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `sentenceGap`                    | What stands between two texts of whole sentences in one paragraph: a space, or an empty text in a language without spaces, such as Japanese.                                         |
| `help.mark`                      | The sign on the button that opens the rules, `?`.                                                                                                                                    |
| `app.summarySeed`                | The seed with its word, in the line under the player of `PuzzleApp`: a function of the digits, which a person can select as a whole where the text has them.                         |
| `app.summarySeparator`           | What stands between two items of that line, `·`.                                                                                                                                     |
| `hints.threeHands.excludedAlong` | Why a hand is out in a cell, where the reason follows two or more signs: a function that returns paragraphs and lists. It replaces `excludedLead`, `excludedLink` and `excludedEnd`. |

To see what a translation still leaves in English, let it build on marked texts for a moment:

```tsx
import { markedMessages, markedSymbols, unmarkedTexts } from "guchopa-player/testing";

const english = markedMessages(defaultMessages); // "⟦Undo⟧" where the default says "Undo"
```

With `english` in the place of `defaultMessages` in the set above, every text that shows between the
marks is one that the set lacks. `unmarkedTexts` looks from the other side: it lists what an element
of the page shows or says without a mark, each with its place. For a player with `english` itself
and `markedSymbols(handSymbols)` the list is empty.

### Theming

Every rule of the style sheet sits in the cascade layer `guchopa` and under the root class
`.guchopa-player`; all classes start with `guchopa-`. Nothing leaks into the page, and any
unlayered rule of the host wins over the player. That includes broad resets such as
`* { padding: 0 }`: keep those in a layer that is declared before `guchopa`, or scope them. A
reset in such a layer, for example the one of Tailwind CSS, leaves the dialogs of the player in the
middle of the window and its lists with their markers.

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
| `--guchopa-color-surface`                                                   | Background of buttons, the dialog, the banner and the hint panel.              |
| `--guchopa-color-text`                                                      | Text.                                                                          |
| `--guchopa-color-muted`                                                     | Secondary text.                                                                |
| `--guchopa-color-line`                                                      | Borders.                                                                       |
| `--guchopa-color-cell`                                                      | Background of a cell the player fills.                                         |
| `--guchopa-color-given`                                                     | Background of a given cell.                                                    |
| `--guchopa-color-rock`, `--guchopa-color-paper`, `--guchopa-color-scissors` | The hands.                                                                     |
| `--guchopa-color-sign`                                                      | The signs between cells.                                                       |
| `--guchopa-color-select`                                                    | Selection and focus rings.                                                     |
| `--guchopa-color-hint`                                                      | Highlights of a hint and the tint of the hint panel.                           |
| `--guchopa-color-error`                                                     | Rule violations and wrong entries.                                             |
| `--guchopa-color-success`                                                   | The completion banner.                                                         |

The element of the class `guchopa-game` has the attributes `data-hands`, `2` or `3`, and `data-size`,
the number of cells on a side of the board. With three hands the palette stands under the board and is
96 pixels high, so a host that fits the board to the height of the window gives it a smaller
`--guchopa-board-max` there, as the web app of this repository does, and lets a board of few cells get
smaller than one of many.

A board fills the width that it is given, between its smallest and its largest cells. Where not even
the smallest cells fit, the board scrolls sideways inside its frame, the element of the class
`guchopa-board-frame`, and the page around it does not move. The generator of this project makes
boards of up to 12 by 12 cells, which can do that on a phone. What a host has to know about it:

- **When it scrolls.** The least width of a board is that of its cells at `--guchopa-cell-min` with a
  `--guchopa-gap` between two of them. With the defaults that is 17.25rem for 10 by 10 cells and
  20.75rem for 12 by 12, and the cells are 24 pixels wide then, which is small for a finger. With a
  `--guchopa-cell-min` of `2rem`, as in the web app of this repository, it is 22.25rem and 26.75rem.
- **`--guchopa-board-max` comes first.** A board never gets wider than that, and its cells get smaller
  than `--guchopa-cell-min` for it. A host that takes this width from the height of the window gives a
  larger board more room, by its `data-size`.
- **What the player does.** It scrolls the frame to the cells that a hint marks, with every frame of the
  hint, and to the wrong entries that a check finds, also where the check takes the place of a hint. When
  the wrong entries are too far apart to be in view together, one of them is. To a cell that is reached
  with the arrow keys the browser scrolls the frame, as it does the page. A swipe across the board
  scrolls it and enters nothing. A `Board` on its own scrolls to a new `highlight`, and to the entries of
  a new `flagged` list on the same `cells`.
- **What is left to the host.** A swipe over the board belongs to its frame, so a host does not give it
  a meaning of its own, such as the way to the next puzzle. `overscroll-behavior-x: contain` on the
  frame keeps a swipe that reaches the end of the board from going back in the history of the browser.
  The frame has no mark at the edge where the board goes on. A host can let it reach over the margins
  of its page to the edge of the window, as the web app does, which cuts a cell off there.

The colours have a light and a dark palette. The dark one applies when the system prefers a dark
colour scheme, or always with `theme="dark"`; `theme="light"` keeps the light one. Animations run
only when the system has no preference for reduced motion.

The board counts its columns from the left on every page, also on one that is written from right
to left. The text around the board follows the direction of the page.

## Building blocks

The player is assembled from parts that a host can also use on its own.

- `Board` draws a puzzle as an accessible grid and reports taps and focus. It shows what it is
  given: the hands, the candidates of the empty cells (`notes`), a selection, flagged entries, rule
  violations (`marks`) and a `highlight` of lines, cells, signs, groups of cells, target cells,
  small "ghost" hands, hands to draw and to cross out in an empty cell (`candidates`) and the cell
  that a what-if assumes (`assumed`), for example to illustrate a hint. The ghost of an elimination
  is the crossed out hand in the note of its cell. The empty cells of a highlighted line carry
  their number along it, and every group has one outline around its cells, so that two groups side
  by side can be told apart. With `interactive={false}` it is a picture without input, which
  assistive technology reads as one image with the `label` as its name.
- `HowToPlay` is the dialog that describes a game, for a host that opens it from a place of its
  own.
- `hintFrames` turns a `Step` of the engine into the frames of a hint: each has a title, pieces
  of text and the `highlight` that the board shows with it, and some have `marks`, a broken rule
  that the board shows with them: the contradiction of a what-if and the trial of a `last-pair`.
  A highlight marks what the text of its frame speaks of, and names nothing twice; the frames
  that count pairs, blocks or groups of cells list these as `groups` there, and so does a move of
  a what-if that fills one cell of an `=` pair, and those that speak of the groups of a line of the
  three-hand game. A step of the two-hand game has a
  nudge and then one explanation, except a `last-pair`, which has three, and a `group-count`,
  which has one for every kind of group and one for the count; with three hands most steps have
  several. All of them have the kind
  `explanation`. The pieces of a frame are paragraphs, lists and three kinds of drawings: the
  completions of a line (`completions`), the ways to place one hand in it (`fits`) and its groups
  with their ways (`units`), each row with a `label` that says the same in words. It is a pure
  function that takes its
  texts from the `messages`, and it throws for a step that it does not understand.
  `stuckFrame` is the frame for a board without a step.
- `HintPanel` shows such frames one at a time, with buttons to step, to apply and to close, and
  announces every frame to assistive technology. Its `ref` moves the focus into it (`focus`), tells
  whether it is there (`hasFocus`) and how high the panel gets with the longest frame of the open
  hint (`fullHeight`), for a host that makes room for it.
- `createGame` and `gameReducer` hold a game as plain, serialisable state: entries, notes,
  selection, undo and redo, the entries flagged by a check, whether automatic candidates are on,
  and how much help was used. The reducer is pure; actions carry their own timestamps.
  `revealTarget` picks the cell that a reveal fills, and `entryRefusal` says why a hand would do
  nothing to the selected cell.
- `shownNote` tells which hands a cell shows as those it can still take, and `shownNotes` tells it
  for the whole board, in the shape that `Board` takes; `handsOf` lists the hands of such a mask.
  `GameState.notes` alone is only what was written down. `toBoard` gives a game in the shape that
  `Engine.hint` takes, with the notes as they are shown, and the reducer applies the actions of a
  hint such that the notes show every hand that the hint has eliminated. `sameBoard` tells whether
  a hint still belongs to the board that it was asked for.
- `violations` lists the rule breaks among the filled cells of a board in a fixed order, and
  `violationMarks` turns them into the cells and signs to mark.
- `handSymbols` and `letterSymbols` are the built-in symbol sets.
- The engine contract: `Engine`, `Puzzle`, `GenerateRequest`, `GenerateResult`, `Hint`, `Step` and
  the other shapes, with `engineErrorCode` to read the error code of a rejected call, and `isSeed`,
  `parseSeed` and `randomSeed` for seeds, which are decimal strings. The contract also fixes the
  order of every list inside a step, which the documentation of the types states, so an engine gives
  the same step as the same JSON every time. `Technique` names the fourteen techniques of the
  two-hand game and the nine that only the three-hand game has, and `Reason` has the premise of
  each. The premise of a step with three hands is mostly a list of hands that cells cannot take,
  each with its `Exclusion`, a certificate that can be checked on the board alone. The length of a
  what-if is the number of its deductions, the runs of implications of one round that share a
  reason, and not `chain.length`, which counts filled cells; `deductionsOf` of
  `guchopa-player/testing` splits a chain into them.

Every string of the user interface is part of `Messages`: those of the hints under `hints`, those
of the description of the game under `help`, those of the palette of the three-hand game under
`palette`, and those of the form of `PuzzleApp` under `app`.
The texts with variable parts are functions of structured parameters such as lines, cells and the
names of hands, so a translation can reword them freely. Where two texts of whole sentences follow
each other in a paragraph, `sentenceGap` stands between them.

`hints.technique` holds the name and the description of every technique of both games. Most reasons
of the two-hand game are told by one further member of `hints`. Three of them have more to say. `lastPair`,
`lastPairTrial` and `lastPairRefuted` are the stages of a `last-pair`; the trial is given what
breaks as a `HintFlaw`, three equal hands in a row or a sign. `cappedPairs` and `emptyTriples`
introduce the groups of a `group-count` that have no sign, the first with a `HintCappedPair` for
every pair and the filled cell next to it, `crossPairs` tells the pairs under an `x`, there as in
the other counts, and `groupCount` counts all of them against the quota of the line.
`lineEnumeration` is given what limits the completions, how many cells each hand still needs and a
`HintSign` for every sign with an empty end, and in how many cells they agree. The three types are
exported. `pairRest` follows a move of a what-if that fills one cell of an `=` pair, and tells of
the other one.

`hints.threeHands` holds what only the hints of the three-hand game say. The reason why a hand is out
in a cell is one text, `excluded`, which is given a `HintExclusion`: the cells and the hand, a
`HintLink` for every sign that is followed and the `HintBar` that stops the hand at the end. Where
two and more signs are followed, `excludedAlong` is given the same and returns what the frame shows
from the top to the bottom, a text for a paragraph and a list of texts for a list, so a translation
can put the links where its language has them. `about` says what the frame is talking about, a cell,
a hand or a line, so that a text need not repeat it.

`guchopa-player/testing` has support for tests and demos:

- `fixtures`, puzzles with their solutions and their ratings, which are those of the logic solver of
  the project: a handful for two hands, and one for three hands for every combination of a size, a
  style and a difficulty that the fixture engine offers. Three of the two-hand puzzles carry the
  sample steps that the others have no board for: `lastPair6` and `groupCount8` those of `last-pair`
  and `group-count`, and `master6` those that are answers of the engine. The three-hand puzzles come
  with their `steps`, the hints that lead from the givens to the solution;
- `createFixtureEngine`, an `Engine` that serves them without WebAssembly. It serves both games, like
  the WebAssembly module of the project, and its `info` lists the techniques of both with their
  tiers. Its `hint` reports wrong entries, answers with a
  sample step on a board it has one for, and follows the `steps` of a three-hand puzzle as long as
  the board is one that these steps lead over; otherwise it finds no step. The options `steps` and
  `hint` script it;
- `sampleSteps`, a hand-built step for every kind of reason, each with the board it is valid on,
  and `samplePuzzle`, which poses that board as a puzzle. The steps are valid, but not always the
  first step a solver would find on their board. A `last-pair` has three samples, in a row, in
  a column and with a sign that its trial breaks; a `group-count` has four, among them one with
  a triple, one with two pairs next to the same filled cell and one, on a board of ten by ten
  cells, with two pairs side by side; and one what-if has a
  `last-pair` that fills two cells as its first deduction. Two what-ifs on the fixture `master6`
  are answers of the engine, kept because no hand-built board shows the same: a chain of thirteen
  deductions, more than a rating follows, and a chain that ends in a column whose last missing
  hand fits no cell;
- `threeHandSampleSteps`, the samples of the three-hand game: every technique, every kind of
  exclusion and every way in which a what-if ends. Most of them are steps of the games of the
  fixtures, and the others stand on puzzles of their own. A sample has the `notes` of its board
  where hands were struck out before;
- `verifyStep`, which checks that a step follows from a board by its own reason, without a
  solver. It judges what a step says: it accepts the lists of a step in any order, except that
  the moves of a what-if have to come round by round. `verifyImplication` checks one move of a
  what-if on the board that it starts from. A `last-pair` is checked by filling its line as
  its trial does and finding the break that it names; a `group-count` by its groups, which have
  to be disjoint and of the kinds it says, and by its count. A `group-count` as a move of a
  what-if is refused, because a chain never uses one, and so is a `line-enumeration` with more
  than three completions. For the three-hand game both functions take the `notes` that the engine
  was asked with as a last argument, because a reason can rest on a hand that they show to be out.
  Every exclusion is checked by its own fields down to the one that it rests on, the technique by
  how far they reach, and the groups, the arrangements and the completions of a line are found
  anew. The lists of such a step have to be in the order of the contract, and the implications of
  one deduction have to stand together; in which order the deductions of a round come is left to a
  comparison with the engine;
- `deductionsOf`, which splits the chain of a what-if into its deductions, with the type
  `Deduction`, and `chainLength`, the length of a what-if as the solver counts it: its deductions,
  and one more for a contradiction that has to be worked out;
- `parsePuzzle` and `parseSolution`, which read the text format of the project;
- `markedMessages` and `markedSymbols`, which put marks around every text of a set of messages and
  around the names of the hands, and `unmarkedTexts`, which lists what an element shows or says
  without them. The tests of the package bring the player and the app into their states and hold
  them to an empty list there; they do not try every combination of the properties, nor `Board`,
  `HintPanel` and `HowToPlay` on their own. A host can use the three for a set of its own, as
  [Languages](#languages) describes.

## Development

Run these from the root of the repository:

```bash
npm install
npm run check:player            # lint, formatting, types and unit tests of this package
npm run build -w guchopa-player # the library in packages/player/dist
```

The package itself never needs WebAssembly: its tests and its build run on the fixture engine.
The scripts that include the web app do, because the app runs the real engine. They need the
module that `npm run build:wasm` builds, as the README of the web app
describes:

```bash
npm run build:wasm   # the WebAssembly engine for the web app
npm run check        # lint, formatting, types and unit tests of every package
npm run build        # the library, then the web app
npm run e2e          # browser tests of the web app, against the production build
npm run dev          # development server of the web app; /gallery.html shows the player in many states
```

The tests of the web app also hold this package to the real engine: they compile the answers that
the Rust side pins against the types of the contract, and they play whole games on the
WebAssembly module with `verifyStep`, `hintFrames` and the reducer as judges. A change to the
contract, to the frames of a hint or to the fixtures of `guchopa-player/testing` is therefore
checked with `npm run check`, not with `check:player` alone.

The sources are in `src/`: `engine/` (contract), `state/` (game state and rules), `hint/` (the
frames of a hint), `help/` (the rules of the game with their pictures), `app/` (what a form can
offer), `symbols/`, `components/`, `styles/` and `testing/`.
