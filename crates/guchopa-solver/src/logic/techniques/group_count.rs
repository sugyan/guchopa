//! The technique `group-count`: groups of empty cells that each hold a hand
//! at least once fill the quota of the hand together with the cells that
//! hold it.

use std::ops::ControlFlow;

use guchopa_core::Hand;

use super::{Instance, Kind, Visit, bits, cells, edges, placing};
use crate::logic::state::{LineView, TWO_HANDS, other};
use crate::logic::step::{CappedPair, Reason};

/// The groups of a line for one hand: disjoint sets of empty cells that
/// each hold the hand at least once. Every field is the set of the first
/// positions of the groups of one kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Groups {
    /// The pairs that `x` joins.
    crossed: u16,
    /// The pairs without `x` whose cap, a cell with the other hand, is the
    /// cell before them.
    capped_before: u16,
    /// The pairs without `x` whose cap is the cell behind them.
    capped_behind: u16,
    /// The triples: three empty cells in a row.
    triples: u16,
}

impl Groups {
    /// The groups of `view` for the hand whose other hand is `b`, built by
    /// two walks over the positions from the first to the last.
    ///
    /// The first walk takes pairs of neighbouring empty cells: where it
    /// stands on the first of two that `x` joins, or else that follow a
    /// cell with `b`, or else that a cell with `b` follows, it takes the
    /// two and goes on behind them; anywhere else it goes on by one cell.
    /// The second walk takes triples in the same way from the empty cells
    /// that are in no pair.
    fn walk(view: &LineView, b: Hand) -> Groups {
        let empty = view.empty();
        let held = view.held(b);
        // The first cells of two empty neighbours, by what makes a pair of
        // them: each such cell is in one of the three sets at most.
        let open = empty & (empty >> 1);
        let crossed = open & view.differ();
        let capped_before = open & !crossed & (held << 1);
        let capped_behind = open & !crossed & !capped_before & (held >> 2);
        let pairs = greedy(crossed | capped_before | capped_behind, 2);
        let free = empty & !(pairs | pairs << 1);
        Groups {
            crossed: pairs & crossed,
            capped_before: pairs & capped_before,
            capped_behind: pairs & capped_behind,
            triples: greedy(free & (free >> 1) & (free >> 2), 3),
        }
    }

    /// The first positions of the capped pairs.
    fn capped(self) -> u16 {
        self.capped_before | self.capped_behind
    }

    /// The number of groups.
    fn len(self) -> u32 {
        (self.crossed | self.capped()).count_ones() + self.triples.count_ones()
    }

    /// The positions of the cells of the groups.
    fn cells(self) -> u16 {
        let pairs = self.crossed | self.capped();
        let triples = self.triples;
        pairs | pairs << 1 | triples | triples << 1 | triples << 2
    }

    /// The positions of the caps.
    fn caps(self) -> u16 {
        self.capped_before >> 1 | self.capped_behind << 2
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

/// Visits the hands, rock first, whose groups in the line of `view` fill
/// the quota of the hand together with the cells that hold it, while at
/// least one group is a capped pair or a triple and some empty cell lies
/// outside the groups. Every such cell takes the other hand.
///
/// The step relies on the cells that hold the hand and on the caps.
pub(super) fn scan(view: &LineView, visit: Visit<'_>) -> ControlFlow<()> {
    for (a, b) in TWO_HANDS {
        let groups = Groups::walk(view, b);
        let outside = view.empty() & !groups.cells();
        let counted = view.count(a) + groups.len() == view.quota();
        if counted && groups.capped() | groups.triples != 0 && outside != 0 {
            let premises = view.held(a) | groups.caps();
            let filled = placing(b, outside);
            visit(&Instance::new(view, a, Kind::GroupCount, filled, premises))?;
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance for `hand`.
pub(super) fn reason(view: &LineView, hand: Hand) -> Reason {
    let line = view.line();
    let groups = Groups::walk(view, other(hand));
    let capped = bits(groups.capped()).map(|pos| {
        let cap = if groups.capped_before >> pos & 1 != 0 {
            pos - 1
        } else {
            pos + 2
        };
        CappedPair {
            cells: [line.cell(pos), line.cell(pos + 1)],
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
        steps,
    };

    /// The capped pair of a row that starts in the column `col`, with its
    /// cap in the column `cap`.
    fn capped(row: u8, col: u8, cap: u8) -> CappedPair {
        CappedPair {
            cells: [cell(row, col), cell(row, col + 1)],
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

    /// The step for paper in the row `row` of a board of eight cells: the
    /// columns that hold paper, the columns of the `x` signs, the capped
    /// pairs, and the columns that take rock.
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
            | P .x. P .x. . R |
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
        // The first row is one for `cross-pair-count`. In the fourth the
        // two pairs beside the rock are all that is empty. In the seventh
        // a pair lies between two rocks, which is one group for paper
        // where two are missing, and none for rock; the last two cells
        // follow a paper, which is one group for rock.
        assert_eq!(found, []);
    }

    /// The groups of the line of `sketch` for the hand whose other hand is
    /// `b`, as the two walks build them: the first positions of the pairs
    /// of `x`, the first positions of the capped pairs with the positions
    /// of their caps, and the first positions of the triples.
    fn walks(sketch: &Sketch, b: Hand) -> (Vec<usize>, Vec<(usize, usize)>, Vec<usize>) {
        let n = sketch.len();
        let is_empty = |pos: usize| pos < n && sketch.cells[pos].is_none();
        let holds_b = |pos: usize| pos < n && sketch.cells[pos] == Some(b);
        let (mut crossed, mut capped, mut triples) = (Vec::new(), Vec::new(), Vec::new());
        let mut paired = vec![false; n];
        let mut pos = 0;
        while pos < n {
            if !(is_empty(pos) && is_empty(pos + 1)) {
                pos += 1;
                continue;
            }
            if sketch.signs[pos] == Some(Sign::Differ) {
                crossed.push(pos);
            } else if pos > 0 && holds_b(pos - 1) {
                capped.push((pos, pos - 1));
            } else if holds_b(pos + 2) {
                capped.push((pos, pos + 2));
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
                triples.push(pos);
                pos += 3;
            } else {
                pos += 1;
            }
        }
        (crossed, capped, triples)
    }

    /// The technique as it is defined: the groups of the two walks and the
    /// cells that hold A add up to the quota, at least one group is a
    /// capped pair or a triple, and some empty cell lies outside the
    /// groups. Every such cell is B. A is rock first. The step relies on
    /// the cells that hold A and on the caps.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut found = Vec::new();
        for (a, b) in TWO_HANDS {
            let holding = sketch.holding(a);
            let (crossed, capped, triples) = walks(sketch, b);
            let groups = crossed.len() + capped.len() + triples.len();
            if holding.len() + groups != sketch.quota() || capped.len() + triples.len() == 0 {
                continue;
            }
            let mut covered = vec![false; sketch.len()];
            let pairs = crossed.iter().chain(capped.iter().map(|(pos, _)| pos));
            for &pos in pairs {
                covered[pos..pos + 2].fill(true);
            }
            for &pos in &triples {
                covered[pos..pos + 3].fill(true);
            }
            let outside: Vec<usize> = sketch
                .empty()
                .into_iter()
                .filter(|&pos| !covered[pos])
                .collect();
            if outside.is_empty() {
                continue;
            }
            let mut premises = holding.clone();
            premises.extend(capped.iter().map(|&(_, cap)| cap));
            premises.sort_unstable();
            premises.dedup();
            found.push(Expected {
                step: Step {
                    technique: Technique::GroupCount,
                    actions: outside.iter().map(|&pos| sketch.place(pos, b)).collect(),
                    reason: Reason::GroupCount {
                        line: sketch.line,
                        hand: a,
                        cells: sketch.cells_at(&holding),
                        pairs: crossed.iter().map(|&pos| sketch.edge(pos)).collect(),
                        capped: capped
                            .iter()
                            .map(|&(pos, cap)| CappedPair {
                                cells: [sketch.cell(pos), sketch.cell(pos + 1)],
                                cap: sketch.cell(cap),
                            })
                            .collect(),
                        triples: triples
                            .iter()
                            .map(|&pos| [pos, pos + 1, pos + 2].map(|at| sketch.cell(at)))
                            .collect(),
                    },
                },
                premises: sketch.cells_at(&premises),
            });
        }
        found
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::GroupCount, definition);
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
