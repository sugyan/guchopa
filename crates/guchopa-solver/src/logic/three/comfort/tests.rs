//! The search for the instance of a walk against the list of all instances,
//! on many boards. The condition as a whole is compared with its definition
//! in the tests of the crate that follow whole puzzles
//! (`tests/logic/three/comfort.rs`).

use std::collections::BTreeSet;

use guchopa_core::{Cell, Hand, Puzzle};

use super::*;
use crate::logic::step::Difficulty;
use crate::testing::{Lcg, THREE, blur, cut, full_board_of};

/// What the comparisons have seen, by whether the picked instance rules a
/// hand out: boards with one instance, boards with several of which all have
/// the same cells, and boards with different places to look.
#[derive(Debug, Default)]
struct Seen {
    none: usize,
    single: usize,
    one_place: usize,
    several_places: usize,
    /// The picked instances that do something else than fill cells.
    ruling_out: usize,
}

/// The cells to which an instance does something, one by one.
fn cells(instance: &Instance) -> BTreeSet<Cell> {
    instance.actions().map(|action| action.cell()).collect()
}

/// Holds the width of the board and the instance of either pick, with the
/// answer whether another instance has other cells, to the list of all
/// instances of the board.
fn compare(puzzle: &Puzzle, marks: &Marks, config: &LogicConfig, seen: &mut Seen) {
    let mut sheet = Sheet::new(puzzle, puzzle.givens(), marks);
    let found = sheet.instances(config);
    let sets: Vec<BTreeSet<Cell>> = found.iter().map(cells).collect();
    for (instance, set) in found.iter().zip(&sets) {
        assert!(instance.cells().iter().eq(set.iter().copied()));
    }
    let union: BTreeSet<Cell> = sets.iter().flatten().copied().collect();
    assert_eq!(width(&mut sheet, config) as usize, union.len());

    let varied = sets.iter().any(|set| *set != sets[0]);
    match (found.len(), varied) {
        (0, _) => seen.none += 1,
        (1, _) => seen.single += 1,
        (_, false) => seen.one_place += 1,
        (_, true) => seen.several_places += 1,
    }
    for (pick, expected) in [(Pick::First, found.first()), (Pick::Last, found.last())] {
        // A fresh sheet: no table is there before the walk asks for it.
        let mut sheet = Sheet::new(puzzle, puzzle.givens(), marks);
        let asked = look(&mut sheet, config, pick, true);
        let expected = expected.copied();
        assert_eq!(
            asked,
            expected.map(|instance| (instance, varied)),
            "{puzzle}"
        );
        // Without the question, only the instance is promised.
        let unasked = look(&mut sheet, config, pick, false);
        assert_eq!(unasked.map(|(instance, _)| instance), expected);
        let rules_out = |instance: &Instance| {
            let mut actions = instance.actions();
            actions.any(|action| matches!(action, crate::logic::Action::Eliminate { .. }))
        };
        seen.ruling_out += usize::from(expected.as_ref().is_some_and(rules_out));
    }
}

#[test]
fn the_search_agrees_with_the_list_of_all_instances_on_many_boards() {
    let mut rng = Lcg(91);
    let mut seen = Seen::default();
    for (n, boards) in [(6, 200), (9, 60), (12, 10)] {
        for board in 0..boards {
            let solution = full_board_of(&mut rng, THREE, n);
            let (givens, signs) = (5 + rng.below(90), rng.below(50));
            let mut puzzle = cut(&mut rng, &solution, givens, signs);
            blur(&mut rng, &mut puzzle, [0, 0, 40][board % 3]);
            let mut marks = Marks::new(n);
            for (cell, held) in solution.iter() {
                for hand in Hand::ALL {
                    if board % 2 == 1 && hand != held && rng.chance(10) {
                        marks.insert(cell, hand);
                    }
                }
            }
            for max_tier in Difficulty::ALL {
                let config = LogicConfig {
                    max_tier,
                    ..LogicConfig::default()
                };
                compare(&puzzle, &marks, &config, &mut seen);
            }
        }
    }
    // Boards of every kind were among them.
    assert!(seen.none > 20 && seen.single > 20, "{seen:?}");
    assert!(seen.one_place > 5 && seen.several_places > 500, "{seen:?}");
    assert!(seen.ruling_out > 100, "{seen:?}");
}
