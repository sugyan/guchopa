/*
 * A development page that shows the player in states that are tedious to
 * reach by hand: every fixture, both themes and symbol sets, a hint of every
 * kind, a board without a hint, a board that illustrates a highlight, a
 * board that is too large for a phone, and the whole app on engines that
 * offer more than the fixtures or that fail. The development server serves
 * it as /gallery.html; it is not part of the production build.
 *
 * Query parameters: `view` (player, hint, stuck, highlight, large, app),
 * `fixture` (a name from the fixtures), `sample` (a name from the sample
 * steps, for the hint view), `theme` (light, dark), `language` (en, ja),
 * `symbols` (hands, letters), `feedback` (live, check), `placement` (below,
 * beside: where the hint panel goes) and `candidates` (off, on: whether a
 * three-hand puzzle starts with automatic candidates).
 *
 * The player view has links to all fixtures. Those of the three-hand game
 * come with every step from the givens to the solution, so the engine has the
 * next step on each board of a game that follows them.
 *
 * The hint view shows a player on the board of a sample step of the two-hand
 * game; its Hint button, or the H key, opens that step. A sample of the
 * three-hand game can rest on notes, which a player starts without, so the
 * view shows its board and the hint panel by themselves, with the hint open;
 * `frame` is the frame to start with, counted from one. The stuck view shows
 * a player whose engine never finds a step. In the player view the engine
 * answers with a sample step where one is known for the board.
 *
 * The app view shows `PuzzleApp`. With `offer=full` its engine claims to
 * offer both games in many sizes, styles and difficulties, and serves the
 * fixture of the wanted size whatever else was asked for. `fail` makes the
 * engine fail: with an error code (target-not-reached, unsupported,
 * invalid-request, internal) every request for a puzzle is turned down with
 * it, and with `info` the engine does not say what it offers. `delay` is the
 * time every answer of the engine takes, in milliseconds.
 */
import {
  Board,
  HintPanel,
  Player,
  PuzzleApp,
  createEngineError,
  defaultMessages,
  handSymbols,
  hintFrames,
  japaneseHandSymbols,
  japaneseMessages,
  letterSymbols,
  type Difficulty,
  type Engine,
  type GenerateResult,
  type Hand,
  type Puzzle,
  type RuleFeedback,
  type Style,
  type Theme,
} from "guchopa-player";
import {
  allFixtures,
  createFixtureEngine,
  fixtures,
  samplePuzzle,
  sampleSteps,
  threeHandSampleSteps,
  type SampleStep,
} from "guchopa-player/testing";
import { StrictMode, useState, type CSSProperties } from "react";
import { createRoot } from "react-dom/client";
import "guchopa-player/styles.css";

const query = new URLSearchParams(location.search);

function choice<T extends string>(name: string, options: readonly T[], fallback: T): T {
  const value = query.get(name);
  return options.find((option) => option === value) ?? fallback;
}

const view = choice("view", ["player", "hint", "stuck", "highlight", "large", "app"], "player");
const fixtureName = choice("fixture", Object.keys(fixtures) as (keyof typeof fixtures)[], "easy6");
const samples = { ...sampleSteps, ...threeHandSampleSteps };
const sampleNames = Object.keys(samples) as (keyof typeof samples)[];
const sampleName = choice("sample", sampleNames, "pair");
const sample: SampleStep = samples[sampleName];
const theme = choice<Theme>("theme", ["auto", "light", "dark"], "auto");
const language = choice("language", ["en", "ja"], "en");
const messages = language === "ja" ? japaneseMessages : defaultMessages;
const hands = language === "ja" ? japaneseHandSymbols : handSymbols;
const symbols =
  choice("symbols", ["hands", "letters"], "hands") === "hands" ? hands : letterSymbols;
const feedback = choice<RuleFeedback>("feedback", ["live", "check"], "live");
const placement = choice("placement", ["below", "beside"], "below");
const candidates = choice("candidates", ["off", "on"], "off") === "on";
const fixture = view === "hint" ? sample.fixture : fixtures[fixtureName];
const offer = choice("offer", ["fixtures", "full"], "fixtures");
const fail = choice(
  "fail",
  ["none", "info", "target-not-reached", "unsupported", "invalid-request", "internal"],
  "none",
);
const delay = Number(query.get("delay") ?? 0);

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

/** Links to this page with another value for one parameter, for everything that has a name. */
function Menu<T extends string>({
  parameter,
  items,
  current,
}: {
  parameter: string;
  items: Record<T, { name: string }>;
  current: T;
}) {
  return (
    <ul style={menu}>
      {(Object.keys(items) as T[]).map((key) => {
        const target = new URLSearchParams(query);
        target.set("view", view);
        target.set(parameter, key);
        return (
          <li key={key}>
            <a
              href={`?${target.toString()}`}
              aria-current={key === current ? "page" : undefined}
              style={{ color: "inherit", fontWeight: key === current ? 700 : 400 }}
            >
              {items[key].name}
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

const STYLES: readonly Style[] = ["mixed", "sign-heavy", "classic"];
const TIERS: readonly Difficulty[] = ["easy", "medium", "hard", "expert", "master"];

/** The engine of the app view: the fixture engine, with the changes that the query asks for. */
function appEngine(): Engine {
  const served = createFixtureEngine({ delay });
  const later = <T,>(answer: () => T): Promise<T> =>
    new Promise<void>((resolve) => setTimeout(resolve, delay)).then(answer);
  const everySize = (hands: 2 | 3) => {
    const sizes = allFixtures
      .filter(({ puzzle }) => puzzle.rules.hands === hands)
      .map(({ puzzle }) => puzzle.size);
    return [...new Set(sizes)].map((size) => ({
      size,
      // Larger boards claim to offer higher tiers, so that the choices differ by size.
      styles: STYLES.map((style) => ({
        style,
        difficulties: TIERS.slice(0, Math.max(1, size / 2)),
      })),
    }));
  };
  return {
    ...served,
    info: async () => {
      if (fail === "info") throw createEngineError("internal", "the engine does not start");
      const info = await served.info();
      if (offer === "fixtures") return info;
      return {
        ...info,
        games: [
          { rules: { hands: 2 }, sizes: everySize(2) },
          { rules: { hands: 3 }, sizes: everySize(3) },
        ],
      };
    },
    generate: (request) => {
      if (fail !== "none" && fail !== "info") {
        return later(() => {
          throw createEngineError(fail, "a failure that the gallery was asked for");
        });
      }
      if (offer === "fixtures") return served.generate(request);
      return later((): GenerateResult => {
        const found = allFixtures.find(
          ({ puzzle }) =>
            puzzle.rules.hands === request.rules.hands && puzzle.size === request.size,
        );
        if (found === undefined) throw createEngineError("unsupported", "no fixture of this size");
        return structuredClone({
          puzzle: found.puzzle,
          solution: found.solution,
          difficulty: request.difficulty ?? found.difficulty ?? "easy",
          seed: request.seed,
          style: request.style ?? "mixed",
          stats: { givens: 0, signs: 0, attempts: 1 },
          generatorVersion: 0,
        });
      });
    },
  };
}

const galleryApp = view === "app" ? appEngine() : null;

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

/** The board of a sample step with its notes, and the hint panel with its frames. */
function SampleHint({ fixture: { puzzle }, cells, notes, step }: SampleStep) {
  const frames = hintFrames(step, { puzzle, cells, symbols, messages });
  const [index, setIndex] = useState(Number(query.get("frame") ?? 1) - 1);
  const frame = frames[index];
  return (
    <div className="guchopa-player guchopa-game" data-theme={theme === "auto" ? undefined : theme}>
      <div className="guchopa-stage">
        <Board
          puzzle={puzzle}
          cells={cells}
          notes={notes?.map((row) =>
            row.map((hands) => hands.reduce<number>((mask, hand) => mask | (1 << hand), 0)),
          )}
          marks={frame?.marks}
          highlight={frame?.highlight}
          symbols={symbols}
          messages={messages}
        />
        <HintPanel
          frames={frames}
          index={index}
          onIndexChange={setIndex}
          onApply={() => {
            setIndex(0);
          }}
          onClose={() => {
            setIndex(0);
          }}
          symbols={symbols}
          messages={messages}
        />
      </div>
    </div>
  );
}

function Gallery() {
  if (galleryApp !== null) {
    return (
      <PuzzleApp
        engine={galleryApp}
        hintPlacement={placement}
        theme={theme}
        symbols={symbols}
        messages={messages}
      />
    );
  }
  if (view === "large") {
    const { puzzle, cells } = pattern(Number(query.get("size") ?? 16));
    return (
      <Board puzzle={puzzle} cells={cells} theme={theme} symbols={symbols} messages={messages} />
    );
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
        messages={messages}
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
          groups: [
            [
              { row: 2, col: 0 },
              { row: 2, col: 1 },
            ],
            [
              { row: 3, col: 5 },
              { row: 4, col: 5 },
              { row: 5, col: 5 },
            ],
          ],
          ghosts: [
            { kind: "place", cell: { row: 2, col: 2 }, hand: 0 },
            { kind: "place", cell: { row: 2, col: 5 }, hand: 0 },
          ],
        }}
      />
    );
  }
  if (view === "hint") {
    const menu = <Menu parameter="sample" items={samples} current={sampleName} />;
    if (sample.fixture.puzzle.rules.hands === 3) {
      return (
        <>
          <SampleHint {...sample} />
          {menu}
        </>
      );
    }
    return (
      <>
        <Player
          puzzle={sampleBoard}
          solution={fixture.solution}
          engine={sampleEngine}
          hintPlacement={placement}
          theme={theme}
          symbols={symbols}
          messages={messages}
          ruleFeedback={feedback}
        />
        {menu}
      </>
    );
  }
  return (
    <>
      <Player
        puzzle={fixture.puzzle}
        solution={fixture.solution}
        difficulty={fixture.difficulty}
        engine={view === "stuck" ? stuckEngine : engine}
        hintPlacement={placement}
        onNewPuzzle={() => undefined}
        autoCandidates={candidates}
        theme={theme}
        symbols={symbols}
        messages={messages}
        ruleFeedback={feedback}
      />
      <Menu parameter="fixture" items={fixtures} current={fixtureName} />
    </>
  );
}

document.documentElement.lang = language;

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
