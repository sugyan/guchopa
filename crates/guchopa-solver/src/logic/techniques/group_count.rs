//! The technique `group-count`: groups of empty cells that each hold a hand
//! at least once fill the quota of the hand together with the cells that
//! hold it.
//!
//! # The groups
//!
//! A is a hand, B is the other one, and `h` is the quota of the line. A
//! *group* of the line for A is a set of empty cells that holds A at least
//! once for one of these reasons:
//!
//! - an *`x` pair*: two neighbouring empty cells with an `x` between them;
//! - a *capped pair*: two empty cells that make three cells in a row together
//!   with a cell that holds B, the *cap*, which would be three B with two
//!   more. The cap lies before the two cells, behind them or between them.
//!   Two neighbours with an `x` between them are an `x` pair and no capped
//!   pair, and two neighbours between two B have the one before them as
//!   their cap;
//! - a *triple*: three empty cells in a row.
//!
//! A *family* is a set of groups of which no two share a cell. It *counts*
//! when
//!
//! - the number of cells that hold A and the number of its groups add up to
//!   `h`,
//! - at least one of its groups is a capped pair or a triple, because `x`
//!   pairs alone are a `cross-pair-count`, and
//! - at least one empty cell of the line lies in none of its groups.
//!
//! Then every group holds A exactly once, and every empty cell outside of the
//! groups holds B.
//!
//! # The family of an instance
//!
//! *The two walks* pick a family from the first cell of the line on. The first
//! walk takes pairs of neighbours: where it stands on the first cell of one
//! that is a group, it takes the pair and goes on behind it, and anywhere else
//! it goes on by one cell. The second walk takes triples in the same way from
//! the empty cells that are in no pair. Neither takes a capped pair with the
//! cap between its cells.
//!
//! A line has an instance for A when
//!
//! 1. the family of the two walks counts, or, failing that,
//! 2. one of the families with the largest number of groups counts.
//!
//! The family of the instance is that of the two walks in the first case. In
//! the second it is the first one of the largest families that count, in this
//! order: of two families, that one comes first which, at the first position
//! where they differ in the group that starts there, has the pair of this cell
//! and the next one, or else the triple, or else the pair around a cap; a
//! family without a group that starts there comes last.
//!
//! In a line that has a completion, every family that counts is one of the
//! largest: a group holds A at least once, so no family has more groups than
//! the line lacks A.

use std::ops::ControlFlow;

use guchopa_core::{Hand, MAX_SIZE};

use super::{Instance, Kind, Visit, bits, cells, edges, placing};
use crate::logic::state::{LineView, TWO_HANDS, other};
use crate::logic::step::{CappedPair, Reason};

/// Groups of a line for one hand, either all that it has or those of a
/// family. Every field is the set of the first positions of the groups of
/// one kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Groups {
    /// The `x` pairs.
    crossed: u16,
    /// The capped pairs whose cap is the cell before them.
    capped_before: u16,
    /// The capped pairs whose cap is the cell behind them.
    capped_behind: u16,
    /// The capped pairs whose cap is the cell between them.
    capped_around: u16,
    /// The triples.
    triples: u16,
}

impl Groups {
    /// Every group of `view` for the hand whose other hand is `b`.
    fn every(view: &LineView, b: Hand) -> Groups {
        let empty = view.empty();
        let held = view.held(b);
        // The first cells of two empty neighbours, by what makes a pair of
        // them: each such cell is in one of the three sets at most.
        let open = empty & (empty >> 1);
        let crossed = open & view.differ();
        let capped_before = open & !crossed & (held << 1);
        let capped_behind = open & !crossed & !capped_before & (held >> 2);
        Groups {
            crossed,
            capped_before,
            capped_behind,
            capped_around: empty & (held >> 1) & (empty >> 2),
            triples: open & (empty >> 2),
        }
    }

    /// The family of the two walks, when `self` is every group of the line.
    fn walk(self) -> Groups {
        let pairs = greedy(self.neighbours(), 2);
        let paired = pairs | pairs << 1;
        let free = self.triples & !(paired | paired >> 1 | paired >> 2);
        Groups {
            crossed: pairs & self.crossed,
            capped_before: pairs & self.capped_before,
            capped_behind: pairs & self.capped_behind,
            capped_around: 0,
            triples: greedy(free, 3),
        }
    }

    /// The groups of `self` that start at `pos`, each alone and with the
    /// number of cells from there to its last one, in the order in which a
    /// family with the one comes before a family with the other.
    fn starting(self, pos: u8) -> impl Iterator<Item = (Groups, u8)> {
        let here = 1 << pos;
        let pair = Groups {
            crossed: self.crossed & here,
            capped_before: self.capped_before & here,
            capped_behind: self.capped_behind & here,
            ..Groups::default()
        };
        let triple = Groups {
            triples: self.triples & here,
            ..Groups::default()
        };
        let around = Groups {
            capped_around: self.capped_around & here,
            ..Groups::default()
        };
        let groups = [(pair, 2), (triple, 3), (around, 3)];
        groups
            .into_iter()
            .filter(|(group, _)| *group != Groups::default())
    }

    /// The groups of `self` and those of `more`.
    fn with(self, more: Groups) -> Groups {
        Groups {
            crossed: self.crossed | more.crossed,
            capped_before: self.capped_before | more.capped_before,
            capped_behind: self.capped_behind | more.capped_behind,
            capped_around: self.capped_around | more.capped_around,
            triples: self.triples | more.triples,
        }
    }

    /// The first positions of the pairs of neighbours.
    fn neighbours(self) -> u16 {
        self.crossed | self.capped_before | self.capped_behind
    }

    /// The first positions of the capped pairs.
    fn capped(self) -> u16 {
        self.capped_before | self.capped_behind | self.capped_around
    }

    /// The number of groups.
    fn len(self) -> u32 {
        (self.crossed | self.capped()).count_ones() + self.triples.count_ones()
    }

    /// The positions of the cells of the groups.
    fn cells(self) -> u16 {
        let pairs = self.neighbours();
        let (around, triples) = (self.capped_around, self.triples);
        pairs | pairs << 1 | around | around << 2 | triples | triples << 1 | triples << 2
    }

    /// The positions of the caps.
    fn caps(self) -> u16 {
        self.capped_before >> 1 | self.capped_behind << 2 | self.capped_around << 1
    }

    /// Whether the family `self` counts for the hand `a` in the line of
    /// `view`.
    fn counts(self, view: &LineView, a: Hand) -> bool {
        view.count(a) + self.len() == view.quota()
            && self.capped() | self.triples != 0
            && view.empty() & !self.cells() != 0
    }
}

/// What a walk from the first position to the last takes of `starts`, the
/// positions where a group of `length` cells can start: it takes the group
/// where it stands on such a position and goes on behind the group.
fn greedy(starts: u16, length: u8) -> u16 {
    let mut taken = 0;
    let mut rest = starts;
    while rest != 0 {
        let pos = rest.trailing_zeros();
        taken |= 1 << pos;
        // No group starts inside the one that was taken.
        rest &= !(((1 << length) - 1) << pos);
    }
    taken
}

/// The families with the largest number of groups in a line.
struct Largest<'a> {
    view: &'a LineView,
    /// The hand that is counted.
    hand: Hand,
    /// Every group of the line.
    every: Groups,
    /// For every position, and for the end of the line, how many groups a
    /// family can have at most among those that start there or later.
    most: [u32; MAX_SIZE as usize + 1],
}

impl<'a> Largest<'a> {
    /// The largest families that `every`, the groups of the line of `view`
    /// for `hand`, allows.
    fn new(view: &'a LineView, hand: Hand, every: Groups) -> Largest<'a> {
        let mut most = [0; MAX_SIZE as usize + 1];
        let pairs = every.neighbours();
        let wide = every.triples | every.capped_around;
        for pos in (0..usize::from(view.size())).rev() {
            most[pos] = most[pos + 1];
            for (starts, length) in [(pairs, 2), (wide, 3)] {
                if starts >> pos & 1 != 0 {
                    most[pos] = most[pos].max(1 + most[pos + length]);
                }
            }
        }
        Largest {
            view,
            hand,
            every,
            most,
        }
    }

    /// The first family that counts among the largest ones that begin with
    /// the groups of `family`, all of which end before `pos`.
    fn first_from(&self, pos: u8, family: Groups) -> Option<Groups> {
        if pos == self.view.size() {
            return family.counts(self.view, self.hand).then_some(family);
        }
        // A group, or a cell where none starts, that costs a group further
        // on leads to no family of the largest number.
        let most = |pos: u8| self.most[usize::from(pos)];
        let with_group = self
            .every
            .starting(pos)
            .filter(|(_, length)| 1 + most(pos + length) == most(pos))
            .find_map(|(group, length)| self.first_from(pos + length, family.with(group)));
        if with_group.is_none() && most(pos + 1) == most(pos) {
            return self.first_from(pos + 1, family);
        }
        with_group
    }
}

/// The groups of the instance for the hand `a` in the line of `view`, or
/// `None` when the line has none.
fn family(view: &LineView, a: Hand) -> Option<Groups> {
    let b = other(a);
    // The line has two empty cells or more for every A that it lacks and
    // one that is left, so it holds A more often than B.
    if view.count(a) <= view.count(b) {
        return None;
    }
    let every = Groups::every(view, b);
    let walked = every.walk();
    if walked.counts(view, a) {
        return Some(walked);
    }
    if every.capped() | every.triples == 0 {
        return None;
    }
    let largest = Largest::new(view, a, every);
    if view.count(a) + largest.most[0] != view.quota() {
        return None;
    }
    largest.first_from(0, Groups::default())
}

/// Visits the hands, rock first, for which the line of `view` has an
/// instance, and puts the other hand into every empty cell outside of its
/// groups.
///
/// The step relies on the cells that hold the hand and on the caps.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    for (a, b) in TWO_HANDS {
        if let Some(groups) = family(view, a) {
            let premises = view.held(a) | groups.caps();
            let filled = placing(b, view.empty() & !groups.cells());
            visit(&Instance::new(view, a, Kind::GroupCount, filled, premises))?;
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand`.
pub(super) fn reason(view: &LineView, hand: Hand) -> Reason {
    let line = view.line();
    let groups = family(view, hand).expect("the line has an instance for the hand");
    let capped = bits(groups.capped()).map(|pos| {
        let starts_here = |starts: u16| starts >> pos & 1 != 0;
        let (second, cap) = if starts_here(groups.capped_before) {
            (pos + 1, pos - 1)
        } else if starts_here(groups.capped_behind) {
            (pos + 1, pos + 2)
        } else {
            (pos + 2, pos + 1)
        };
        CappedPair {
            cells: [line.cell(pos), line.cell(second)],
            cap: line.cell(cap),
        }
    });
    let triples = bits(groups.triples).map(|pos| [pos, pos + 1, pos + 2].map(|at| line.cell(at)));
    Reason::GroupCount {
        line,
        hand,
        cells: cells(line, view.held(hand)),
        pairs: edges(line, groups.crossed),
        capped: capped.collect(),
        triples: triples.collect(),
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::{Cell, Hand, Line, Sign};

    use crate::logic::state::TWO_HANDS;
    use crate::logic::step::{CappedPair, Reason, Step, Technique};
    use crate::logic::techniques::Instance;
    use crate::logic::techniques::testing::{
        Expected, Sketch, assert_scan_follows, cell, down, every_line, instances, place, right,
        sampled_lines, steps,
    };
    use crate::testing::Lcg;

    /// The capped pair of a row that starts in the column `col`, with its
    /// cap in the column `cap` before or behind the two cells.
    fn capped(row: u8, col: u8, cap: u8) -> CappedPair {
        CappedPair {
            cells: [cell(row, col), cell(row, col + 1)],
            cap: cell(row, cap),
        }
    }

    /// The capped pair of a row on both sides of its cap in the column `cap`.
    fn around(row: u8, cap: u8) -> CappedPair {
        CappedPair {
            cells: [cell(row, cap - 1), cell(row, cap + 1)],
            cap: cell(row, cap),
        }
    }

    /// The triple of a row that starts in the column `col`.
    fn triple(row: u8, col: u8) -> [Cell; 3] {
        [cell(row, col), cell(row, col + 1), cell(row, col + 2)]
    }

    #[test]
    fn a_pair_of_x_and_a_triple_take_the_last_two_papers_of_a_row() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | . . . . . . . . |
            |                 |
            | P .x. P . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        // One of the two cells at the `x` is paper, and one of the three
        // cells behind the second paper is, or they were three rocks. That
        // makes four, so the last cell is rock.
        let expected = Step {
            technique: Technique::GroupCount,
            actions: vec![place(1, 7, R)],
            reason: Reason::GroupCount {
                line: Line::Row(1),
                hand: P,
                cells: vec![cell(1, 0), cell(1, 3)],
                pairs: vec![right(1, 1)],
                capped: vec![],
                triples: vec![triple(1, 4)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn two_pairs_beside_one_rock_take_the_last_two_papers_of_a_row() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | P . . R . . P . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        // Two rocks before the rock in the middle would make three in a
        // row, and so would two rocks behind it.
        let expected = Step {
            technique: Technique::GroupCount,
            actions: vec![place(0, 7, R)],
            reason: Reason::GroupCount {
                line: Line::Row(0),
                hand: P,
                cells: vec![cell(0, 0), cell(0, 6)],
                pairs: vec![],
                capped: vec![capped(0, 1, 3), capped(0, 4, 3)],
                triples: vec![],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_pair_of_x_and_a_capped_pair_fill_a_column() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | . . . . . . . . |
            |       x         |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . P . . . . |
            |                 |
            | . . . R . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . P . . . . |
            +-----------------+",
        );
        let expected = Step {
            technique: Technique::GroupCount,
            actions: vec![place(2, 3, R)],
            reason: Reason::GroupCount {
                line: Line::Col(3),
                hand: P,
                cells: vec![cell(3, 3), cell(7, 3)],
                pairs: vec![down(0, 3)],
                capped: vec![CappedPair {
                    cells: [cell(5, 3), cell(6, 3)],
                    cap: cell(4, 3),
                }],
                triples: vec![],
            },
        };
        assert_eq!(found, [expected]);
    }

    /// The step for paper in the row `row` of a board: the columns that hold
    /// paper, the columns of the `x` signs, the capped pairs, and the columns
    /// that take rock.
    fn in_row(row: u8, held: &[u8], pairs: &[u8], capped: Vec<CappedPair>, filled: &[u8]) -> Step {
        Step {
            technique: Technique::GroupCount,
            actions: filled.iter().map(|&col| place(row, col, R)).collect(),
            reason: Reason::GroupCount {
                line: Line::Row(row),
                hand: P,
                cells: held.iter().map(|&col| cell(row, col)).collect(),
                pairs: pairs.iter().map(|&col| right(row, col)).collect(),
                capped,
                triples: vec![],
            },
        }
    }

    #[test]
    fn the_first_walk_takes_a_pair_where_it_first_can() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | . . . R P P R P |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | R . . R P . P P |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | .x. R . . P P . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        let expected = [
            // The three empty cells at the start are no triple: the second
            // and the third are a pair before the rock, and the first is
            // left over.
            in_row(0, &[4, 5, 7], &[], vec![capped(0, 1, 3)], &[0]),
            // Between two rocks the cap is the one before the pair.
            in_row(3, &[4, 6, 7], &[], vec![capped(3, 1, 0)], &[5]),
            // Two cells that `x` joins are a pair of `x`, also before a
            // rock.
            in_row(6, &[5, 6], &[0], vec![capped(6, 3, 2)], &[7]),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_pair_with_an_equal_sign_is_capped_like_one_without_a_sign() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | R .=. P R P . P |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        // The row has no solution: the pair holds two papers, which makes
        // five. As a group it holds at least one.
        let expected = in_row(0, &[3, 5, 7], &[], vec![capped(0, 1, 0)], &[6]);
        assert_eq!(found, [expected]);
    }

    #[test]
    fn two_cells_around_a_rock_are_a_capped_pair() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | .x. . P . R . P |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        // The two ends of the `x` hold a paper, and so do the two cells around
        // the rock, or there would be three rocks in a row.
        let expected = in_row(2, &[3, 7], &[0], vec![around(2, 5)], &[2]);
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_pair_that_the_first_walk_takes_can_cost_a_group() {
        let found = steps(
            Technique::GroupCount,
            "
            +---------------------+
            | P . R . .x. . P .x. |
            |                     |
            | . . . . . . . . . . |
            |                     |
            | . . . . . . . . . . |
            |                     |
            | . . . . . . . . . . |
            |                     |
            | . . . . . . . . . . |
            |                     |
            | . . . . . . . . . . |
            |                     |
            | . . . . . . . . . . |
            |                     |
            | . . . . . . . . . . |
            |                     |
            | . . . . . . . . . . |
            |                     |
            | . . . . . . . . . . |
            +---------------------+",
        );
        // The first walk takes the two cells behind the rock, of which the
        // second one is an end of the `x`, and comes to two groups in all. The
        // two cells around the rock leave both `x` pairs to be counted.
        let expected = in_row(0, &[0, 7], &[4, 8], vec![around(0, 2)], &[6]);
        assert_eq!(found, [expected]);
    }

    #[test]
    fn the_family_of_the_two_walks_comes_before_all_others() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | .x. . R . . P P |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        // The pair around the rock starts before the one behind it, so its
        // family is the first in order. It would leave the sixth cell.
        let expected = in_row(0, &[6, 7], &[0], vec![capped(0, 4, 3)], &[2]);
        assert_eq!(found, [expected]);
    }

    #[test]
    fn of_the_largest_families_the_first_one_that_counts_is_taken() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | .x. . P .x. . P |
            |                 |
            | . . . . . . . . |
            |                 |
            | .x.x. P . R . P |
            |                 |
            | . . . . . . . . |
            |                 |
            | P . R . R . P P |
            |                 |
            | . . . . . . . . |
            |                 |
            | .x. . . P . P P |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        let mut expected = [
            // The two `x` pairs fill the quota, which is a `cross-pair-count`.
            // Two families have a triple in the place of one of them, and the
            // one that starts with a pair comes first.
            in_row(0, &[3, 7], &[0], vec![], &[2]),
            // The pair of the first two cells comes before the one of the
            // second and the third.
            in_row(2, &[3, 7], &[0], vec![around(2, 5)], &[2]),
            // Of the two pairs around a rock the first one.
            in_row(4, &[0, 6, 7], &[], vec![around(4, 2)], &[5]),
            // The `x` pair alone is no family that counts. The triple of the
            // first three cells comes before the one of the three behind the
            // first.
            in_row(6, &[4, 6, 7], &[], vec![], &[3, 5]),
        ];
        for (step, start) in [(0, 4), (3, 0)] {
            let Reason::GroupCount { triples, line, .. } = &mut expected[step].reason else {
                panic!("another reason");
            };
            triples.push(triple(line.cell(0).row, start));
        }
        assert_eq!(found, expected);
    }

    #[test]
    fn a_count_that_is_off_by_one_is_no_instance() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | P . . P . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | R . . P . . P . |
            |                 |
            | . . . . . . . . |
            |                 |
            | P .x. . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        // The first row has one triple for paper and two pairs behind a
        // paper for rock. The third has one pair for paper, behind the
        // rock, and two pairs for rock, beside the paper in the middle.
        // The fifth has a pair and a triple for either hand and holds
        // paper once.
        assert_eq!(found, []);
    }

    #[test]
    fn groups_without_a_capped_pair_or_a_triple_or_without_a_cell_beside_them_are_no_instance() {
        let found = steps(
            Technique::GroupCount,
            "
            +-----------------+
            | P .x. R .x. P . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | P . . R . . P R |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | P R . . R P . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        // The first row is one for `cross-pair-count`. The two cells around
        // its rock are a capped pair, but one that costs both pairs of `x`. In
        // the fourth the two pairs beside the rock are all that is empty. In
        // the seventh
        // a pair lies between two rocks, which is one group for paper
        // where two are missing, and none for rock; the last two cells
        // follow a paper, which is one group for rock.
        assert_eq!(found, []);
    }

    /// Groups of a line: the first positions of the `x` pairs, the positions
    /// of the capped pairs with those of their caps, and the first positions of
    /// the triples.
    #[derive(Debug, Clone, Default)]
    struct Family {
        crossed: Vec<usize>,
        capped: Vec<([usize; 2], usize)>,
        triples: Vec<usize>,
    }

    impl Family {
        /// The number of groups.
        fn len(&self) -> usize {
            self.crossed.len() + self.capped.len() + self.triples.len()
        }

        /// The empty cells of the line that are in no group.
        fn outside(&self, sketch: &Sketch) -> Vec<usize> {
            let mut covered = vec![false; sketch.len()];
            for &pos in &self.crossed {
                covered[pos..pos + 2].fill(true);
            }
            for &(cells, _) in &self.capped {
                for pos in cells {
                    covered[pos] = true;
                }
            }
            for &pos in &self.triples {
                covered[pos..pos + 3].fill(true);
            }
            let mut outside = sketch.empty();
            outside.retain(|&pos| !covered[pos]);
            outside
        }

        /// Whether the groups and the cells that hold `a` add up to the quota,
        /// at least one group is a capped pair or a triple, and some empty
        /// cell lies outside the groups.
        fn counts(&self, sketch: &Sketch, a: Hand) -> bool {
            sketch.holding(a).len() + self.len() == sketch.quota()
                && self.capped.len() + self.triples.len() > 0
                && !self.outside(sketch).is_empty()
        }

        /// The instance that puts the other hand of `a` into the cells
        /// outside. It relies on the cells that hold `a` and on the caps.
        fn expected(&self, sketch: &Sketch, a: Hand, b: Hand) -> Expected {
            let holding = sketch.holding(a);
            let outside = self.outside(sketch);
            let mut premises = holding.clone();
            premises.extend(self.capped.iter().map(|&(_, cap)| cap));
            premises.sort_unstable();
            premises.dedup();
            Expected {
                step: Step {
                    technique: Technique::GroupCount,
                    actions: outside.iter().map(|&pos| sketch.place(pos, b)).collect(),
                    reason: Reason::GroupCount {
                        line: sketch.line,
                        hand: a,
                        cells: sketch.cells_at(&holding),
                        pairs: self.crossed.iter().map(|&pos| sketch.edge(pos)).collect(),
                        capped: self
                            .capped
                            .iter()
                            .map(|&(cells, cap)| CappedPair {
                                cells: cells.map(|pos| sketch.cell(pos)),
                                cap: sketch.cell(cap),
                            })
                            .collect(),
                        triples: self
                            .triples
                            .iter()
                            .map(|&pos| [pos, pos + 1, pos + 2].map(|at| sketch.cell(at)))
                            .collect(),
                    },
                },
                premises: sketch.cells_at(&premises),
            }
        }
    }

    /// The groups of the line of `sketch` for the hand whose other hand is
    /// `b`, as the two walks build them.
    fn walks(sketch: &Sketch, b: Hand) -> Family {
        let n = sketch.len();
        let is_empty = |pos: usize| pos < n && sketch.cells[pos].is_none();
        let holds_b = |pos: usize| pos < n && sketch.cells[pos] == Some(b);
        let mut family = Family::default();
        let mut paired = vec![false; n];
        let mut pos = 0;
        while pos < n {
            if !(is_empty(pos) && is_empty(pos + 1)) {
                pos += 1;
                continue;
            }
            if sketch.signs[pos] == Some(Sign::Differ) {
                family.crossed.push(pos);
            } else if pos > 0 && holds_b(pos - 1) {
                family.capped.push(([pos, pos + 1], pos - 1));
            } else if holds_b(pos + 2) {
                family.capped.push(([pos, pos + 1], pos + 2));
            } else {
                pos += 1;
                continue;
            }
            paired[pos] = true;
            paired[pos + 1] = true;
            pos += 2;
        }
        let mut pos = 0;
        while pos < n {
            if (pos..pos + 3).all(|at| is_empty(at) && !paired[at]) {
                family.triples.push(pos);
                pos += 3;
            } else {
                pos += 1;
            }
        }
        family
    }

    /// Adds every family of groups of the line of `sketch`, for the hand whose
    /// other hand is `b`, to `all`: those that hold the groups of `begun`, which
    /// all end before `pos`, and any others from there on. They come in the
    /// order in which the definition tries them.
    fn families(sketch: &Sketch, b: Hand, pos: usize, begun: &Family, all: &mut Vec<Family>) {
        if pos == sketch.len() {
            all.push(begun.clone());
            return;
        }
        let hand = |at: usize| sketch.cells.get(at).copied();
        let is_empty = |at: usize| hand(at) == Some(None);
        let holds_b = |at: usize| hand(at) == Some(Some(b));
        if is_empty(pos) && is_empty(pos + 1) {
            let mut with_pair = begun.clone();
            if sketch.signs[pos] == Some(Sign::Differ) {
                with_pair.crossed.push(pos);
            } else if pos > 0 && holds_b(pos - 1) {
                with_pair.capped.push(([pos, pos + 1], pos - 1));
            } else if holds_b(pos + 2) {
                with_pair.capped.push(([pos, pos + 1], pos + 2));
            }
            if with_pair.len() > begun.len() {
                families(sketch, b, pos + 2, &with_pair, all);
            }
        }
        if (pos..pos + 3).all(is_empty) {
            let mut with_triple = begun.clone();
            with_triple.triples.push(pos);
            families(sketch, b, pos + 3, &with_triple, all);
        }
        if is_empty(pos) && holds_b(pos + 1) && is_empty(pos + 2) {
            let mut with_both_sides = begun.clone();
            with_both_sides.capped.push(([pos, pos + 2], pos + 1));
            families(sketch, b, pos + 3, &with_both_sides, all);
        }
        families(sketch, b, pos + 1, begun, all);
    }

    /// The technique as it is defined: the family of the two walks when it
    /// counts, or else the first of the families with the largest number of
    /// groups that counts. Every cell outside of its groups is B. A is rock
    /// first.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut found = Vec::new();
        for (a, b) in TWO_HANDS {
            let walked = walks(sketch, b);
            if walked.counts(sketch, a) {
                found.push(walked.expected(sketch, a, b));
                continue;
            }
            let mut all = Vec::new();
            families(sketch, b, 0, &Family::default(), &mut all);
            let largest = all.iter().map(Family::len).max().unwrap();
            let first = all
                .iter()
                .find(|family| family.len() == largest && family.counts(sketch, a));
            found.extend(first.map(|family| family.expected(sketch, a, b)));
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::GroupCount, definition);
    }

    /// What the instances of a number of lines are made of.
    #[derive(Debug, Default)]
    struct Tally {
        /// The instances with the family of the two walks.
        walked: usize,
        /// Those with another family, and how many of these have a capped pair
        /// around its cap.
        others: usize,
        around: usize,
    }

    #[test]
    fn a_family_of_the_two_walks_that_counts_is_the_one_of_the_instance() {
        let mut tally = Tally::default();
        let mut check = |sketch: &Sketch| {
            let view = sketch.view();
            let found = instances(Technique::GroupCount, &view);
            for (a, b) in TWO_HANDS {
                let of_the_hand = |instance: &&Instance| instance.hand == a;
                let step = found.iter().find(of_the_hand).map(Instance::step);
                let walked = walks(sketch, b);
                if walked.counts(sketch, a) {
                    let expected = walked.expected(sketch, a, b).step;
                    assert_eq!(step, Some(expected), "{sketch:?}");
                    tally.walked += 1;
                } else if let Some(step) = step {
                    let Reason::GroupCount { capped, .. } = step.reason else {
                        panic!("{step:?}");
                    };
                    let gap = |pair: &CappedPair| {
                        let [first, second] = pair.cells;
                        first.row.abs_diff(second.row) + first.col.abs_diff(second.col) == 2
                    };
                    tally.others += 1;
                    tally.around += usize::from(capped.iter().any(gap));
                }
            }
        };
        every_line(6, &mut check);
        let mut rng = Lcg(5);
        for n in [8, 10, 12, 16] {
            sampled_lines(n, 6_000, &mut rng, &mut check);
        }
        println!("{tally:?}");
        assert!(tally.walked > 1_000, "{tally:?}");
        assert!(tally.around > 1_000, "{tally:?}");
        assert!(tally.others > tally.around, "{tally:?}");
    }

    #[test]
    fn in_a_line_of_six_cells_last_one_fills_the_cells_of_every_instance() {
        // The line lacks the hand once there and has a single group: with
        // two groups and one cell that holds the hand, or with three
        // groups, no cell is left beside them. The hand in a cell beside
        // the group leaves the other hand for the whole group, which is
        // three in a row with the cap or without it, so `last-one` finds
        // the cell blocked.
        let mut instances_seen = 0;
        every_line(6, &mut |sketch| {
            let view = sketch.view();
            for instance in instances(Technique::GroupCount, &view) {
                let Reason::GroupCount {
                    hand,
                    cells,
                    pairs,
                    capped,
                    triples,
                    ..
                } = instance.reason()
                else {
                    panic!("{instance:?}");
                };
                assert_eq!(cells.len() + 1, sketch.quota(), "{sketch:?}");
                assert_eq!(pairs.len() + capped.len() + triples.len(), 1);

                let earlier: Vec<_> = instances(Technique::LastOne, &view)
                    .iter()
                    .filter(|last| {
                        matches!(last.reason(), Reason::LastOne { hand: lacking, .. } if lacking == hand)
                    })
                    .flat_map(Instance::placements)
                    .collect();
                for placement in instance.placements() {
                    assert!(earlier.contains(&placement), "{sketch:?}");
                }
                instances_seen += 1;
            }
        });
        assert!(instances_seen > 1_000, "{instances_seen}");

        // A line of four cells has no room: a group, a cell with the hand
        // and a cell beside them are four cells without the cap, and a
        // triple leaves no cell but the one with the hand.
        every_line(4, &mut |sketch| {
            assert_eq!(instances(Technique::GroupCount, &sketch.view()), []);
        });
    }
}
