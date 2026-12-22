//! The technique `balanced-block`: four empty cells around an `=` take each
//! hand twice, which can use up a hand.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Instance, Kind, Visit, cells, edges, placing};
use crate::logic::state::{LineView, TWO_HANDS};
use crate::logic::step::Reason;

/// The blocks and the pairs that the technique counts in a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Chosen {
    /// The slots of the blocks: each carries `=` and is the middle of four
    /// empty cells.
    blocks: u16,
    /// The slots of the pairs: each carries `x` between two empty cells.
    pairs: u16,
    /// The positions of the cells of the blocks and of the pairs.
    covered: u16,
}

/// Visits the hands, rock first, whose cells in `view` together with the
/// blocks and the pairs of [`choose`] add up to the quota, a block counting
/// twice, while an empty cell lies outside of them. Every such cell takes
/// the other hand.
///
/// A line without a block is no instance: its pairs alone are the premise
/// of `cross-pair-count`, which comes earlier in the ladder.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    let chosen = choose(view);
    let outside = view.empty() & !chosen.covered;
    if chosen.blocks == 0 || outside == 0 {
        return ControlFlow::Continue(());
    }
    let held = 2 * chosen.blocks.count_ones() + chosen.pairs.count_ones();
    for (a, b) in TWO_HANDS {
        if view.count(a) + held == view.quota() {
            let kind = Kind::BalancedBlock;
            visit(&Instance::new(
                view,
                a,
                kind,
                placing(b, outside),
                view.held(a),
            ))?;
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand`.
pub(super) fn reason(view: &LineView, hand: Hand) -> Reason {
    let line = view.line();
    let chosen = choose(view);
    Reason::BalancedBlock {
        line,
        blocks: edges(line, chosen.blocks),
        pairs: edges(line, chosen.pairs),
        hand,
        cells: cells(line, view.held(hand)),
    }
}

/// The blocks and the pairs of a line, no two of which share a cell.
///
/// A *block* is four empty cells in a row with `=` between the middle two.
/// The middle two hold the same hand, so the outer two hold the other one,
/// or three equal hands would meet: a block holds each hand twice. A
/// *pair* is two empty cells joined by `x`, which hold each hand once.
///
/// They are chosen from the start of the line. At the position `p`, the
/// four cells from `p` on are taken when they are a block, and the walk
/// goes on behind them; otherwise the two cells from `p` on are taken when
/// they are a pair, and the walk goes on behind them; otherwise it goes on
/// at `p + 1`.
fn choose(view: &LineView) -> Chosen {
    let empty = view.empty();
    // The positions where a block and where a pair starts.
    let quads = empty & (empty >> 1) & (empty >> 2) & (empty >> 3);
    let block_starts = quads & (view.same() >> 1);
    let pair_starts = view.differ() & empty & (empty >> 1);

    let mut chosen = Chosen {
        blocks: 0,
        pairs: 0,
        covered: 0,
    };
    if block_starts == 0 {
        // Without a block the pairs are of no use to this technique.
        return chosen;
    }
    let mut pos = 0;
    while pos < view.size() {
        if block_starts >> pos & 1 != 0 {
            chosen.blocks |= 1 << (pos + 1);
            chosen.covered |= 0b1111 << pos;
            pos += 4;
        } else if pair_starts >> pos & 1 != 0 {
            chosen.pairs |= 1 << pos;
            chosen.covered |= 0b11 << pos;
            pos += 2;
        } else {
            pos += 1;
        }
    }
    chosen
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::{Line, Sign};

    use crate::logic::state::TWO_HANDS;
    use crate::logic::step::{Reason, Step, Technique};
    use crate::logic::techniques::testing::{
        Expected, Sketch, assert_scan_follows, cell, down, place, right, steps,
    };

    #[test]
    fn a_block_holds_the_last_two_rocks_of_a_row() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +-------------+
            | . .=. . R . |
            |             |
            | . . . . . . |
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
        let expected = Step {
            technique: Technique::BalancedBlock,
            actions: vec![place(0, 5, P)],
            reason: Reason::BalancedBlock {
                line: Line::Row(0),
                blocks: vec![right(0, 1)],
                pairs: vec![],
                hand: R,
                cells: vec![cell(0, 4)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_block_and_a_pair_hold_the_last_papers_of_a_column() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +-----------------+
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |     =           |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |     x           |
            | . . . . . . . . |
            |                 |
            | . . P . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        let expected = Step {
            technique: Technique::BalancedBlock,
            actions: vec![place(7, 2, R)],
            reason: Reason::BalancedBlock {
                line: Line::Col(2),
                blocks: vec![down(1, 2)],
                pairs: vec![down(4, 2)],
                hand: P,
                cells: vec![cell(6, 2)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn two_blocks_count_four_times() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +---------------------+
            | . . . . . . . . . . |
            |                     |
            | . .=. . . .=. . . R |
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
        let expected = Step {
            technique: Technique::BalancedBlock,
            actions: vec![place(1, 8, P)],
            reason: Reason::BalancedBlock {
                line: Line::Row(1),
                blocks: vec![right(1, 1), right(1, 5)],
                pairs: vec![],
                hand: R,
                cells: vec![cell(1, 9)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn a_block_comes_before_a_pair_that_starts_at_the_same_cell() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +-----------------+
            | .x.=. . R P R . |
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
        // With the pair of the first two cells there would be no block:
        // the third cell would have no empty neighbour on its left.
        let expected = Step {
            technique: Technique::BalancedBlock,
            actions: vec![place(0, 7, P)],
            reason: Reason::BalancedBlock {
                line: Line::Row(0),
                blocks: vec![right(0, 1)],
                pairs: vec![],
                hand: R,
                cells: vec![cell(0, 4), cell(0, 6)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn of_two_blocks_that_share_cells_the_first_is_the_block() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +-----------------+
            | . .=. .=.x. R . |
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
        // The second `=` lies between the block and the pair that follows
        // it.
        let expected = Step {
            technique: Technique::BalancedBlock,
            actions: vec![place(0, 7, P)],
            reason: Reason::BalancedBlock {
                line: Line::Row(0),
                blocks: vec![right(0, 1)],
                pairs: vec![right(0, 4)],
                hand: R,
                cells: vec![cell(0, 6)],
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn the_instances_come_rows_first() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . . . . . |
            |           = |
            | . . . . . . |
            |             |
            | P . .=. . . |
            |             |
            | . . . . . P |
            |             |
            | . . . . . . |
            +-------------+",
        );
        let expected = [
            Step {
                technique: Technique::BalancedBlock,
                actions: vec![place(3, 5, R)],
                reason: Reason::BalancedBlock {
                    line: Line::Row(3),
                    blocks: vec![right(3, 2)],
                    pairs: vec![],
                    hand: P,
                    cells: vec![cell(3, 0)],
                },
            },
            Step {
                technique: Technique::BalancedBlock,
                actions: vec![place(5, 5, R)],
                reason: Reason::BalancedBlock {
                    line: Line::Col(5),
                    blocks: vec![down(1, 5)],
                    pairs: vec![],
                    hand: P,
                    cells: vec![cell(4, 5)],
                },
            },
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn an_equal_pair_without_two_empty_neighbours_is_no_block() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +-------------+
            | .=. . . R . |
            |             |
            | P .=. . R . |
            |             |
            | . . . . . . |
            |             |
            | R . .=. P . |
            |             |
            | . . . . . . |
            |             |
            | . R . . .=. |
            +-------------+",
        );
        // From the top: the pair lies at the border; its left neighbour is
        // placed; its right neighbour is placed; it lies at the other
        // border.
        assert_eq!(found, []);
    }

    #[test]
    fn a_count_that_does_not_reach_the_quota_is_no_instance() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +-----------------+
            | . .=. . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . .=. . R . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . .=. . .x. . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . .=. . R R R . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        // From the top: the block alone holds two of four; with one rock
        // it holds three; with a pair it holds three; with three rocks it
        // holds five.
        assert_eq!(found, []);
    }

    #[test]
    fn a_line_without_a_cell_outside_the_blocks_and_pairs_is_no_instance() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +-------------+
            | . .=. . R P |
            |             |
            | . . . . . . |
            |             |
            | . .=. . .x. |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        assert_eq!(found, []);
    }

    #[test]
    fn pairs_without_a_block_are_left_to_cross_pair_count() {
        let found = steps(
            Technique::BalancedBlock,
            "
            +-------------+
            | .x. R R . . |
            |             |
            | . . . . . . |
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
        assert_eq!(found, []);
    }

    /// The technique as it is defined. The blocks and the pairs: walk the
    /// positions from the start; at `p`, if the slot between `p + 1` and
    /// `p + 2` carries `=` and the four cells from `p` on exist and are
    /// empty, take the block and go on at `p + 4`; otherwise, if the slot
    /// between `p` and `p + 1` carries `x` between two empty cells, take
    /// the pair and go on at `p + 2`; otherwise go on at `p + 1`. If the
    /// placed A, twice the blocks and the pairs together are `h`, there is
    /// a block and an empty cell lies outside of them all, every such cell
    /// is B. A is rock first.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut blocks = Vec::new();
        let mut pairs = Vec::new();
        let mut covered = vec![false; sketch.len()];
        let mut at = 0;
        while at < sketch.len() {
            let is_block = at + 3 < sketch.len()
                && sketch.signs[at + 1] == Some(Sign::Same)
                && (at..at + 4).all(|pos| sketch.cells[pos].is_none());
            let is_pair = at + 1 < sketch.len() && sketch.is_empty_pair(at, Sign::Differ);
            let taken = if is_block {
                blocks.push(at + 1);
                4
            } else if is_pair {
                pairs.push(at);
                2
            } else {
                at += 1;
                continue;
            };
            covered[at..at + taken].fill(true);
            at += taken;
        }
        let outside: Vec<usize> = sketch
            .empty()
            .into_iter()
            .filter(|&pos| !covered[pos])
            .collect();

        let mut found = Vec::new();
        for (a, b) in TWO_HANDS {
            let holding = sketch.cells_at(&sketch.holding(a));
            let count = holding.len() + 2 * blocks.len() + pairs.len();
            if count != sketch.quota() || blocks.is_empty() || outside.is_empty() {
                continue;
            }
            found.push(Expected {
                step: Step {
                    technique: Technique::BalancedBlock,
                    actions: outside.iter().map(|&pos| sketch.place(pos, b)).collect(),
                    reason: Reason::BalancedBlock {
                        line: sketch.line,
                        blocks: blocks.iter().map(|&slot| sketch.edge(slot)).collect(),
                        pairs: pairs.iter().map(|&slot| sketch.edge(slot)).collect(),
                        hand: a,
                        cells: holding.clone(),
                    },
                },
                premises: holding,
            });
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::BalancedBlock, definition);
    }
}
