import { PuzzleApp, type Engine, type GenerateRequest } from "guchopa-player";
import { useEffect, useRef, useState } from "react";
import { formatRequest, parseRequest, sameRequest } from "./url.js";

/** The properties of `App`. */
export interface AppProps {
  /** Where the puzzles and the hints come from. Keep it stable. */
  engine: Engine;
}

/** What the address bar asks for: a request, or `null` for the form. */
function requested(): GenerateRequest | null {
  return parseRequest(window.location.search);
}

/**
 * The web app: `PuzzleApp` with the address bar kept in step. A link such
 * as `?size=6&difficulty=hard&style=mixed&seed=123` opens its puzzle, every
 * generated puzzle becomes an entry of the history, and so does the return
 * to the form. Going back and forward shows what the address says.
 */
export function App({ engine }: AppProps) {
  // Every visit of the history gets a `PuzzleApp` of its own, which starts with the request.
  const [visit, setVisit] = useState(() => ({ id: 0, request: requested() }));
  /** What the app shows or is about to show, to tell whether the address asks for something else. */
  const showing = useRef(visit.request);

  useEffect(() => {
    const follow = () => {
      const request = requested();
      if (sameRequest(request, showing.current)) return;
      showing.current = request;
      setVisit(({ id }) => ({ id: id + 1, request }));
    };
    window.addEventListener("popstate", follow);
    return () => {
      window.removeEventListener("popstate", follow);
    };
  }, []);

  const handleGenerated = (request: GenerateRequest) => {
    showing.current = request;
    const { pathname, search } = window.location;
    const query = formatRequest(request);
    if (!sameRequest(requested(), request)) {
      window.history.pushState(null, "", pathname + query);
    } else if (search !== query) {
      // The address asked for this puzzle in other words: tidy it without a new entry.
      window.history.replaceState(null, "", pathname + query);
    }
  };

  const handleCleared = () => {
    showing.current = null;
    if (requested() !== null) window.history.pushState(null, "", window.location.pathname);
  };

  return (
    <div className="app">
      <header className="app-header">
        <h1 className="app-title">guchopa</h1>
        <p className="app-tagline">A logic puzzle played with rock and paper.</p>
      </header>
      <main className="app-main">
        <PuzzleApp
          key={visit.id}
          engine={engine}
          initialRequest={visit.request}
          onGenerated={handleGenerated}
          onCleared={handleCleared}
          hintPlacement="beside"
        />
      </main>
    </div>
  );
}
