//! The look of last resort, on boards on which the solver has no step
//! although it solves the puzzle from the givens. The other points of a hint
//! have their tests in `tests/logic/three/hints.rs`, which goes by the public
//! functions alone and plays whole games.
//!
//! All boards but the last one come from games in which a player followed the
//! hints, wrote their eliminations into the notes and filled one cell or more
//! on their own.

use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
use guchopa_core::{HandSet, Hands, Solution};

use super::*;
use crate::logic::step::{Difficulty, Reason, Technique, chain_length};
use crate::logic::three::testing::{cell, eliminate, place};
use crate::logic::three::what_if::Search;
use crate::logic::verify::verify_step_with_marks;
use crate::logic::{Hint, LogicSolver};
use crate::{ExactSolver, Uniqueness};

/// A board of a puzzle with its notes.
struct Position {
    /// The puzzle, without the line that names the hands.
    puzzle: &'static str,
    /// The hands of each row, with a dot for an empty cell.
    board: [&'static str; 9],
    /// The notes: the row and the column of a cell and the hands that its
    /// note holds.
    notes: &'static [(u8, u8, [Hand; 2])],
}

/// A board on which the solver has no step, with the hint for it.
struct Stuck {
    position: Position,
    /// What the hint rules out.
    hidden: Action,
    /// Whether the board shows that hand as ruled out only because a note of
    /// another cell does it there.
    rests_on_a_note: bool,
    /// The length of the what-if.
    length: usize,
}

/// The player has filled the second cell of the fourth row. A note in the
/// cell to the left of the hidden one now rules the hidden hand out, through
/// the sign between the two. The chain of the next what-if on the way of the
/// solver needs the cell below, from where that note is two signs away.
const BESIDE_A_NOTE: Stuck = Stuck {
    position: Position {
        puzzle: "
        +-------------------+
        | . .<. . .=.<. . . |
        |                 = |
        | . . . . . .>. . . |
        |       =     ^ v   |
        | . . . .>. . . .=. |
        | =                 |
        | . .<. .<. .<. . . |
        |         ^ ^       |
        | . .=. . . . .<. . |
        |       = =     ^   |
        | . .>. .<. . .<.<. |
        |     v           ^ |
        | . . . P<.<.<. . . |
        |             ^     |
        | . . . . . . . . . |
        |         = =     v |
        | . . . .>. .<. . . |
        +-------------------+",
        board: [
            "...PRRP..",
            "...RP....",
            "...RS....",
            ".SRPS....",
            ".PPSR....",
            "...SR....",
            "...PSRP..",
            "...RP.S..",
            "...SP....",
        ],
        notes: &[
            (3, 0, [R, P]),
            (3, 5, [P, S]),
            (3, 7, [R, P]),
            (3, 8, [R, P]),
            (4, 6, [R, S]),
            (4, 8, [P, S]),
        ],
    },
    hidden: Action::Eliminate {
        cell: Cell { row: 4, col: 7 },
        hand: S,
    },
    rests_on_a_note: true,
    length: 2,
};

/// The hidden elimination rests on no note: the cell is one of a pair that an
/// `=` joins. On the way of the solver a `line-count` makes it, before any
/// what-if.
const BY_A_PAIR: Stuck = Stuck {
    position: Position {
        puzzle: "
        +-------------------+
        | . . . .>.<. . . . |
        |   = ^     ^ v   v |
        | . .>. .>. . . . . |
        | =     v       ^   |
        | . . . .>.>. . .=. |
        |       ^           |
        | .>. . . . . . .>. |
        |   ^ =       ^ =   |
        | .>.>. . .>. . . . |
        | ^ v   =         v |
        | . S . . .<.<. . . |
        | v       ^ v       |
        | .>. . . . . .>. . |
        |     v             |
        | . . . . . . . . . |
        |         v         |
        | .<. . . . . . . . |
        +-------------------+",
        board: [
            "RPS......",
            "SPR......",
            "SS.......",
            "RSS......",
            "PRS......",
            "SS.......",
            "PRP......",
            "PRR......",
            "RP.......",
        ],
        notes: &[
            (2, 6, [R, P]),
            (5, 3, [R, P]),
            (5, 7, [R, P]),
            (5, 8, [R, P]),
            (6, 3, [R, S]),
        ],
    },
    hidden: Action::Eliminate {
        cell: Cell { row: 2, col: 7 },
        hand: S,
    },
    rests_on_a_note: false,
    length: 1,
};

/// The solver has no step on this board, nor on those that the first two
/// hints make of it. The first hidden elimination comes from a
/// `long-line-fit`.
const THREE_IN_A_ROW: Stuck = Stuck {
    position: Position {
        puzzle: "
        +-------------------+
        | .>. . . . .>. .<. |
        |       ^   v ^     |
        | . . . . . . . . . |
        |     ^         v   |
        | . . . . . . . . . |
        | ^ ^   =       v   |
        | .<. .>.>. . . . . |
        |   ^     ^         |
        | .=.>. . . . . . . |
        |     ^ ^     v ^   |
        | . . . . . . . . . |
        |       v   ^     ^ |
        | . . S>.>. .<.<.<. |
        |             =     |
        | . . . .=. . . . . |
        | =   ^     v       |
        | . . . .=. .<. . . |
        +-------------------+",
        board: [
            ".........",
            ".........",
            "...R.....",
            "..PRS....",
            "...PR....",
            ".P.SP....",
            "..SPR....",
            ".........",
            ".........",
        ],
        notes: &[
            (4, 1, [R, P]),
            (4, 5, [P, S]),
            (4, 8, [P, S]),
            (5, 7, [R, S]),
            (5, 8, [R, S]),
            (7, 3, [R, S]),
            (8, 3, [R, S]),
        ],
    },
    hidden: Action::Eliminate {
        cell: Cell { row: 0, col: 3 },
        hand: S,
    },
    rests_on_a_note: false,
    length: 2,
};

/// The hint takes a long chain. It runs into the cell of the note that the
/// hidden elimination rests on, puts the hand there that the note rules out,
/// and goes on.
const LONG: Stuck = Stuck {
    position: Position {
        puzzle: "
        +-------------------+
        | . . . .>. . . . . |
        |   =     v       = |
        | . .=.<. . . . . . |
        | v     =           |
        | . R . . . . .<.=. |
        |     ^ v       ^   |
        | .<. . . . . .>.<. |
        |       ^           |
        | . . .>. . . . . . |
        |   v v     v       |
        | . .<. . .=. .<. . |
        |         ^       ^ |
        | . . . . . .>. .<. |
        | v                 |
        | .<.>. .=. . . . . |
        |   = v             |
        | . . .<. . . .=. . |
        +-------------------+",
        board: [
            ".P.RS....",
            ".PPSP....",
            ".R.S.....",
            "SR.P.....",
            ".SRS.....",
            ".PS......",
            "SR.......",
            "PSPRR....",
            ".SRP..SS.",
        ],
        notes: &[
            (0, 0, [R, P]),
            (3, 4, [R, S]),
            (3, 6, [R, P]),
            (4, 0, [R, P]),
            (5, 0, [R, P]),
            (5, 6, [R, S]),
        ],
    },
    hidden: Action::Eliminate {
        cell: Cell { row: 2, col: 6 },
        hand: S,
    },
    rests_on_a_note: true,
    length: 12,
};

/// The first hidden elimination has a what-if of the length 6, and another
/// one of the way a shorter one.
const ONE_OF_TWO: Stuck = Stuck {
    position: Position {
        puzzle: "
        +-------------------+
        | . . . . . . .=. . |
        | =           v   v |
        | . .<. . . .=. . . |
        |     =             |
        | . . .=. . . . .=. |
        |   ^ ^ v           |
        | . . . . . .<. S>. |
        |         = v   v v |
        | . . .<.=. .=. . . |
        | v v               |
        | .>. . . . . . . . |
        |   ^       =     v |
        | . . . . . . .=. . |
        |       =           |
        | . . . . . . . . . |
        |       v ^   v     |
        | . .>.=.>. . .>.<. |
        +-------------------+",
        board: [
            "........S",
            "........P",
            ".........",
            ".......SP",
            ".......PR",
            ".........",
            "...R.....",
            "...RR....",
            ".RSSP....",
        ],
        notes: &[
            (4, 1, [P, S]),
            (4, 2, [R, P]),
            (8, 6, [R, P]),
            (8, 7, [R, S]),
            (8, 8, [R, P]),
        ],
    },
    hidden: Action::Eliminate {
        cell: Cell { row: 4, col: 0 },
        hand: P,
    },
    rests_on_a_note: true,
    length: 6,
};

/// A board with three right entries and with fewer notes than the hints up to
/// there would have left. Four hidden eliminations are left on it, all of the
/// last row.
const WITHOUT_A_HINT: Position = Position {
    puzzle: "
        +-------------------+
        | .=. . . . . . . . |
        |       ^     ^     |
        | . . . . . .>. . . |
        |       ^ v         |
        | . .>. . . . .>. . |
        | v                 |
        | . . .<. . .>. . . |
        |   ^   ^       = = |
        | .<. . .<.>. . . . |
        |                   |
        | . . . . . . . . . |
        |   ^     ^   v     |
        | . .>. .<. . .>.<. |
        | =           ^   v |
        | . . P . . .>.<. . |
        |   ^       =       |
        | .<.>.>. .>.=. .<. |
        +-------------------+",
    board: [
        "......R..",
        ".....SP..",
        ".........",
        ".........",
        ".........",
        ".........",
        ".........",
        "..P......",
        ".........",
    ],
    notes: &[(6, 6, [R, P]), (8, 3, [R, P]), (8, 8, [P, S])],
};

const ALL: [&Stuck; 5] = [
    &BESIDE_A_NOTE,
    &BY_A_PAIR,
    &THREE_IN_A_ROW,
    &LONG,
    &ONE_OF_TWO,
];

/// A game that has come to one of the boards.
struct Game {
    puzzle: Puzzle,
    solution: Solution,
    board: Board,
}

impl Game {
    fn of(position: &Position) -> Game {
        let text = format!("hands=3{}", position.puzzle);
        let puzzle: Puzzle = text.parse().expect("the text draws a puzzle");
        let Uniqueness::Unique(solution) = ExactSolver::new().uniqueness(&puzzle) else {
            panic!("the puzzle has one solution:\n{puzzle}");
        };
        let mut board = Board::new(puzzle.givens().clone());
        for (row, hands) in (0..).zip(position.board) {
            for (col, letter) in (0..).zip(hands.chars()) {
                let hand = Hand::ALL.into_iter().find(|hand| hand.letter() == letter);
                board.set(cell(row, col), hand);
            }
        }
        for &(row, col, hands) in position.notes {
            board.set_note(cell(row, col), HandSet::from_iter(hands));
        }
        Game {
            puzzle,
            solution,
            board,
        }
    }

    /// What the notes of the board rule out.
    fn marks(&self) -> Marks {
        let mut marks = Marks::new(self.board.size());
        for cell in Cell::all(self.board.size()) {
            let note = self.board.note(cell);
            for hand in Hand::ALL {
                if !note.is_empty() && !note.contains(hand) {
                    marks.insert(cell, hand);
                }
            }
        }
        marks
    }

    /// The board with everything that its notes rule out.
    fn sheet(&self) -> Sheet {
        Sheet::new(&self.puzzle, self.board.cells(), &self.marks())
    }

    /// Whether the table of the board rules the hand of `action` out through
    /// a sign.
    fn hides(&self, action: Action) -> bool {
        let mut sheet = self.sheet();
        sheet.table.raise(&sheet.state, Level::Full);
        let is_in = |level: Level| {
            sheet.table.excluded(level)[action.hand().index()].contains(action.cell())
        };
        is_in(Level::Full) && !is_in(Level::Direct)
    }

    /// The what-if for the elimination `action` on the board, whatever its
    /// length is.
    fn what_if(&self, action: Action) -> Option<Refutation> {
        let (cell, hand) = (action.cell(), action.hand());
        Search::new(&self.puzzle).refutation(&self.sheet(), cell, hand, usize::MAX)
    }

    /// Whether the solver finds a step on the board.
    fn has_a_step(&self, config: LogicConfig) -> bool {
        let first = Driver::new(&self.puzzle, config).first(&mut self.sheet());
        first.is_some()
    }

    fn hint(&self, config: LogicConfig) -> Hint {
        let hint = LogicSolver::new(config).hint(&self.puzzle, &self.board);
        hint.expect("the board is one of the puzzle")
    }

    /// What the solver does on its way from the givens.
    fn way(&self, config: LogicConfig) -> Vec<Action> {
        let way = LogicSolver::new(config).solve_with_difficulty(&self.puzzle);
        let steps = way.expect("a puzzle with three hands").steps;
        steps.into_iter().flat_map(|step| step.actions).collect()
    }

    /// Whether the solver rules the hand of `action` out on its way from the
    /// givens.
    fn is_on_the_way(&self, action: Action, config: LogicConfig) -> bool {
        self.way(config).contains(&action)
    }

    /// Checks that a hint says nothing that is wrong in the solution, and
    /// that its reason is a certificate on the board.
    fn check(&self, step: &Step, config: LogicConfig) {
        let board = self.board.cells();
        for action in &step.actions {
            let held = self.solution.get(action.cell());
            assert_eq!(board.get(action.cell()), None, "{step:?}");
            match *action {
                Action::Place { hand, .. } => assert_eq!(hand, held, "{step:?}"),
                Action::Eliminate { hand, .. } => assert_ne!(hand, held, "{step:?}"),
            }
        }
        let read = verify_step_with_marks(&self.puzzle, board, &self.marks(), step, &config);
        assert_eq!(read, Ok(()), "{step:?}");
    }

    /// Fills the cells of a hint and takes what it rules out from the notes.
    fn accept(&mut self, step: &Step) {
        for action in &step.actions {
            match *action {
                Action::Place { cell, hand } => self.board.set(cell, Some(hand)),
                Action::Eliminate { cell, hand } => {
                    let mut note = self.board.note(cell);
                    if note.is_empty() {
                        note = HandSet::full(Hands::Three);
                    }
                    note.remove(hand);
                    self.board.set_note(cell, note);
                }
            }
        }
    }
}

/// The length of the what-if of a step.
fn length(step: &Step) -> usize {
    match &step.reason {
        Reason::WhatIf {
            chain,
            contradiction,
            ..
        } => chain_length(chain, contradiction),
        reason => panic!("the step is a what-if: {reason:?}"),
    }
}

/// The configuration of a solver with the limit `longest` on a what-if.
fn limited(longest: u8) -> LogicConfig {
    LogicConfig {
        long_chain: Some(longest),
        ..LogicConfig::default()
    }
}

#[test]
fn the_hint_shows_by_a_what_if_what_the_table_has_already() {
    let config = LogicConfig::default();
    for stuck in ALL {
        let game = Game::of(&stuck.position);
        let context = || format!("{:?}\nof\n{}", game.board, game.puzzle);
        let rated = LogicSolver::default().solve_with_difficulty(&game.puzzle);
        assert_eq!(rated.unwrap().difficulty, Some(Difficulty::Master));
        assert!(!game.has_a_step(config), "{}", context());
        assert!(game.hides(stuck.hidden), "{}", context());
        assert!(game.is_on_the_way(stuck.hidden, config), "{}", context());
        let mut blank = Game::of(&stuck.position);
        for cell in Cell::all(blank.board.size()) {
            blank.board.set_note(cell, HandSet::EMPTY);
        }
        let without_notes = blank.hides(stuck.hidden);
        assert_eq!(without_notes, !stuck.rests_on_a_note, "{}", context());

        let Hint::Step(step) = game.hint(config) else {
            panic!("the board has a hint: {}", context());
        };
        assert_eq!(step.actions, [stuck.hidden], "{}", context());
        assert_eq!(length(&step), stuck.length, "{}", context());
        assert_eq!(step.technique, config.what_if(stuck.length));
        game.check(&step, config);
    }
}

/// Plays on from the board of `stuck` with hints alone, up to the solution,
/// and returns the number of hints for which the solver had no step.
fn hints_of_last_resort(stuck: &Stuck) -> usize {
    let config = LogicConfig::default();
    let mut game = Game::of(&stuck.position);
    let mut last_resorts = 0;
    loop {
        match game.hint(config) {
            Hint::Step(step) => {
                game.check(&step, config);
                // The solver itself never says what the table has.
                let is_hidden = step.actions.iter().all(|&action| game.hides(action));
                assert_eq!(is_hidden, !game.has_a_step(config), "{step:?}");
                last_resorts += usize::from(is_hidden);
                game.accept(&step);
            }
            Hint::Solved => {
                assert_eq!(game.board.cells(), &game.solution.to_grid());
                return last_resorts;
            }
            hint => panic!("{hint:?} on {:?}\nof\n{}", game.board, game.puzzle),
        }
    }
}

#[test]
fn hints_alone_lead_on_to_the_solution() {
    for stuck in [&BESIDE_A_NOTE, &BY_A_PAIR] {
        assert_eq!(hints_of_last_resort(stuck), 1);
    }
}

#[test]
fn hints_alone_lead_on_to_the_solution_after_a_long_what_if() {
    assert_eq!(hints_of_last_resort(&LONG), 1);
}

#[test]
fn hints_alone_lead_on_to_the_solution_after_three_of_last_resort() {
    assert_eq!(hints_of_last_resort(&THREE_IN_A_ROW), 3);
}

#[test]
fn a_step_of_the_solver_comes_before_any_hidden_elimination() {
    let config = LogicConfig::default();
    let hidden = BESIDE_A_NOTE.hidden;
    // One entry more gives the solver a `sign`, the other one a what-if. The
    // elimination is as hidden as before, and its what-if is a shorter one.
    let entries = [
        (place(5, 6, P), Technique::Sign, place(5, 7, S)),
        (place(6, 0, R), Technique::WhatIfLong, eliminate(6, 1, P)),
    ];
    for (entry, technique, action) in entries {
        let mut game = Game::of(&BESIDE_A_NOTE.position);
        assert_eq!(game.solution.get(entry.cell()), entry.hand());
        game.board.set(entry.cell(), Some(entry.hand()));
        assert!(game.hides(hidden));
        let what_if = game.what_if(hidden);
        assert!(what_if.is_some_and(|what_if| what_if.length <= 2));

        let Hint::Step(step) = game.hint(config) else {
            panic!("the solver has a step");
        };
        assert_eq!(
            (step.technique, &step.actions[..]),
            (technique, &[action][..])
        );
        let board = game.board.cells();
        let first = LogicSolver::default().next_step_with_marks(&game.puzzle, board, &game.marks());
        assert_eq!(first, Ok(Some(step)));
    }
}

#[test]
fn a_solver_without_what_ifs_takes_no_look_of_last_resort() {
    for max_tier in [Difficulty::Hard, Difficulty::Expert] {
        let config = LogicConfig {
            max_tier,
            ..LogicConfig::default()
        };
        for stuck in ALL {
            assert_eq!(
                Game::of(&stuck.position).hint(config),
                Hint::Stuck,
                "{max_tier}"
            );
        }
    }
    // It is not that the way of such a solver would end too early.
    let expert = LogicConfig {
        max_tier: Difficulty::Expert,
        ..LogicConfig::default()
    };
    for stuck in [&BY_A_PAIR, &THREE_IN_A_ROW] {
        let game = Game::of(&stuck.position);
        assert!(game.is_on_the_way(stuck.hidden, expert) && game.hides(stuck.hidden));
    }
}

#[test]
fn a_limit_on_a_what_if_holds_for_the_look_of_last_resort() {
    // One deduction less than the only what-if of last resort has, and there
    // is no hint, although the solver with that limit makes the elimination
    // on its way.
    let game = Game::of(&LONG.position);
    let hint = game.hint(LogicConfig::default());
    assert_eq!(game.hint(limited(12)), hint);
    assert!(game.is_on_the_way(LONG.hidden, limited(11)));
    assert_eq!(game.hint(limited(11)), Hint::Stuck);

    // Here the look goes on to a hidden elimination whose what-if is short
    // enough.
    let game = Game::of(&ONE_OF_TWO.position);
    let hint = game.hint(LogicConfig::default());
    assert_eq!(game.hint(limited(6)), hint);
    assert!(game.is_on_the_way(ONE_OF_TWO.hidden, limited(5)));
    let Hint::Step(step) = game.hint(limited(5)) else {
        panic!("the board has a shorter one");
    };
    assert_eq!(step.actions, [eliminate(4, 4, R)]);
    assert_eq!((step.technique, length(&step)), (Technique::WhatIfShort, 3));
    assert!(game.hides(step.actions[0]));
    game.check(&step, limited(5));

    // The way is the one of the solver with the same limit. With 4 it ends
    // before this elimination, although its what-if is a short one.
    assert!(!game.is_on_the_way(step.actions[0], limited(4)));
    assert_eq!(game.hint(limited(4)), Hint::Stuck);
}

#[test]
fn a_board_that_lacks_notes_can_be_without_any_hint() {
    let config = LogicConfig::default();
    let mut game = Game::of(&WITHOUT_A_HINT);
    let rated = LogicSolver::default().solve_with_difficulty(&game.puzzle);
    assert_eq!(rated.unwrap().difficulty, Some(Difficulty::Master));
    assert!(!game.has_a_step(config));

    // Eliminations are hidden on the board, but each of them rests on a note,
    // and the chain that it starts ends without a contradiction.
    let eliminations = game.way(config).into_iter();
    let hidden = eliminations
        .filter(|&action| matches!(action, Action::Eliminate { .. }) && game.hides(action));
    let hidden: Vec<Action> = hidden.collect();
    let mut sorted = hidden.clone();
    sorted.sort_unstable_by_key(|action| action.cell().index(9));
    assert_eq!(
        sorted,
        [
            eliminate(8, 0, R),
            eliminate(8, 1, P),
            eliminate(8, 2, R),
            eliminate(8, 7, S)
        ]
    );
    assert!(hidden.iter().all(|&action| game.what_if(action).is_none()));
    assert_eq!(game.hint(config), Hint::Stuck);

    // Written into the notes, they are marks, and the solver goes on.
    for action in hidden {
        let (cell, hand) = (action.cell(), action.hand());
        let mut note = HandSet::full(Hands::Three);
        note.remove(hand);
        game.board.set_note(cell, note);
    }
    assert!(game.has_a_step(config));
}
