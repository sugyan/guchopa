import { useEffect, useMemo, useRef, useState } from "react";
import { nearestRequest, requestFor, settingsOf, settle, type Settings } from "../app/options.js";
import { engineErrorCode } from "../engine/errors.js";
import { parseSeed } from "../engine/seed.js";
import type {
  Engine,
  EngineErrorCode,
  EngineInfo,
  GenerateRequest,
  GenerateResult,
} from "../engine/types.js";
import { defaultMessages, type Messages } from "../messages.js";
import { handSymbols } from "../symbols/hands.js";
import type { SymbolSet } from "../symbols/types.js";
import { Button } from "./Button.js";
import { GenerateForm } from "./GenerateForm.js";
import { hasHowToPlay, HowToPlay } from "./HowToPlay.js";
import { Player, type PlayerProps } from "./Player.js";
import { classNames, Root, type Theme } from "./root.js";

/** The properties of `PuzzleApp`. */
export interface PuzzleAppProps {
  /**
   * Where the puzzles and the hints come from. Keep it stable: the app asks
   * it once what it offers. To change the engine, give the app a new `key`.
   */
  engine: Engine;
  /**
   * A request to start with instead of the form, for example from a link.
   * It is read when the app is mounted and generated as soon as the engine
   * has said what it offers; later changes are ignored. Where the engine
   * does not offer the request, the nearest one that it offers is generated
   * in its place, with the same seed. To show another request, give the app
   * a new `key`.
   */
  initialRequest?: GenerateRequest | null | undefined;
  /**
   * A puzzle was generated and is on show: for the initial request as well
   * as for the form. The request holds the seed that was used, also when it
   * was drawn at random, so the same request gives the same puzzle again.
   * It is the request that the engine answered, which differs from the
   * initial request where the engine did not offer that one.
   */
  onGenerated?: ((request: GenerateRequest, result: GenerateResult) => void) | undefined;
  /**
   * The app went back to its form: "New puzzle" was pressed, or the initial
   * request was cancelled.
   */
  onCleared?: (() => void) | undefined;
  /**
   * The engine could not say what it offers, and "Try again" was pressed.
   * The app asks the engine again right after this call. A host whose
   * engine does not recover by itself starts it anew here.
   */
  onRetry?: (() => void) | undefined;
  /** Where the hint panel of the player goes; see `Player`. Default: `below`. */
  hintPlacement?: PlayerProps["hintPlacement"];
  /** How the hands are drawn and named. Default: `handSymbols`. */
  symbols?: SymbolSet | undefined;
  /** The strings of the user interface. Default: `defaultMessages`. */
  messages?: Messages | undefined;
  /** Default: `auto`. */
  theme?: Theme | undefined;
  /** An additional class for the outer element of the app. */
  className?: string | undefined;
}

/** What the engine offers, once it has said so. */
type Offer = { status: "loading" } | { status: "ready"; info: EngineInfo } | { status: "failed" };

/** A request that the engine is working on. */
interface Job {
  /** Numbers the requests; an answer counts only while its number is the latest. */
  id: number;
  request: GenerateRequest;
  /** The seed was chosen by a person or a link, not drawn at random. */
  fixedSeed: boolean;
  /** Whether the request came with the app or from its form. */
  origin: "initial" | "form";
}

/** A request that the engine turned down. */
interface Failure {
  code: EngineErrorCode;
  request: GenerateRequest;
  fixedSeed: boolean;
}

/** The puzzle on show. */
interface Shown {
  request: GenerateRequest;
  result: GenerateResult;
}

function failureText({ code, request, fixedSeed }: Failure, messages: Messages): string {
  const { app } = messages;
  switch (code) {
    case "target-not-reached":
      return request.difficulty === undefined
        ? app.failed
        : app.targetNotReached({
            difficulty: messages.difficulty[request.difficulty],
            seed: request.seed,
            fixed: fixedSeed,
          });
    case "unsupported":
      return app.unsupported;
    case "invalid-request":
      return app.invalidRequest;
    case "no-solution":
    case "not-unique":
    case "internal":
      return app.failed;
  }
}

/**
 * A whole puzzle app around an engine: a form that asks for a puzzle, the
 * player for the puzzle that the engine generates, and under it the settings
 * and the seed that give this puzzle again.
 *
 * The form is built from `engine.info()`: it offers the sizes, clue styles
 * and difficulties that the engine lists, and the choice between games when
 * there is more than one. An empty seed field asks `engine.randomSeed()` for
 * a seed. A request that fails leaves the form in place and says why. The
 * form stays usable while the engine works: a change to it withdraws the
 * request, whose answer is dropped when it arrives. An
 * initial request is held to the same list: what the engine does not offer
 * gives way to the nearest thing that it offers.
 *
 * The app never touches the address bar or any storage. A host that wants
 * links to puzzles passes `initialRequest` and listens to `onGenerated` and
 * `onCleared`.
 */
export function PuzzleApp({
  engine,
  initialRequest,
  onGenerated,
  onCleared,
  onRetry,
  hintPlacement,
  symbols = handSymbols,
  messages = defaultMessages,
  theme,
  className,
}: PuzzleAppProps) {
  const [firstJob] = useState<Job | null>(() =>
    initialRequest == null
      ? null
      : { id: 0, request: initialRequest, fixedSeed: true, origin: "initial" },
  );
  const [offer, setOffer] = useState<Offer>({ status: "loading" });
  const [wanted, setWanted] = useState<Partial<Settings>>(() =>
    firstJob === null ? {} : settingsOf(firstJob.request),
  );
  const [seedText, setSeedText] = useState("");
  const [seedInvalid, setSeedInvalid] = useState(false);
  const [job, setJob] = useState(firstJob);
  const [failure, setFailure] = useState<Failure | null>(null);
  const [shown, setShown] = useState<Shown | null>(null);
  const [helping, setHelping] = useState(false);

  const root = useRef<HTMLDivElement>(null);
  const seedField = useRef<HTMLInputElement>(null);
  /** The number of the latest request. */
  const latest = useRef(0);
  /** Whether the app is mounted: answers that arrive later are dropped. */
  const mounted = useRef(false);
  /** The view changed under the focus, which is to move to the app itself. */
  const refocus = useRef(false);
  /** The initial request waits for the engine to say what it offers. */
  const initialWaits = useRef(firstJob !== null);

  // The engine answers later, and the host may have rendered again by then.
  const generatedHandler = useRef(onGenerated);
  useEffect(() => {
    generatedHandler.current = onGenerated;
  });

  const run = (started: Job) => {
    const current = () => mounted.current && latest.current === started.id;
    new Promise<GenerateResult>((resolve) => {
      resolve(engine.generate(started.request));
    }).then(
      (result) => {
        // The request was cancelled or the app is gone: nobody waits for this puzzle.
        if (!current()) return;
        // The button that was pressed is about to go away, and the focus with it.
        refocus.current = root.current?.contains(document.activeElement) ?? false;
        setJob(null);
        setFailure(null);
        setShown({ request: started.request, result });
        setWanted(settingsOf(started.request));
        // The form keeps the settings but not the seed: its next puzzle is another one.
        setSeedText("");
        setSeedInvalid(false);
        generatedHandler.current?.(started.request, result);
      },
      (error: unknown) => {
        if (!current()) return;
        setJob(null);
        setFailure({
          code: engineErrorCode(error),
          request: started.request,
          fixedSeed: started.fixedSeed,
        });
      },
    );
  };

  const loadOffer = () => {
    // An engine that throws instead of rejecting fails like any other.
    new Promise<EngineInfo>((resolve) => {
      resolve(engine.info());
    }).then(
      (info) => {
        if (!mounted.current) return;
        setOffer({ status: "ready", info });
        if (firstJob === null || !initialWaits.current) return;
        initialWaits.current = false;
        const request = nearestRequest(info, firstJob.request);
        if (request === null) {
          // The engine offers nothing, which the app says in place of its form.
          setJob(null);
          return;
        }
        const first = { ...firstJob, request };
        setJob(first);
        setWanted(settingsOf(request));
        run(first);
      },
      () => {
        if (mounted.current) setOffer({ status: "failed" });
      },
    );
  };

  // The effect below runs once and must see the functions of the latest render.
  const actions = useRef({ loadOffer });
  useEffect(() => {
    actions.current = { loadOffer };
  });

  const started = useRef(false);
  useEffect(() => {
    mounted.current = true;
    // Strict mode runs this effect twice; the engine is asked once.
    if (!started.current) {
      started.current = true;
      actions.current.loadOffer();
    }
    return () => {
      mounted.current = false;
    };
  }, []);

  useEffect(() => {
    if (!refocus.current) return;
    refocus.current = false;
    root.current?.focus({ preventScroll: true });
  }, [shown]);

  const settled = useMemo(
    () => (offer.status === "ready" ? settle(offer.info, wanted) : null),
    [offer, wanted],
  );

  const generate = () => {
    if (job !== null || settled === null) return;
    const typed = seedText.trim();
    const seed = typed === "" ? engine.randomSeed() : parseSeed(typed);
    if (seed === null) {
      setSeedInvalid(true);
      seedField.current?.focus();
      return;
    }
    const next: Job = {
      id: (latest.current += 1),
      request: requestFor(settled.settings, seed),
      fixedSeed: typed !== "",
      origin: "form",
    };
    setJob(next);
    setFailure(null);
    run(next);
  };

  const cancel = () => {
    if (job === null) return;
    // The engine cannot be stopped; its answer is dropped when it arrives.
    latest.current += 1;
    initialWaits.current = false;
    setJob(null);
    if (job.origin === "initial") onCleared?.();
  };

  /**
   * The form changed while the engine works on a request. That request is
   * for a puzzle that the form no longer asks for, so its answer is dropped
   * like that of a cancelled one.
   */
  const supersede = () => {
    if (job === null) return;
    latest.current += 1;
    setJob(null);
  };

  const newPuzzle = () => {
    refocus.current = true;
    setShown(null);
    setFailure(null);
    onCleared?.();
  };

  const { app } = messages;
  let view;
  if (shown !== null) {
    const { request, result } = shown;
    view = (
      <>
        <Player
          puzzle={result.puzzle}
          solution={result.solution}
          difficulty={result.difficulty}
          engine={engine}
          hintPlacement={hintPlacement}
          onNewPuzzle={newPuzzle}
          symbols={symbols}
          messages={messages}
        />
        <ul className="guchopa-app-summary" aria-label={app.summaryLabel}>
          {app
            .summary({
              size: request.size,
              style: result.style,
              difficulty:
                request.difficulty === undefined ? null : messages.difficulty[request.difficulty],
            })
            .map((item, index) => (
              <li key={index}>{item}</li>
            ))}
          <li>
            {app.seed} <span className="guchopa-app-seed">{result.seed}</span>
          </li>
        </ul>
      </>
    );
  } else if (offer.status === "failed") {
    // An initial request that still waits is generated when the next try works.
    view = (
      <div className="guchopa-app-note">
        <p role="alert">{app.infoFailed}</p>
        <Button
          onPress={() => {
            onRetry?.();
            setOffer({ status: "loading" });
            loadOffer();
          }}
        >
          {app.retry}
        </Button>
      </div>
    );
  } else if (job?.origin === "initial") {
    view = (
      <div className="guchopa-app-note">
        <p role="status">{app.preparing}</p>
        <Button onPress={cancel}>{messages.cancel}</Button>
      </div>
    );
  } else if (offer.status === "loading") {
    view = (
      <div className="guchopa-app-note">
        <p role="status">{app.loading}</p>
      </div>
    );
  } else if (settled === null) {
    view = (
      <div className="guchopa-app-note">
        <p role="alert">{app.nothingOffered}</p>
      </div>
    );
  } else {
    const { settings, options } = settled;
    view = (
      <GenerateForm
        settings={settings}
        options={options}
        onSettingsChange={(change) => {
          supersede();
          // The settings below the changed one follow as far as they are still offered.
          setWanted({ ...settings, ...change });
          setFailure(null);
        }}
        seed={seedText}
        seedInvalid={seedInvalid}
        onSeedChange={(text) => {
          supersede();
          setSeedText(text);
          setSeedInvalid(false);
          setFailure(null);
        }}
        busy={job !== null}
        error={failure === null ? null : failureText(failure, messages)}
        onGenerate={generate}
        onCancel={cancel}
        onHelp={
          hasHowToPlay({ hands: settings.hands })
            ? () => {
                setHelping(true);
              }
            : undefined
        }
        symbols={symbols}
        messages={messages}
        seedRef={seedField}
      />
    );
  }

  return (
    <Root ref={root} theme={theme} className={classNames("guchopa-app", className)} tabIndex={-1}>
      {view}
      {helping && settled !== null && (
        <HowToPlay
          rules={{ hands: settled.settings.hands }}
          symbols={symbols}
          messages={messages}
          onClose={() => {
            setHelping(false);
          }}
        />
      )}
    </Root>
  );
}
