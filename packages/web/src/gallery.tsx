/*
 * A development page that shows the player in states that are tedious to
 * reach by hand: every fixture, both themes and symbol sets, a hint of every
 * kind, a board without a hint, a board that illustrates a highlight, and a
 * board that is too large for a phone. The development server serves it as
 * /gallery.html; it is not part of the production build.
 *
 * Query parameters: `view` (player, hint, stuck, highlight, large),
 * `fixture` (a name from the fixtures), `sample` (a name from the sample
 * steps, for the hint view), `theme` (light, dark), `symbols` (hands,
 * letters), `feedback` (live, check) and `placement` (below, beside: where
 * the hint panel goes).
 *
 * The hint view shows a player on the board of a sample step; its Hint
 * button, or the H key, opens that step. The stuck view shows a player whose
 * engine never finds a step. In the player view the engine answers with a
 * sample step where one is known for the board.
 */
import {
  Board,
  Player,
  handSymbols,
  letterSymbols,
  type Hand,
  type Puzzle,
  type RuleFeedback,
  type Theme,
} from "guchopa-player";
import { createFixtureEngine, fixtures, samplePuzzle, sampleSteps } from "guchopa-player/testing";
import { StrictMode, type CSSProperties } from "react";
import { createRoot } from "react-dom/client";
import "guchopa-player/styles.css";

const query = new URLSearchParams(location.search);

function choice<T extends string>(name: string, options: readonly T[], fallback: T): T {
  const value = query.get(name);
  return options.find((option) => option === value) ?? fallback;
}

const view = choice("view", ["player", "hint", "stuck", "highlight", "large"], "player");
const fixtureName = choice("fixture", Object.keys(fixtures) as (keyof typeof fixtures)[], "easy6");
const sampleNames = Object.keys(sampleSteps) as (keyof typeof sampleSteps)[];
const sampleName = choice("sample", sampleNames, "pair");
const sample = sampleSteps[sampleName];
const theme = choice<Theme>("theme", ["auto", "light", "dark"], "auto");
const symbols =
  choice("symbols", ["hands", "letters"], "hands") === "hands" ? handSymbols : letterSymbols;
const feedback = choice<RuleFeedback>("feedback", ["live", "check"], "live");
const placement = choice("placement", ["below", "beside"], "below");
const fixture = view === "hint" ? sample.fixture : fixtures[fixtureName];

const menu: CSSProperties = {
  display: "flex",
  flexWrap: "wrap",
  justifyContent: "center",
  gap: "0.25rem 0.75rem",
  maxWidth: "40rem",
  margin: "1.5rem auto 0",
  padding: 0,
  listStyle: "none",
  color: theme === "dark" ? "#e8ebf1" : theme === "light" ? "#1d2330" : "CanvasText",
  font: "0.8125rem system-ui, sans-serif",
};

/** Links to the hint view of every sample step, in the settings of this page. */
function SampleMenu() {
  return (
    <ul style={menu}>
      {sampleNames.map((name) => {
        const target = new URLSearchParams(query);
        target.set("view", "hint");
        target.set("sample", name);
        return (
          <li key={name}>
            <a
              href={`?${target.toString()}`}
              aria-current={name === sampleName ? "page" : undefined}
              style={{ color: "inherit", fontWeight: name === sampleName ? 700 : 400 }}
            >
              {sampleSteps[name].name}
            </a>
          </li>
        );
      })}
    </ul>
  );
}

const page: CSSProperties = {
  boxSizing: "border-box",
  minHeight: "100dvh",
  margin: 0,
  padding: "1rem",
  background: theme === "dark" ? "#14161b" : theme === "light" ? "#f3f4f7" : "Canvas",
};

// Made once: a new puzzle object would start a new game on every render.
const engine = createFixtureEngine();
const stuckEngine = createFixtureEngine({ hint: () => ({ kind: "stuck" }) });
const sampleEngine = createFixtureEngine({ steps: [sample] });
const sampleBoard = samplePuzzle(sample);

/** A board of the given size that is filled with a regular pattern: no puzzle, only something to look at. */
function pattern(size: number): { puzzle: Puzzle; cells: Hand[][] } {
  const cells = Array.from({ length: size }, (_, row) =>
    Array.from({ length: size }, (_, col): Hand =>
      ((row >> 1) + (col >> 1) + row) % 2 === 0 ? 0 : 1,
    ),
  );
  return {
    cells,
    puzzle: {
      rules: { hands: 2 },
      size,
      givens: cells.map((line, row) =>
        line.map((hand, col) => ((row * 3 + col) % 4 === 0 ? hand : null)),
      ),
      signs: {
        right: cells.map((line, row) =>
          line.slice(1).map((hand, col) => {
            if ((row + col * 2) % 5 !== 0) return null;
            return hand === line[col] ? "same" : "differ";
          }),
        ),
        down: cells.slice(1).map((line, row) =>
          line.map((hand, col) => {
            if ((row * 2 + col) % 7 !== 0) return null;
            return hand === cells[row]?.[col] ? "same" : "differ";
          }),
        ),
      },
    },
  };
}

function Gallery() {
  if (view === "large") {
    const { puzzle, cells } = pattern(Number(query.get("size") ?? 16));
    return <Board puzzle={puzzle} cells={cells} theme={theme} symbols={symbols} />;
  }
  if (view === "highlight") {
    const cells = fixture.puzzle.givens.map((row, r) =>
      row.map((hand, c) => hand ?? (r < 2 ? (fixture.solution[r]?.[c] ?? null) : null)),
    );
    return (
      <Board
        puzzle={fixture.puzzle}
        cells={cells}
        theme={theme}
        symbols={symbols}
        highlight={{
          lines: [{ row: 2 }],
          cells: [
            { row: 2, col: 3 },
            { row: 2, col: 4 },
          ],
          targets: [
            { row: 2, col: 2 },
            { row: 2, col: 5 },
          ],
          edges: [{ row: 1, col: 3, dir: "down" }],
          ghosts: [
            { kind: "place", cell: { row: 2, col: 2 }, hand: 0 },
            { kind: "place", cell: { row: 2, col: 5 }, hand: 0 },
          ],
        }}
      />
    );
  }
  if (view === "hint") {
    return (
      <>
        <Player
          puzzle={sampleBoard}
          solution={fixture.solution}
          engine={sampleEngine}
          hintPlacement={placement}
          theme={theme}
          symbols={symbols}
          ruleFeedback={feedback}
        />
        <SampleMenu />
      </>
    );
  }
  return (
    <Player
      puzzle={fixture.puzzle}
      solution={fixture.solution}
      difficulty={fixture.difficulty}
      engine={view === "stuck" ? stuckEngine : engine}
      hintPlacement={placement}
      onNewPuzzle={() => undefined}
      theme={theme}
      symbols={symbols}
      ruleFeedback={feedback}
    />
  );
}

const root = document.getElementById("root");
if (root === null) throw new Error("The page has no #root element.");

createRoot(root).render(
  <StrictMode>
    <main
      style={page}
      data-solution={fixture.solution
        .map((row) => row.map((hand) => "RPS"[hand]).join(""))
        .join("/")}
    >
      <Gallery />
    </main>
  </StrictMode>,
);
