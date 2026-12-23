import {
  defaultMessages,
  PuzzleApp,
  type Engine,
  type GenerateRequest,
  type GenerateResult,
} from "guchopa-player";
import { useEffect, useRef, useState } from "react";
import { formatRequest, namesRequest, parseRequest, sameRequest } from "./url.js";

/** The title of the page while it shows no puzzle. */
const TITLE = "guchopa";

/** The properties of `App`. */
export interface AppProps {
  /**
   * Where the puzzles and the hints come from. Keep it stable. An engine
   * with `restart` is started anew when the visitor asks to try again,
   * because it could not be started or has not answered for a long time.
   */
  engine: Engine & { restart?: () => void };
}

/** What the address bar asks for: a request, or `null` for the form. */
function requested(): GenerateRequest | null {
  return parseRequest(window.location.search);
}

/** Whether the address bar holds a puzzle link that cannot be read. */
function broken(): boolean {
  const { search } = window.location;
  return namesRequest(search) && parseRequest(search) === null;
}

/**
 * The title of the page for a puzzle, by which the tabs and the history tell
 * the puzzles apart. Like the address, it names the game only when that is
 * the one with three hands.
 */
function titleOf(request: GenerateRequest, { puzzle, difficulty }: GenerateResult): string {
  const size = defaultMessages.app.sizeName(puzzle.size);
  const game = puzzle.rules.hands === 3 ? " with three hands" : "";
  const rating = defaultMessages.difficulty[difficulty];
  return `${size} ${rating}${game}, seed ${request.seed} · ${TITLE}`;
}

/**
 * The web app: `PuzzleApp` with the address bar kept in step. A link such
 * as `?size=6&difficulty=hard&style=mixed&seed=123` opens its puzzle, every
 * generated puzzle becomes an entry of the history, and so does the return
 * to the form. Going back and forward shows what the address says.
 *
 * A link that asks for something the engine does not offer opens the
 * nearest puzzle that it offers, and the address is corrected in place. A
 * link that cannot be read leads to the form, with a line that says so; its
 * address stays as it is, for the visitor to see and to correct.
 *
 * The title of the page names the puzzle on show.
 */
export function App({ engine }: AppProps) {
  // Every visit of the history gets a `PuzzleApp` of its own, which starts with the request.
  const [visit, setVisit] = useState(() => ({ id: 0, request: requested() }));
  /** What the app shows or is about to show, to tell whether the address asks for something else. */
  const showing = useRef(visit.request);
  /**
   * The request of the address has not been answered yet. The puzzle that
   * answers it belongs to the entry of the history that asked for it.
   */
  const answering = useRef(visit.request !== null);
  /** The address is a puzzle link that cannot be read. */
  const [unreadable, setUnreadable] = useState(broken);

  useEffect(() => {
    const follow = () => {
      const request = requested();
      setUnreadable(broken());
      if (sameRequest(request, showing.current)) return;
      showing.current = request;
      answering.current = request !== null;
      document.title = TITLE;
      setVisit(({ id }) => ({ id: id + 1, request }));
    };
    window.addEventListener("popstate", follow);
    return () => {
      window.removeEventListener("popstate", follow);
    };
  }, []);

  const handleGenerated = (request: GenerateRequest, result: GenerateResult) => {
    const answer = answering.current;
    answering.current = false;
    showing.current = request;
    const { pathname, search } = window.location;
    const query = formatRequest(request);
    if (!answer && !sameRequest(requested(), request)) {
      window.history.pushState(null, "", pathname + query);
    } else if (search !== query) {
      // The address asked for this puzzle in other words, or for one that the
      // engine does not offer: put it right without a new entry, so that the
      // way back does not lead through an address that sends forward again.
      window.history.replaceState(null, "", pathname + query);
    }
    // After the address, so that the entry that was left keeps its own title.
    document.title = titleOf(request, result);
    setUnreadable(false);
  };

  const handleCleared = () => {
    answering.current = false;
    showing.current = null;
    if (requested() !== null) window.history.pushState(null, "", window.location.pathname);
    document.title = TITLE;
  };

  return (
    <div className="app">
      <header className="app-header">
        <h1 className="app-title">guchopa</h1>
        <p className="app-tagline">Logic puzzles with rock, paper, scissors.</p>
      </header>
      <main className="app-main">
        {unreadable && <p className="app-notice">This link does not lead to a puzzle.</p>}
        <PuzzleApp
          key={visit.id}
          engine={engine}
          initialRequest={visit.request}
          onGenerated={handleGenerated}
          onCleared={handleCleared}
          onRetry={() => {
            engine.restart?.();
          }}
          hintPlacement="beside"
        />
      </main>
    </div>
  );
}
