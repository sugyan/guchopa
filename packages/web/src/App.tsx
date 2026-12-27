import init, { generate, hint, info } from "guchopa-wasm";
import {
  parseSeed,
  PuzzleApp,
  wasmEngine,
  type Difficulty,
  type GenerateRequest,
  type Style,
} from "puzzle-players/guchopa";
import "puzzle-players/guchopa/styles.css";
import "./app.css";

/**
 * Waits until the page has drawn what it shows by now. The engine runs on the
 * thread of the page, which draws nothing while it works. Without this wait the
 * form would say that it makes a puzzle only when the puzzle is there, and a hint
 * would come before the tap that asked for it is over: the browser then puts
 * the ring of the keyboard focus around the button of the hint.
 *
 * A page in the background gets no frame to wait for, and a link that is
 * opened there has to lead to its puzzle all the same.
 */
function pageDrawn(): Promise<void> {
  return new Promise((resolve) => {
    // The browser draws after the callbacks of the frame and before the next task.
    const inNextTask = () => {
      setTimeout(resolve);
    };
    if (document.hidden) inNextTask();
    else requestAnimationFrame(inNextTask);
  });
}

const engine = wasmEngine(async () => {
  try {
    await init();
  } catch (error) {
    // The player says that the engine could not be started, but not why.
    console.error(`guchopa: the engine could not be started: ${String(error)}`);
    throw error;
  }
  await pageDrawn();
  return { generate, hint, info };
});

/**
 * The puzzle that the address asks for, if any. It can be one that the engine
 * does not offer: the player then takes the nearest one that it does.
 */
function requestFromUrl(): GenerateRequest | null {
  const query = new URLSearchParams(window.location.search);
  const size = Number(query.get("size"));
  const seed = parseSeed(query.get("seed") ?? "");
  if (!Number.isInteger(size) || size < 1 || seed === null) return null;
  const difficulty = query.get("difficulty") as Difficulty | null;
  const style = query.get("style") as Style | null;
  return {
    rules: { hands: query.get("hands") === "3" ? 3 : 2 },
    size,
    seed,
    ...(difficulty !== null && { difficulty }),
    ...(style !== null && { style }),
  };
}

/** Makes the address that of the puzzle on the page, or of the form. */
function putInUrl(request: GenerateRequest | null) {
  const url = new URL(window.location.href);
  url.search = "";
  if (request !== null) {
    const { rules, size, difficulty, style, seed } = request;
    if (rules.hands === 3) url.searchParams.set("hands", "3");
    url.searchParams.set("size", String(size));
    if (difficulty !== undefined) url.searchParams.set("difficulty", difficulty);
    if (style !== undefined) url.searchParams.set("style", style);
    url.searchParams.set("seed", seed);
  }
  window.history.replaceState(null, "", url);
}

const initialRequest = requestFromUrl();

/**
 * The player of guchopa with the engine of this repository. The address holds
 * what the puzzle was asked for with, so a link leads to the same puzzle.
 */
export function App() {
  return (
    <div className="app">
      <header className="app-header">
        <h1 className="app-title">guchopa</h1>
        <p className="app-tagline">Logic puzzles with rock, paper, scissors.</p>
      </header>
      <main>
        <PuzzleApp
          engine={engine}
          initialRequest={initialRequest}
          onGenerated={putInUrl}
          onCleared={() => {
            putInUrl(null);
          }}
          hintPlacement="beside"
        />
      </main>
    </div>
  );
}
