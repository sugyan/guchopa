import init, { generate, hint, info } from "guchopa-wasm";
import { PuzzleApp, wasmEngine, type GenerateRequest } from "puzzle-players/guchopa";
import { useState, type CSSProperties } from "react";
import "puzzle-players/guchopa/styles.css";
// By its path, because the package does not list the file among its exports.
import notices from "../node_modules/puzzle-players/third-party-notices.txt?url";
import "./app.css";
import { parseRequest } from "./url.ts";

/**
 * Waits until the page has drawn what it shows by now. The engine runs on the
 * thread of the page, which draws nothing while it works. Without this wait the
 * form would say that it makes a puzzle only when the puzzle is there, and a hint
 * would come before the tap that asked for it is over: the browser then puts
 * the ring of the keyboard focus around the button "Next" of the hint.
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

const initialRequest = parseRequest(window.location.search);

/**
 * The player of guchopa with the engine of this repository. The address holds
 * what the puzzle was asked for with, so a link leads to the same puzzle.
 */
export function App() {
  /**
   * What the game on the page was asked for with, `null` while the form is there. The
   * stylesheet gives the board its room by the hands and the size of the game.
   */
  const [game, setGame] = useState<GenerateRequest | null>(null);

  return (
    <div
      className="app"
      data-hands={game?.rules.hands}
      style={game === null ? undefined : ({ "--app-size": game.size } as CSSProperties)}
    >
      <header className="app-header">
        <h1 className="app-title">guchopa</h1>
        <p className="app-tagline">Logic puzzles with rock, paper, scissors.</p>
      </header>
      <main>
        <PuzzleApp
          engine={engine}
          initialRequest={initialRequest}
          onGenerated={(request) => {
            setGame(request);
            putInUrl(request);
          }}
          onCleared={() => {
            setGame(null);
            putInUrl(null);
          }}
        />
      </main>
      <footer className="app-footer">
        {/* In a tab of its own, because the entries of a game are lost with the page. */}
        Hands drawn after Noto Emoji (
        <a href={notices} target="_blank">
          Apache License 2.0
        </a>
        ).
      </footer>
    </div>
  );
}
