//! The parts of the comfort condition, each against the plain list of the
//! instances of a board.
//!
//! The condition as a whole is compared with its definition in the tests
//! of the crate that follow whole puzzles (`tests/logic/comfort.rs`).
//! Here the search for the instance of a walk, which scans the board from
//! either end and stops early, has to agree with the list of all
//! instances from the scan of the solver, written out and compared set by
//! set.

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use guchopa_core::{Cell, Puzzle};

use super::{Filled, Pick};
use crate::logic::state::State;
use crate::logic::step::Difficulty;
use crate::logic::techniques::{self, Instance};
use crate::logic::{LogicConfig, LogicSolver};
use crate::testing::{Lcg, cut, full_board};

/// The solver that stops after the techniques of `max_tier`.
fn capped(max_tier: Difficulty) -> LogicSolver {
    LogicSolver::new(LogicConfig {
        max_tier,
        ..LogicConfig::default()
    })
}

/// The board that the givens of the puzzle `text` make.
fn board(text: &str) -> State {
    let puzzle: Puzzle = text.parse().expect("the text draws a puzzle");
    State::new(&puzzle, puzzle.givens())
}

/// Every instance of the board for `solver`, in the order of the solver.
fn listed(solver: &LogicSolver, state: &State) -> Vec<Instance> {
    let mut found = Vec::new();
    let flow = techniques::scan(state, &solver.config(), &mut |instance| {
        found.push(*instance);
        ControlFlow::Continue(())
    });
    assert!(flow.is_continue());
    found
}

/// The cells that an instance fills.
fn cells(instance: &Instance) -> BTreeSet<Cell> {
    instance.placements().map(|(cell, _)| cell).collect()
}

/// What [`compare`] saw on a board.
#[derive(Debug, Default)]
struct Seen {
    /// Boards without an instance.
    none: usize,
    /// Boards with two or more instances that all fill the same cells.
    one_place: usize,
    /// Boards whose instances fill different sets of cells.
    several_places: usize,
    /// Pairs of instances in different lines that fill the same cell.
    crossings: usize,
}

/// Holds the width of the board and the instance of either pick, with the
/// answer whether another instance fills other cells, to the list of all
/// instances of the board.
fn compare(solver: &LogicSolver, state: &State, seen: &mut Seen) {
    let found = listed(solver, state);
    let sets: Vec<BTreeSet<Cell>> = found.iter().map(cells).collect();
    for (one, set) in found.iter().zip(&sets) {
        for (other, other_set) in found.iter().zip(&sets) {
            let same = set == other_set;
            assert_eq!(
                Filled::of(one) == Filled::of(other),
                same,
                "{one:?} {other:?}"
            );
            if same && one.line() != other.line() {
                seen.crossings += 1;
            }
        }
    }
    let union: BTreeSet<Cell> = sets.iter().flatten().copied().collect();
    assert_eq!(solver.width(state) as usize, union.len());

    let varied = sets.iter().any(|set| *set != sets[0]);
    match (found.len(), varied) {
        (0, _) => seen.none += 1,
        (1, _) => {}
        (_, false) => seen.one_place += 1,
        (_, true) => seen.several_places += 1,
    }
    for (pick, expected) in [(Pick::First, found.first()), (Pick::Last, found.last())] {
        // Without the question, only the instance is promised.
        let unasked = solver.look(state, pick, false);
        assert_eq!(unasked.map(|(instance, _)| instance), expected.copied());
        let asked = solver.look(state, pick, true);
        assert_eq!(asked, expected.map(|instance| (*instance, varied)));
    }
}

#[test]
fn the_search_agrees_with_the_list_of_all_instances_on_many_boards() {
    let mut rng = Lcg(11);
    let mut seen = Seen::default();
    for (n, boards) in [(4, 300), (6, 300), (8, 100)] {
        for _ in 0..boards {
            let solution = full_board(&mut rng, n);
            let givens = 10 + rng.below(60);
            let signs = rng.below(40);
            let puzzle = cut(&mut rng, &solution, givens, signs);
            let state = State::new(&puzzle, puzzle.givens());
            for max_tier in Difficulty::ALL {
                compare(&capped(max_tier), &state, &mut seen);
            }
        }
    }
    // Boards of every kind were among them.
    assert!(seen.none > 100, "{seen:?}");
    assert!(seen.one_place > 50, "{seen:?}");
    assert!(seen.several_places > 1000, "{seen:?}");
    assert!(seen.crossings > 1000, "{seen:?}");
}

/// The instance of each pick on the board of `text` for a solver of the
/// lowest tier, as its technique and the number of cells that it fills,
/// and whether another instance fills other cells.
fn picks(text: &str) -> [(String, usize, bool); 2] {
    let solver = capped(Difficulty::Easy);
    let state = board(text);
    compare(&solver, &state, &mut Seen::default());
    [Pick::First, Pick::Last].map(|pick| {
        let (instance, elsewhere) = solver.look(&state, pick, true).expect("an instance");
        let technique = instance.technique().to_string();
        (technique, instance.placements().count(), elsewhere)
    })
}

#[test]
fn one_instance_that_fills_two_cells_is_one_place() {
    // The sign under the rock and the sign beside it would be two places;
    // the pair of papers alone is one, with a cell on either side.
    let found = picks(
        "
        +---------+
        | . . . . |
        |         |
        | . P P . |
        |         |
        | . . . . |
        |         |
        | . . . . |
        +---------+",
    );
    // The full row of papers says the same about the same two cells.
    assert_eq!(
        found,
        [
            ("pair".to_string(), 2, false),
            ("quota-full".to_string(), 2, false)
        ]
    );
}

#[test]
fn two_instances_that_fill_the_same_cells_are_one_place() {
    // The cell between the two papers of the second row is a rock by the
    // sandwich, and by the sign under the paper above it: one place, seen
    // from a row and from a column.
    let found = picks(
        "
        +-------------+
        | . P . . . . |
        |   x         |
        | P . P . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+",
    );
    assert_eq!(
        found,
        [
            ("sandwich".to_string(), 1, false),
            ("sign".to_string(), 1, false)
        ]
    );

    // On a board of four cells a side the two papers fill the row, so
    // its last cell follows as well, which is another place.
    let found = picks(
        "
        +---------+
        | . P . . |
        |   x     |
        | P . P . |
        |         |
        | . . . . |
        |         |
        | . . . . |
        +---------+",
    );
    assert_eq!(
        found,
        [
            ("sandwich".to_string(), 1, true),
            ("quota-full".to_string(), 2, true)
        ]
    );
}

#[test]
fn a_set_of_cells_inside_another_one_is_a_place_of_its_own() {
    // The sandwich fills the second cell, and the full row fills the
    // second and the fourth.
    let found = picks(
        "
        +---------+
        | R . R . |
        |         |
        | . . . . |
        |         |
        | . . . . |
        |         |
        | . . . . |
        +---------+",
    );
    assert_eq!(
        found,
        [
            ("sandwich".to_string(), 1, true),
            ("quota-full".to_string(), 2, true)
        ]
    );
}

#[test]
fn a_board_without_an_instance_has_nothing_to_pick() {
    let solver = capped(Difficulty::Master);
    let state = board(
        "
        +---------+
        | R . . . |
        |         |
        | . . . . |
        |         |
        | . .x. . |
        |         |
        | . . . . |
        +---------+",
    );
    assert_eq!(listed(&solver, &state), []);
    for pick in [Pick::First, Pick::Last] {
        assert_eq!(solver.look(&state, pick, true), None);
        assert!(!solver.walk(state.clone(), pick));
    }
    assert_eq!(solver.width(&state), 0);
}

#[test]
fn a_walk_ends_on_the_full_board_or_on_a_single_place() {
    let solver = capped(Difficulty::Easy);
    // One empty cell is no bottleneck, although the board has one place:
    // the last row holds its two papers and so does the last column, and
    // both fill that cell.
    let state = board(
        "
        +---------+
        | R R P P |
        |         |
        | P P R R |
        |         |
        | R P R P |
        |         |
        | P R P . |
        +---------+",
    );
    assert_eq!(state.empty_cells(), 1);
    assert_eq!(listed(&solver, &state).len(), 2);
    for pick in [Pick::First, Pick::Last] {
        assert_eq!(
            solver.look(&state, pick, true).map(|found| found.1),
            Some(false)
        );
        assert!(solver.walk(state.clone(), pick));
    }

    // The pair of papers and the full row fill the same two cells, and
    // nothing else is to be seen on the board: a bottleneck at the start.
    let state = board(
        "
        +---------+
        | . . . . |
        |         |
        | . P P . |
        |         |
        | . . . . |
        |         |
        | . . . . |
        +---------+",
    );
    assert_eq!(listed(&solver, &state).len(), 2);
    for pick in [Pick::First, Pick::Last] {
        assert!(!solver.walk(state.clone(), pick));
    }
}
