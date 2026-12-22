//! Boards that show one rule of the table each: what a kind of exclusion
//! asks for, where it just fails, and which of several derivations is kept.
//! The comparison with the whole definition is in the tests of
//! `logic::verify`.

use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};

use super::*;
use crate::logic::Marks;
use crate::logic::three::testing::{cell, down, linked, quota, right, state};
use crate::testing::{Lcg, scattered};

/// The exclusion table of a board.
struct Drawn {
    state: State,
    table: Table,
}

/// The table of the board that `text` draws, with the hands of `marked`
/// ruled out by earlier steps.
fn table(text: &str, marked: &[(Cell, Hand)]) -> Drawn {
    let state = state(text, marked);
    let mut table = Table::default();
    table.raise(&state, Level::Full);
    Drawn { state, table }
}

impl Drawn {
    /// The certificate against `hand` in the cell, if it is excluded there.
    fn why(&self, row: u8, col: u8, hand: Hand) -> Option<Exclusion> {
        let cell = cell(row, col);
        self.table.reach(cell, hand)?;
        Some(self.table.entry(&self.state, cell, hand).why)
    }

    /// The hands that are excluded in the cell at `level`.
    fn excluded(&self, row: u8, col: u8, level: Level) -> Vec<Hand> {
        let sets = self.table.excluded(level);
        Hand::ALL
            .into_iter()
            .filter(|hand| sets[hand.index()].contains(cell(row, col)))
            .collect()
    }

    /// Every excluded hand of every cell.
    fn all(&self) -> Vec<(Cell, Hand)> {
        let sets = self.table.excluded(Level::Full);
        let of_hand = |hand: Hand| sets[hand.index()].iter().map(move |cell| (cell, hand));
        Hand::ALL.into_iter().flat_map(of_hand).collect()
    }
}

#[test]
fn a_board_without_a_clue_excludes_nothing() {
    let drawn = table(
        "+-------------+
         | . . .=. . . |
         |     v       |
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
        &[],
    );
    assert_eq!(drawn.all(), []);
}

#[test]
fn a_mark_comes_before_a_quota_and_the_row_before_the_column() {
    let text = "+-------------+
         | . . . R . R |
         |             |
         | R . . . . . |
         |             |
         | . . . . . . |
         |             |
         | R . . . P . |
         |             |
         | . . . . . . |
         |             |
         | . . P . . . |
         +-------------+";
    let drawn = table(text, &[]);
    // Both lines of the first cell are full of rock.
    assert_eq!(drawn.why(0, 0, R), Some(quota(Line::Row(0), &[3, 5])));
    assert_eq!(drawn.why(2, 0, R), Some(quota(Line::Col(0), &[1, 3])));
    // One paper in a line does not fill its quota of two.
    assert_eq!(drawn.why(3, 2, P), None);
    let row_and_column: usize = 4 + 4 - 1;
    assert_eq!(drawn.all().len(), row_and_column);

    let marked = [(cell(0, 0), R), (cell(3, 0), P), (cell(5, 5), S)];
    let drawn = table(text, &marked);
    assert_eq!(drawn.why(0, 0, R), Some(Exclusion::Noted));
    assert_eq!(drawn.why(5, 5, S), Some(Exclusion::Noted));
    // The mark on a placed cell says nothing.
    assert_eq!(drawn.why(3, 0, P), None);
    assert_eq!(drawn.all().len(), row_and_column + 1);
}

#[test]
fn a_hand_too_many_is_a_full_quota_with_all_its_cells() {
    let drawn = table(
        "+-------------+
         | . R . R . R |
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
        &[],
    );
    assert_eq!(drawn.why(0, 2, R), Some(quota(Line::Row(0), &[1, 3, 5])));
}

#[test]
fn a_triple_takes_the_first_two_cells_of_the_row_and_then_of_the_column() {
    // Three of a hand fill a line of nine, so two leave it open.
    let drawn = table(
        "+-------------------+
         | . P P . . . . R R |
         |                   |
         | . . S . S . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . S S . . S . S . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | R . . . . . . . . |
         |                   |
         | R R . R . . . . P |
         |                   |
         | . R . . . . . . . |
         |                   |
         | . R . . . . . . . |
         +-------------------+",
        &[],
    );
    let triple = |cells| Some(Exclusion::Triple { cells });
    // The cell behind the two, between them and before them, and the two
    // ends of a line.
    assert_eq!(drawn.why(0, 0, P), triple([cell(0, 1), cell(0, 2)]));
    assert_eq!(drawn.why(0, 3, P), triple([cell(0, 1), cell(0, 2)]));
    assert_eq!(drawn.why(0, 6, R), triple([cell(0, 7), cell(0, 8)]));
    assert_eq!(drawn.why(1, 3, S), triple([cell(1, 2), cell(1, 4)]));
    assert_eq!(drawn.why(4, 0, R), triple([cell(5, 0), cell(6, 0)]));
    // Another cell has to lie between the two or none.
    assert_eq!(drawn.why(1, 5, S), None);
    assert_eq!(drawn.why(0, 4, P), None);
    // A full quota comes before a triple.
    assert_eq!(drawn.why(6, 2, R), Some(quota(Line::Row(6), &[0, 1, 3])));
    assert_eq!(drawn.why(5, 1, R), Some(quota(Line::Col(1), &[6, 7, 8])));

    let drawn = table(
        "+-------------------------+
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . P . . . . . . . |
         |                         |
         | . . . . P . . . . . . . |
         |                         |
         | . . S S . S . . . . . . |
         |                         |
         | . . . . P . . . . . . . |
         |                         |
         | . . . . R . . . . . . . |
         |                         |
         | . . . . . P P . . . . . |
         |                         |
         | . . . . P . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         +-------------------------+",
        &[],
    );
    // Before and behind the cell is a scissors, and two are before it.
    assert_eq!(drawn.why(4, 4, S), triple([cell(4, 2), cell(4, 3)]));
    // The paper of the column fills its quota of four.
    assert_eq!(drawn.why(7, 4, P), Some(quota(Line::Col(4), &[2, 3, 5, 8])));
    assert_eq!(drawn.why(7, 7, P), triple([cell(7, 5), cell(7, 6)]));
}

#[test]
fn a_differ_excludes_the_hand_of_its_placed_end_and_is_no_link() {
    let drawn = table(
        "+-------------+
         | . . PxRx. . |
         |       x     |
         | . . . .xR . |
         |       v     |
         | . . . . . . |
         |             |
         | . . . . . . |
         |     x       |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
        &[(cell(4, 2), P)],
    );
    let differ = |edge| Some(Exclusion::Differ { edge });
    assert_eq!(drawn.why(0, 4, R), differ(right(0, 3)));
    // The neighbour on the right comes before the one above.
    assert_eq!(drawn.why(1, 3, R), differ(right(1, 3)));
    // The `v` carries it one cell further, and the `x` with two empty ends
    // does not.
    let through = linked(down(1, 3), cell(1, 3), R, differ(right(1, 3)).unwrap());
    assert_eq!(drawn.why(2, 3, S), Some(through));
    assert_eq!(drawn.excluded(3, 2, Level::Full), []);
    assert_eq!(drawn.excluded(4, 2, Level::Full), [P]);
    assert_eq!(drawn.all().len(), 4);
}

#[test]
fn a_link_with_a_placed_end_excludes_nothing() {
    let drawn = table(
        "+-------------+
         | . .=R . . . |
         |             |
         | . . . . . . |
         |             |
         | . . .<P . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
        &[],
    );
    assert_eq!(drawn.all(), []);
}

#[test]
fn a_pair_lacks_room_in_the_line_of_its_sign_only() {
    // The first round has something to find also where the round before it
    // found nothing: no line is full here.
    let drawn = table(
        "+-------------+
         | R . . . . . |
         |             |
         | . . .=. . S |
         |             |
         | . P . . . . |
         |             |
         | . . . . . . |
         |   =         |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
        &[],
    );
    assert_eq!(drawn.excluded(1, 2, Level::Direct), []);
    let short = |edge: Edge, cap: Cell| {
        Some(Exclusion::PairQuota {
            edge,
            line: edge.line(),
            cells: vec![cap],
        })
    };
    // Row 2 can take one scissors more, and column 2 one paper.
    assert_eq!(drawn.why(1, 2, S), short(right(1, 2), cell(1, 5)));
    assert_eq!(drawn.why(1, 3, S), short(right(1, 2), cell(1, 5)));
    assert_eq!(drawn.why(3, 1, P), short(down(3, 1), cell(2, 1)));
    assert_eq!(drawn.why(4, 1, P), short(down(3, 1), cell(2, 1)));
    // Nothing else: the rows of the vertical pair and the columns of the
    // horizontal one do not count.
    assert_eq!(drawn.all().len(), 4);
}

#[test]
fn a_pair_is_capped_by_the_cell_next_to_it() {
    let drawn = table(
        "+-------------------+
         | R .=. R . . . . . |
         |                   |
         | . . . . . . .=. P |
         |                   |
         | . S . .=. . . . . |
         |                   |
         | P . . . . . . . . |
         | =                 |
         | . . . . . . . . . |
         |                   |
         | R . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         +-------------------+",
        &[],
    );
    let capped = |edge, cap| Some(Exclusion::PairCapped { edge, cap });
    // Caps on both sides, of which the one before the pair is kept: the
    // row has room for one more rock, and then the count comes first.
    let short = Some(Exclusion::PairQuota {
        edge: right(0, 1),
        line: Line::Row(0),
        cells: vec![cell(0, 0), cell(0, 3)],
    });
    assert_eq!(drawn.why(0, 1, R), short);
    // A cap behind the pair, at the end of the row.
    assert_eq!(drawn.why(1, 6, P), capped(right(1, 6), cell(1, 8)));
    assert_eq!(drawn.why(1, 7, P), capped(right(1, 6), cell(1, 8)));
    // One cell further away is no cap.
    assert_eq!(drawn.why(2, 3, S), None);
    // The `=` under the paper has a placed end, so it makes no pair.
    assert_eq!(drawn.why(4, 0, R), None);

    // With room for two more, the cap before the pair is kept of two.
    let drawn = table(
        "+-------------------------+
         | . S .=. S . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         |                         |
         | . . . . . . . . . . . . |
         +-------------------------+",
        &[],
    );
    assert_eq!(drawn.why(0, 2, S), capped(right(0, 2), cell(0, 1)));
    assert_eq!(drawn.why(0, 3, S), capped(right(0, 2), cell(0, 1)));
    assert_eq!(drawn.all().len(), 2);
}

#[test]
fn every_neighbour_is_asked_for_room_before_one_is_asked_for_a_cap() {
    // The cell in the middle of the first row makes a pair to the right,
    // which has a cap, and one downwards, whose column lacks one rock.
    let drawn = table(
        "+-------------------+
         | . . . R .=. . . . |
         |         =         |
         | . . . . . . . . . |
         |         ^         |
         | . . . . . . . . . |
         |                   |
         | . . . . R . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . R . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         |                   |
         | . . . . . . . . . |
         +-------------------+",
        &[],
    );
    let short = Exclusion::PairQuota {
        edge: down(0, 4),
        line: Line::Col(4),
        cells: vec![cell(3, 4), cell(5, 4)],
    };
    let capped = Exclusion::PairCapped {
        edge: right(0, 4),
        cap: cell(0, 3),
    };
    assert_eq!(drawn.why(0, 4, R), Some(short.clone()));
    assert_eq!(drawn.why(0, 5, R), Some(capped));
    assert_eq!(drawn.why(1, 4, R), Some(short.clone()));
    // The `^` says that the lower cell wins, so paper there would ask for
    // rock in the upper one. That is two looks away: the sign and the pair.
    let through = linked(down(1, 4), cell(1, 4), R, short);
    assert_eq!(drawn.why(2, 4, P), Some(through.clone()));
    assert_eq!(through.reach(), 2);
    assert_eq!(drawn.excluded(2, 4, Level::Near), []);
    assert_eq!(drawn.excluded(2, 4, Level::Full), [P]);
}

#[test]
fn a_link_passes_an_exclusion_on_as_the_sign_turns_the_hand() {
    // Row 3 is full of rock, and each of its empty cells has another sign
    // to the cells above and below it.
    let drawn = table(
        "+-------------+
         | . . . . . . |
         |             |
         | . . . . . . |
         |     = v ^ x |
         | R R . . . . |
         |     = v ^ x |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
        &[],
    );
    let full = quota(Line::Row(2), &[0, 1]);
    // `=`: the same hand. `v`, the upper cell wins: paper above rock, rock
    // above scissors. `^`, the lower cell wins: scissors above rock, rock
    // above paper.
    let beside = |col, edge| Some(linked(edge, cell(2, col), R, full.clone()));
    assert_eq!(drawn.why(1, 2, R), beside(2, down(1, 2)));
    assert_eq!(drawn.why(1, 3, P), beside(3, down(1, 3)));
    assert_eq!(drawn.why(1, 4, S), beside(4, down(1, 4)));
    assert_eq!(drawn.why(3, 2, R), beside(2, down(2, 2)));
    assert_eq!(drawn.why(3, 3, S), beside(3, down(2, 3)));
    assert_eq!(drawn.why(3, 4, P), beside(4, down(2, 4)));
    // One hand each, and none at the `x`.
    assert_eq!(drawn.all().len(), 4 + 6);
}

#[test]
fn the_shortest_way_is_kept_and_of_equal_ones_the_first_neighbour() {
    // The first cell of row 1 is tied to the row below, which is full of
    // rock, over the cell to the right (three signs) and directly.
    let drawn = table(
        "+-------------+
         | .=.=. . . . |
         | = = =       |
         | . . . . R R |
         |     =       |
         | . . . . . . |
         | =   =       |
         | . . . . . . |
         | = = =       |
         | .=.=. . . . |
         |             |
         | . . . . . . |
         +-------------+",
        &[],
    );
    let full = quota(Line::Row(1), &[4, 5]);
    let below = |col| linked(down(0, col), cell(1, col), R, full.clone());
    for col in 0..3 {
        assert_eq!(drawn.why(0, col, R), Some(below(col)));
    }
    // The first cell of row 5 has a way of four signs over the cells to the
    // right and none that is shorter.
    let third = linked(down(1, 2), cell(1, 2), R, full.clone());
    let fourth = linked(down(2, 2), cell(2, 2), R, third.clone());
    let fifth = linked(down(3, 2), cell(3, 2), R, fourth.clone());
    assert_eq!(drawn.why(2, 2, R), Some(third));
    assert_eq!(drawn.why(3, 2, R), Some(fourth));
    assert_eq!(drawn.why(4, 2, R), Some(fifth.clone()));
    let second = linked(right(4, 1), cell(4, 2), R, fifth);
    assert_eq!(drawn.why(4, 1, R), Some(second.clone()));
    let first = linked(right(4, 0), cell(4, 1), R, second.clone());
    assert_eq!(drawn.why(4, 0, R), Some(first.clone()));
    assert_eq!(first.reach(), 5);
    // Going up again the way gets longer still.
    let up = linked(down(3, 1), cell(4, 1), R, second);
    assert_eq!(drawn.why(3, 1, R), Some(up));
    let up = linked(down(3, 0), cell(4, 0), R, first);
    assert_eq!(drawn.why(3, 0, R), Some(up.clone()));
    let up = linked(down(2, 0), cell(3, 0), R, up);
    assert_eq!(drawn.why(2, 0, R), Some(up.clone()));
    assert_eq!(up.reach(), 7);

    // Two neighbours of the same reach: the left one comes first.
    let drawn = table(
        "+-------------+
         | . . . . . . |
         |             |
         | P . . . . . |
         |             |
         | . .=.=. . . |
         |             |
         | P . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
        &[(cell(2, 1), P), (cell(2, 3), P)],
    );
    let left = linked(right(2, 1), cell(2, 1), P, Exclusion::Noted);
    assert_eq!(drawn.why(2, 2, P), Some(left));
}

#[test]
fn a_level_counts_the_exclusions_up_to_its_reach() {
    let drawn = table(
        "+-------------+
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | .=.=.=. S S |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         |             |
         | . . . . . . |
         +-------------+",
        &[(cell(2, 0), R), (cell(2, 3), P)],
    );
    // The row is full of scissors. The two marks come one cell further with
    // every level, and with the last one all the way.
    let direct = [vec![R, S], vec![S], vec![S], vec![P, S]];
    let near = [vec![R, S], vec![R, S], vec![P, S], vec![P, S]];
    let full = vec![vec![R, P, S]; 4];
    for col in 0..4 {
        let at = usize::from(col);
        assert_eq!(drawn.excluded(2, col, Level::Direct), direct[at]);
        assert_eq!(drawn.excluded(2, col, Level::Near), near[at]);
        assert_eq!(drawn.excluded(2, col, Level::Full), full[at]);
    }
    assert_eq!(drawn.table.reach(cell(2, 3), R), Some(3));
    assert_eq!(Level::Full.below(), Some(Level::Near));
    assert_eq!(Level::Near.below(), Some(Level::Direct));
    assert_eq!(Level::Direct.below(), None);
}

#[test]
fn a_certificate_names_the_placed_cells_that_it_rests_on() {
    /// The cells that `why`, a certificate against a hand in `cell`, names.
    fn told(cell: Cell, why: &Exclusion) -> Vec<Cell> {
        match why {
            Exclusion::Noted => vec![],
            Exclusion::Quota { cells, .. } | Exclusion::PairQuota { cells, .. } => cells.clone(),
            Exclusion::Triple { cells } => cells.to_vec(),
            Exclusion::Differ { edge } => vec![across(*edge, cell)],
            Exclusion::PairCapped { cap, .. } => vec![*cap],
            Exclusion::Linked { via, why, .. } => told(*via, why),
        }
    }
    let mut rng = Lcg(7);
    let mut kinds = [0; 7];
    for n in [6, 9, 12] {
        for board in 0..60 {
            let puzzle = scattered(&mut rng, n, 25, 50);
            let mut marks = Marks::new(n);
            for cell in Cell::all(n) {
                if board % 2 == 0 && rng.chance(10) {
                    marks.insert(cell, Hand::ALL[rng.below(3)]);
                }
            }
            let state = State::new(&puzzle, puzzle.givens(), &marks);
            let mut table = Table::default();
            table.raise(&state, Level::Full);
            for hand in Hand::ALL {
                for cell in table.excluded(Level::Full)[hand.index()].iter() {
                    let why = table.entry(&state, cell, hand).why;
                    let mut cells = told(cell, &why);
                    cells.sort();
                    let named = table.named(&state, cell, hand);
                    assert!(named.iter().eq(cells), "{why:?}");
                    let kind = match why {
                        Exclusion::Noted => 0,
                        Exclusion::Quota { .. } => 1,
                        Exclusion::Triple { .. } => 2,
                        Exclusion::Differ { .. } => 3,
                        Exclusion::PairQuota { .. } => 4,
                        Exclusion::PairCapped { .. } => 5,
                        Exclusion::Linked { .. } => 6,
                    };
                    kinds[kind] += 1;
                }
            }
        }
    }
    assert!(kinds.iter().all(|&count| count > 20), "{kinds:?}");
}

#[test]
fn a_line_has_as_many_places_for_a_hand_as_cells_that_hold_or_can_take_it() {
    let mut rng = Lcg(8);
    let (mut tight, mut short) = (0, 0);
    for n in [6, 9, 12] {
        for _ in 0..60 {
            let puzzle = scattered(&mut rng, n, 30, 40);
            let state = State::new(&puzzle, puzzle.givens(), &Marks::new(n));
            let mut table = Table::default();
            table.raise(&state, Level::Full);
            for level in [Level::Direct, Level::Near, Level::Full] {
                let places = table.places(&state, level);
                for line in Line::all(n) {
                    for hand in Hand::ALL {
                        let excluded = table.excluded(level)[hand.index()];
                        let free = state.empty().without(excluded).line(line).count_ones();
                        let need = u32::from(state.need(line, hand));
                        let context = format!("{hand} in {line:?} at {level:?}\n{puzzle}");
                        let is_tight = need > 0 && free == need;
                        assert_eq!(
                            places.tight[hand.index()].contains(line),
                            is_tight,
                            "{context}"
                        );
                        let is_short = free < need;
                        assert_eq!(
                            places.short[hand.index()].contains(line),
                            is_short,
                            "{context}"
                        );
                        tight += usize::from(is_tight);
                        short += usize::from(is_short);
                    }
                }
                // The second answer is the first one.
                assert_eq!(table.places(&state, level), places);
            }
        }
    }
    assert!(tight > 400 && short > 400, "{tight} {short}");
}
