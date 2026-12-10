import { Player, engineErrorCode, type Engine, type GenerateResult } from "guchopa-player";
import { useEffect, useState } from "react";

/** What the app asks the engine for. */
const GAME = { rules: { hands: 2 }, size: 6 } as const;

/** One request for a puzzle. Every request is a new object, also for a seed that was used before. */
interface Request {
  seed: string;
}

/** The request for the puzzle that greets a visitor. */
const FIRST_REQUEST: Request = { seed: "0" };

/** The answer of the engine to a request. */
type Outcome =
  | { request: Request; kind: "puzzle"; result: GenerateResult }
  | { request: Request; kind: "failure"; code: string };

/** The properties of `App`. */
export interface AppProps {
  /** Where the puzzles come from. Keep it stable. */
  engine: Engine;
}

/** The web app: one puzzle from the engine at a time. */
export function App({ engine }: AppProps) {
  const [request, setRequest] = useState(FIRST_REQUEST);
  const [outcome, setOutcome] = useState<Outcome | null>(null);

  useEffect(() => {
    let stale = false;
    engine.generate({ ...GAME, seed: request.seed }).then(
      (result) => {
        if (!stale) setOutcome({ request, kind: "puzzle", result });
      },
      (error: unknown) => {
        if (!stale) setOutcome({ request, kind: "failure", code: engineErrorCode(error) });
      },
    );
    return () => {
      stale = true;
    };
  }, [engine, request]);

  const newPuzzle = () => {
    setRequest({ seed: engine.randomSeed() });
  };
  // An answer to an earlier request says nothing about the current one.
  const current = outcome?.request === request ? outcome : null;

  return (
    <div className="app">
      <header className="app-header">
        <h1 className="app-title">guchopa</h1>
        <p className="app-tagline">A logic puzzle played with rock and paper.</p>
      </header>
      <main className="app-main">
        {current === null && <p className="app-note">Preparing a puzzle…</p>}
        {current?.kind === "failure" && (
          <div className="app-note" role="alert">
            <p>The puzzle could not be prepared ({current.code}).</p>
            <button type="button" className="app-button" onClick={newPuzzle}>
              Try another one
            </button>
          </div>
        )}
        {current?.kind === "puzzle" && (
          <Player
            puzzle={current.result.puzzle}
            solution={current.result.solution}
            difficulty={current.result.difficulty}
            onNewPuzzle={newPuzzle}
          />
        )}
      </main>
    </div>
  );
}
