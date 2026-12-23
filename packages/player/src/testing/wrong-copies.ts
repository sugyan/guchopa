import type {
  Action,
  Cell,
  Excluded,
  Exclusion,
  Hand,
  Implication,
  Reason,
  Step,
  Unit,
  UnitState,
} from "../engine/types.js";
import { sameValue } from "../engine/equal.js";

/** A copy of a step with one detail changed, and what was changed. */
export interface WrongCopy {
  change: string;
  step: Step;
}

type WhatIf = Extract<Reason, { kind: "what-if" }>;

const HANDS: readonly Hand[] = [0, 1, 2];

function others(hand: Hand): Hand[] {
  return HANDS.filter((item) => item !== hand);
}

/** Every copy of a list without one of its entries. */
function without<T>(list: readonly T[]): T[][] {
  return list.map((_, at) => list.filter((__, index) => index !== at));
}

/** Every copy of a list with one entry replaced by each of what `change` makes of it. */
function replacing<T>(list: readonly T[], change: (item: T) => readonly T[]): T[][] {
  return list.flatMap((item, at) =>
    change(item).map((next) => list.map((old, index) => (index === at ? next : old))),
  );
}

/** The exclusion as one that claims to be noted, unless it is noted already. */
function asNoted(excluded: Excluded): Excluded[] {
  const noted: Exclusion = { kind: "noted" };
  return excluded.why.kind === "noted" ? [] : [{ ...excluded, why: noted }];
}

/**
 * The exclusion with a third cell in the `triple` that it rests on, one of
 * the two once more: a list that a set of cells would not tell from the right
 * one.
 */
function withThirdCell(excluded: Excluded): Excluded[] {
  const { why } = excluded;
  if (why.kind === "linked") {
    return withThirdCell({ cell: why.via, hand: why.hand, why: why.why }).map((inner) => ({
      ...excluded,
      why: { ...why, why: inner.why },
    }));
  }
  if (why.kind !== "triple") return [];
  return why.cells.map((cell) => ({
    ...excluded,
    why: { ...why, cells: [...why.cells, cell] as unknown as typeof why.cells },
  }));
}

/** What can be wrong about a single exclusion, and the copies that are wrong in this way. */
const WRONG_EXCLUSIONS: readonly [string, (excluded: Excluded) => Excluded[]][] = [
  ["an exclusion that claims to be noted", asNoted],
  ["a third cell in a triple", withThirdCell],
];

/** The copies of units with one state changed. */
function withState(units: readonly Unit[], change: (state: UnitState) => UnitState[]): Unit[][] {
  return replacing(units, (unit) =>
    replacing(unit.states, change).map((states) => ({ ...unit, states: states as Unit["states"] })),
  );
}

/** Copies of a reason of the three-hand game that is no what-if. */
function wrongReasons(reason: Exclude<Reason, { kind: "what-if" }>): [string, Reason][] {
  const named = (change: string, reasons: readonly Reason[]) =>
    reasons.map((item): [string, Reason] => [change, item]);
  switch (reason.kind) {
    case "sign":
      return named(
        "another hand at the filled end",
        others(reason.hand).map((hand) => ({ ...reason, hand })),
      );
    case "last-hand": {
      type Pair = typeof reason.excluded;
      const [first, second] = reason.excluded;
      return [
        ...named(
          "an excluded hand left out",
          without(reason.excluded).map((excluded) => ({ ...reason, excluded: excluded as Pair })),
        ),
        ...named(
          "the exclusions exchanged",
          // Two hands that are both noted are excluded for the same reason.
          sameValue(first.why, second.why)
            ? []
            : [
                {
                  ...reason,
                  excluded: [
                    { ...first, why: second.why },
                    { ...second, why: first.why },
                  ],
                },
              ],
        ),
        ...WRONG_EXCLUSIONS.flatMap(([change, wrong]) =>
          named(
            change,
            replacing(reason.excluded, wrong).map((excluded) => ({
              ...reason,
              excluded: excluded as Pair,
            })),
          ),
        ),
      ];
    }
    case "last-place":
      return [
        ...named(
          "a blocked cell left out",
          without(reason.blocked).map((blocked) => ({ ...reason, blocked })),
        ),
        ...named(
          "a counted cell left out",
          without(reason.cells).map((cells) => ({ ...reason, cells })),
        ),
        ...WRONG_EXCLUSIONS.flatMap(([change, wrong]) =>
          named(
            change,
            replacing(reason.blocked, wrong).map((blocked) => ({ ...reason, blocked })),
          ),
        ),
      ];
    case "line-count":
    case "hand-fit":
      return [
        ...named(
          "another need",
          [-1, 1].map((step) => ({ ...reason, need: reason.need + step })),
        ),
        ...named(
          "a counted cell left out",
          without(reason.cells).map((cells) => ({ ...reason, cells })),
        ),
        ...named(
          "another count of a state",
          withState(reason.units, (state) =>
            [-1, 1].map((step) => ({ ...state, count: state.count + step })),
          ).map((units) => ({ ...reason, units })),
        ),
        ...named(
          "a kept state refuted, or a refuted one kept",
          withState(reason.units, (state) =>
            state.status === "dead"
              ? []
              : [{ ...state, status: state.status === "kept" ? "refuted" : "kept" }],
          ).map((units) => ({ ...reason, units })),
        ),
        ...WRONG_EXCLUSIONS.flatMap(([change, wrong]) =>
          named(
            change,
            withState(reason.units, (state) =>
              state.status === "dead" ? wrong(state.dead).map((dead) => ({ ...state, dead })) : [],
            ).map((units) => ({ ...reason, units })),
          ),
        ),
        ...(reason.kind === "hand-fit"
          ? named(
              "a fit left out",
              without(reason.fits).map((fits) => ({ ...reason, fits })),
            )
          : []),
      ];
    case "line-fit":
      return [
        ...named(
          "a completion left out",
          without(reason.completions).map((completions) => ({
            ...reason,
            completions,
            total: reason.total - 1,
          })),
        ),
        ...named(
          "another total",
          [-1, 1].map((step) => ({ ...reason, total: reason.total + step })),
        ),
        ...WRONG_EXCLUSIONS.flatMap(([change, wrong]) =>
          named(
            change,
            replacing(reason.excluded, wrong).map((excluded) => ({ ...reason, excluded })),
          ),
        ),
      ];
    default:
      throw new Error(`a ${reason.kind} is no reason of the three-hand game`);
  }
}

/** Copies of a what-if of the three-hand game. */
function wrongWhatIfs(reason: WhatIf): [string, Reason][] {
  const { contradiction } = reason;
  const copies: [string, Reason][] = [
    ...others(reason.assumed).map((assumed): [string, Reason] => [
      "another assumed hand",
      { ...reason, assumed },
    ]),
    ...replacing(reason.chain, (item: Implication) => [{ ...item, round: item.round - 1 }]).map(
      (chain): [string, Reason] => [
        "a move one round earlier",
        { ...reason, chain: chain.toSorted((a, b) => a.round - b.round) },
      ],
    ),
  ];
  const ending = (change: string, items: readonly WhatIf["contradiction"][]) => {
    copies.push(
      ...items.map((item): [string, Reason] => [change, { ...reason, contradiction: item }]),
    );
  };
  if (contradiction.kind === "rule" && contradiction.violation.kind === "quota") {
    const { violation } = contradiction;
    ending(
      "another count of the broken quota",
      [-1, 1].map((step) => ({
        ...contradiction,
        violation: { ...violation, count: violation.count + step },
      })),
    );
  }
  if (contradiction.kind === "no-hand") {
    for (const [change, wrong] of WRONG_EXCLUSIONS) {
      ending(
        change,
        replacing(contradiction.excluded, wrong).map((excluded) => ({
          ...contradiction,
          excluded: excluded as typeof contradiction.excluded,
        })),
      );
    }
  }
  if (contradiction.kind === "no-place") {
    ending(
      "a counted cell left out",
      without(contradiction.cells).map((cells) => ({ ...contradiction, cells })),
    );
  }
  return copies;
}

/**
 * Copies of a step of the three-hand game that are each wrong in one detail,
 * whatever the board: an action with another hand, with another cell or left
 * out, and a detail of the reason that the reader has to hold against the
 * board. An exclusion that claims to be `noted` is wrong because a hand that
 * the notes show to be out is never excluded for another reason. `size` is
 * the side of the board.
 *
 * Some changes are left out because the copy can be right: a what-if without
 * one of its moves, another assumed hand with the action that goes with it,
 * and an exclusion replaced by another one of the same hand. A `line-fit`
 * without one of its exclusions and a `no-place` without one of its blocked
 * cells are right under a condition, which the tests check on their own.
 *
 * A helper for the tests of this package; it is not part of the build.
 */
export function wrongCopies(step: Step, size: number): WrongCopy[] {
  const next = ({ row, col }: Cell): Cell => ({ row, col: (col + 1) % size });
  const actions: [string, Action[]][] = [
    ...replacing(step.actions, (action) =>
      others(action.hand).map((hand) => ({ ...action, hand })),
    ).map((list): [string, Action[]] => ["an action with another hand", list]),
    ...replacing(step.actions, (action) => [{ ...action, cell: next(action.cell) }]).map(
      (list): [string, Action[]] => ["an action in another cell", list],
    ),
    ...without(step.actions).map((list): [string, Action[]] => ["an action left out", list]),
  ];
  const reasons =
    step.reason.kind === "what-if" ? wrongWhatIfs(step.reason) : wrongReasons(step.reason);
  return [
    ...actions.map(([change, list]) => ({ change, step: { ...step, actions: list } })),
    ...reasons.map(([change, reason]) => ({ change, step: { ...step, reason } })),
  ];
}
