// The whole app around an engine, and the player and its parts.
export { PuzzleApp } from "./components/PuzzleApp.js";
export type { PuzzleAppProps } from "./components/PuzzleApp.js";
export { Player } from "./components/Player.js";
export type { PlayerProps, RuleFeedback, SolveResult } from "./components/Player.js";
export { Board } from "./components/Board.js";
export type {
  BoardHandle,
  BoardHighlight,
  BoardProps,
  CellCandidates,
} from "./components/Board.js";
export { HintPanel } from "./components/HintPanel.js";
export type { HintPanelHandle, HintPanelProps } from "./components/HintPanel.js";
export { HowToPlay } from "./components/HowToPlay.js";
export type { HowToPlayProps } from "./components/HowToPlay.js";
export type { Theme } from "./components/root.js";

// How the hands look and what the user interface says.
export { handSymbols, japaneseHandSymbols, letterSymbols } from "./symbols/index.js";
export type { HandSymbol, SymbolSet } from "./symbols/index.js";
export { defaultMessages } from "./messages.js";
export { japaneseMessages } from "./messages-ja.js";
export type {
  AppMessages,
  CellDescription,
  CellPair,
  HandCount,
  HandWin,
  HintBar,
  HintCappedPair,
  HintExclusion,
  HintFlaw,
  HintLink,
  HintSign,
  HintWay,
  HintWays,
  HelpMessages,
  HintMessages,
  HintPlacement,
  Messages,
  PaletteMessages,
  SignRelation,
  ThreeHandHintMessages,
} from "./messages.js";

// Hints: a step of the engine as frames for staged disclosure.
export { hintFrames, stuckFrame } from "./hint/frames.js";
export type {
  HintCompletion,
  HintContext,
  HintFit,
  HintFrame,
  HintFrameKind,
  HintPiece,
  HintUnit,
  HintUnitWay,
} from "./hint/frame.js";

// The game state, for hosts that build their own player around the board and for
// those that replay a game from what `Player` reports through `onAction`.
export {
  createGame,
  CYCLE_MERGE_MS,
  entryRefusal,
  findMistakes,
  gameReducer,
  hasEntries,
  hasNotes,
  isGiven,
  MAX_HISTORY,
  revealTarget,
  sameBoard,
  toBoard,
} from "./state/reducer.js";
export type { EntryRefusal, GameOptions } from "./state/reducer.js";
export { handsOf, noteRefusal, shownNote, shownNotes } from "./state/notes.js";
export type { NoteRefusal } from "./state/notes.js";
export type {
  Assists,
  CycleRun,
  Direction,
  GameAction,
  GameState,
  Snapshot,
} from "./state/types.js";
export { handsInPlay, quota, violationMarks, violations } from "./state/rules.js";
export type { ViolationMarks } from "./state/rules.js";
export type { Grid } from "./state/geometry.js";

// The engine contract.
export type {
  Action,
  Blocked,
  Board as BoardState,
  CappedPair,
  Cell,
  Contradiction,
  Difficulty,
  Edge,
  Engine,
  EngineError,
  EngineErrorCode,
  EngineInfo,
  Excluded,
  Exclusion,
  GameInfo,
  GenerateRequest,
  GenerateResult,
  GenerateStats,
  Hand,
  Hint,
  Implication,
  Line,
  Puzzle,
  Reason,
  Rules,
  Sign,
  SizeInfo,
  Step,
  Style,
  StyleInfo,
  Technique,
  ThreeHandReason,
  ThreeHandTechnique,
  TwoHandTechnique,
  Unit,
  UnitState,
  Violation,
  Witness,
} from "./engine/types.js";
export type { EngineFailure } from "./engine/errors.js";
export { createEngineError, engineErrorCode, toEngineError } from "./engine/errors.js";
export { isSeed, MAX_SEED, parseSeed, randomSeed } from "./engine/seed.js";
