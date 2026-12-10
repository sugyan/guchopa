/*
 * A development page that shows the player in states that are tedious to
 * reach by hand: every fixture, both themes and symbol sets, a board that
 * illustrates a hint, and a board that is too large for a phone. The
 * development server serves it as /gallery.html; it is not part of the
 * production build.
 *
 * Query parameters: `view` (player, highlight, large), `fixture` (a name
 * from the fixtures), `theme` (light, dark), `symbols` (hands, letters) and
 * `feedback` (live, check).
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
import { fixtures } from "guchopa-player/testing";
import { StrictMode, type CSSProperties } from "react";
import { createRoot } from "react-dom/client";
import "guchopa-player/styles.css";

const query = new URLSearchParams(location.search);

function choice<T extends string>(name: string, options: readonly T[], fallback: T): T {
  const value = query.get(name);
  return options.find((option) => option === value) ?? fallback;
}

const view = choice("view", ["player", "highlight", "large"], "player");
const fixtureName = choice("fixture", Object.keys(fixtures) as (keyof typeof fixtures)[], "easy6");
const theme = choice<Theme>("theme", ["auto", "light", "dark"], "auto");
const symbols =
  choice("symbols", ["hands", "letters"], "hands") === "hands" ? handSymbols : letterSymbols;
const feedback = choice<RuleFeedback>("feedback", ["live", "check"], "live");
const fixture = fixtures[fixtureName];

const page: CSSProperties = {
  boxSizing: "border-box",
  minHeight: "100dvh",
  margin: 0,
  padding: "1rem",
  background: theme === "dark" ? "#14161b" : theme === "light" ? "#f3f4f7" : "Canvas",
};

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
  return (
    <Player
      puzzle={fixture.puzzle}
      solution={fixture.solution}
      difficulty={fixture.difficulty}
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
