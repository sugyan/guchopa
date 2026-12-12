//! The instances of whole boards, each list written out by hand.
//!
//! A step of the solver shows the first instance of a board only, while a
//! what-if speaks of every instance of a round. Each test here draws a
//! board and lists all its instances from the rules of the techniques
//! alone, in the order of the driver: the technique, the line, the hand of
//! the premise and the cells that the instance fills. The scans of the
//! solver and the definition both have to give exactly that list.

use std::ops::ControlFlow;

use guchopa_core::{Dir, Hand, Line, Puzzle};

use super::{IN_LINE, instances};
use crate::logic::LogicConfig;
use crate::logic::state::State;
use crate::logic::step::{Difficulty, Reason, Step};
use crate::logic::techniques::scan;

/// One instance on one line of text, with rows and columns counted from 1:
/// the technique, the line, the hand of the premise, which a
/// `line-enumeration` does not have, and the cells with the hands that go
/// into them.
fn told(step: &Step) -> String {
    let (line, hand) = match &step.reason {
        Reason::Pair { line, hand, .. }
        | Reason::Sandwich { line, hand, .. }
        | Reason::QuotaFull { line, hand, .. }
        | Reason::EqualPairCapped { line, hand, .. }
        | Reason::EqualPairQuota { line, hand, .. }
        | Reason::CrossPairCount { line, hand, .. }
        | Reason::LastOne { line, hand, .. }
        | Reason::LastPair { line, hand, .. }
        | Reason::GroupCount { line, hand, .. }
        | Reason::BalancedBlock { line, hand, .. } => (*line, Some(*hand)),
        // A sign belongs to the line that it lies in.
        Reason::Sign { edge, hand, .. } => {
            let line = match edge.dir {
                Dir::Right => Line::Row(edge.cell.row),
                Dir::Down => Line::Col(edge.cell.col),
            };
            (line, Some(*hand))
        }
        Reason::LineEnumeration { line, .. } => (*line, None),
        Reason::WhatIf { .. } => panic!("a what-if is no instance of a line"),
    };
    let mut text = step.technique.to_string();
    text += &match line {
        Line::Row(row) => format!(" row {}", usize::from(row) + 1),
        Line::Col(col) => format!(" column {}", usize::from(col) + 1),
    };
    if let Some(hand) = hand {
        text += &format!(" {hand}");
    }
    text.push(':');
    for action in &step.actions {
        let cell = action.cell();
        let letter = match action.hand() {
            Hand::Rock => 'R',
            Hand::Paper => 'P',
            Hand::Scissors => 'S',
        };
        let (row, col) = (usize::from(cell.row) + 1, usize::from(cell.col) + 1);
        text += &format!(" r{row}c{col}={letter}");
    }
    text
}

/// Every instance on the board that `text` draws, for a solver with the
/// techniques up to `max_tier` and the other limits of the default, in the
/// order of the driver.
///
/// # Panics
///
/// Panics if the scans of the solver and the definition give different
/// lists.
fn listed(text: &str, max_tier: Difficulty) -> Vec<String> {
    let puzzle: Puzzle = text.parse().expect("the text draws a board");
    let placed = puzzle.givens();
    let config = LogicConfig {
        max_tier,
        ..LogicConfig::default()
    };

    let mut scanned = Vec::new();
    let flow = scan(&State::new(&puzzle, placed), &config, &mut |instance| {
        scanned.push(told(&instance.step()));
        ControlFlow::Continue(())
    });
    assert!(flow.is_continue());

    let mut defined = Vec::new();
    for technique in IN_LINE {
        if technique.difficulty() > max_tier {
            continue;
        }
        for line in Line::all(puzzle.size()) {
            let found = instances(&puzzle, placed, line, technique, config.max_completions);
            for (reason, actions) in found {
                defined.push(told(&Step {
                    technique,
                    actions,
                    reason,
                }));
            }
        }
    }
    assert_eq!(scanned, defined, "{puzzle}");
    scanned
}

#[test]
fn a_full_line_without_a_pair_is_a_quota_full_and_no_cross_pair_count() {
    let found = listed(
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
        Difficulty::Master,
    );
    // The first row holds both of its rocks and has no `x`, so the count of
    // `cross-pair-count` has no pair to stand on: the step is the one of
    // `quota-full` and of no other counting technique. The row has a single
    // completion. The first and the third column have three, R R P P,
    // R P R P and R P P R, which is few enough to list, but they agree on
    // no cell; a `last-one` for rock finds no cell blocked there, and the
    // three empty cells are one group with no cell beside it.
    let expected = [
        "sandwich row 1 rock: r1c2=P",
        "quota-full row 1 rock: r1c2=P r1c4=P",
        "line-enumeration row 1: r1c2=P r1c4=P",
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_instances_of_a_technique_come_rock_first_and_end_with_the_tier() {
    let board = "
        +-------------+
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | R R . P . P |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";
    // The third row lacks one rock and one paper. Rock in the third cell
    // makes three rocks, so a `last-one` for rock puts paper there and rock
    // into the fifth cell, the only one left; paper in the fifth cell
    // leaves rock for the third, the same three rocks, so a `last-one` for
    // paper fills the same two cells. It is the last instance of the board
    // and follows the one for rock.
    let medium = [
        "pair row 3 rock: r3c3=P",
        "sandwich row 3 paper: r3c5=R",
        "last-one row 3 rock: r3c3=P r3c5=R",
        "last-one row 3 paper: r3c3=P r3c5=R",
    ];
    assert_eq!(listed(board, Difficulty::Medium), medium);
    assert_eq!(listed(board, Difficulty::Easy), medium[..2]);

    // The techniques above medium add the one completion of the row. No
    // column has a group count: an empty column has two triples, and a
    // column with one hand has that hand and one triple for it, or two
    // capped pairs for the other hand, which makes two of three each time.
    let mut master = medium.to_vec();
    master.push("line-enumeration row 3: r3c3=P r3c5=R");
    assert_eq!(listed(board, Difficulty::Master), master);
}

#[test]
fn the_technique_counts_before_the_line_and_the_rows_before_the_columns() {
    let board = "
        +-------------+
        | R R . . . . |
        |   x         |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | P=. . . . . |
        |             |
        | P . . . . . |
        |             |
        | . . . . . . |
        +-------------+";
    let easy = [
        "pair row 1 rock: r1c3=P",
        "pair column 1 paper: r3c1=R r6c1=R",
        "sign row 4 paper: r4c2=P",
        "sign column 2 rock: r2c2=P",
    ];
    assert_eq!(listed(board, Difficulty::Easy), easy);

    // Both signs have a placed end, so neither is a pair of two empty
    // cells for a technique of the next tier. The first row lacks one
    // rock: in its third cell it makes three rocks, in its last cell it
    // leaves three papers before it, and the two cells in between are both
    // free. The first column lacks one paper: in the third row it makes
    // three papers, in the last row it leaves three rocks at the top, so
    // it goes into the second row.
    let mut medium = easy.to_vec();
    medium.push("last-one row 1 rock: r1c3=P r1c6=P");
    medium.push("last-one column 1 paper: r2c1=P r3c1=R r6c1=R");
    assert_eq!(listed(board, Difficulty::Medium), medium);
}

#[test]
fn the_two_techniques_of_groups_and_pairs_stand_in_their_places() {
    let found = listed(
        "
        +-----------------+
        | P .x. P . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | .=. . . . R P R |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        +-----------------+",
        Difficulty::Master,
    );
    // The fifth row lacks two rocks. In the pair of `=` they leave three
    // papers behind it, so the pair is paper; then the third cell is rock,
    // or three papers start the row, and the row has two completions,
    // which differ in the fourth and the fifth cell.
    //
    // The first row holds two papers; the pair of `x` holds one and the
    // three cells behind the second paper hold one, which makes four. Its
    // completions are four, one too many to list: the paper of the pair
    // and the paper of the three cells, which is not in the first of
    // them, each have two places.
    //
    // Every column holds one hand at most, so it has no instance: its
    // groups and its hands make three of four at best.
    let expected = [
        "last-pair row 5 rock: r5c1=P r5c2=P",
        "group-count row 1 paper: r1c8=R",
        "line-enumeration row 5: r5c1=P r5c2=P r5c3=R",
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_pair_that_can_take_the_hand_is_left_to_the_techniques_above() {
    let found = listed(
        "
        +-------------+
        | .=. . P . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        |             |
        | R . . .=. . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+",
        Difficulty::Master,
    );
    // The first row lacks two papers, and its pair can take them:
    // P P R P R R. With rocks in the pair the row is R R P P R P, so its
    // two completions agree on the rock in the fifth cell.
    //
    // The fourth row lacks two rocks, and its pair can take them:
    // R P P R R P. The pair and its two neighbours are a block, which
    // holds the two rocks whatever the pair holds, so the second cell is
    // paper. With papers in the pair the row is R P R P P R, so the two
    // completions say the same.
    let expected = [
        "balanced-block row 4 rock: r4c2=P",
        "line-enumeration row 1: r1c5=R",
        "line-enumeration row 4: r4c2=P",
    ];
    assert_eq!(found, expected);
}
