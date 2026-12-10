//! Rule checking: the definite rule breaks on a board.

use std::fmt;

use crate::geom::{Edge, Ends, Line};
use crate::grid::Grid;
use crate::hand::Hand;
use crate::puzzle::Puzzle;
use crate::rules::Rules;

/// A definite break of a rule among the filled cells of a board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)
)]
pub enum Violation {
    /// Three consecutive cells of a line hold the same hand.
    Triple {
        /// The line of the three cells.
        line: Line,
        /// The position of the first of the three cells in the line.
        start: u8,
        /// The hand in the three cells.
        hand: Hand,
    },
    /// A line holds a hand more often than the quota allows.
    Quota {
        /// The line that holds too many.
        line: Line,
        /// The hand that occurs too often.
        hand: Hand,
        /// How often the hand occurs in the line.
        count: u8,
    },
    /// Both cells of a signed edge are filled and their hands break the
    /// sign.
    Sign {
        /// The edge whose sign is broken.
        edge: Edge,
    },
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // People count rows, columns and positions from 1.
        match *self {
            Violation::Triple { line, start, hand } => {
                let (name, number, crossing) = describe(line);
                let from = usize::from(start) + 1;
                let to = from + 2;
                write!(
                    f,
                    "{hand} three times in a row in {name} {number}, \
                     from {crossing} {from} to {crossing} {to}"
                )
            }
            Violation::Quota { line, hand, count } => {
                let (name, number, _) = describe(line);
                write!(
                    f,
                    "{hand} {count} times in {name} {number}, more than the quota allows"
                )
            }
            Violation::Sign { edge } => {
                write!(f, "the hands at {} break the sign between them", Ends(edge))
            }
        }
    }
}

/// The name of the kind of `line`, its number as a person counts it, and the
/// name of the kind of line that crosses it.
fn describe(line: Line) -> (&'static str, usize, &'static str) {
    match line {
        Line::Row(row) => ("row", usize::from(row) + 1, "column"),
        Line::Col(col) => ("column", usize::from(col) + 1, "row"),
    }
}

/// Lists the definite rule breaks of `cells` on the board of `puzzle`.
///
/// Only filled cells count, and an empty cell never breaks a rule. An empty
/// list therefore means that nothing is wrong so far, not that the board can
/// still be completed. On a full board it means that every rule holds.
///
/// The list has a fixed order:
///
/// 1. every [`Violation::Triple`], by line in the order of [`Line::all`] and
///    then by start position; a run of four equal hands holds two triples;
/// 2. every [`Violation::Quota`], by line in the same order and then by the
///    index of the hand; a hand that is not in play has a quota of zero;
/// 3. every [`Violation::Sign`], in the order of [`Edge::all`].
///
/// The givens of the puzzle are not compared with `cells`; [`is_solved`]
/// does that.
///
/// # Panics
///
/// Panics if `cells` and the puzzle differ in size.
pub fn violations(puzzle: &Puzzle, cells: &Grid) -> Vec<Violation> {
    assert_eq!(
        cells.size(),
        puzzle.size(),
        "the grid and the puzzle differ in size"
    );
    let rules = puzzle.rules();
    let mut found = Vec::new();
    line_violations(rules, cells, &mut found);
    for (edge, sign) in puzzle.signs().placed() {
        let ends = (cells.get(edge.first()), cells.get(edge.second()));
        if let (Some(first), Some(second)) = ends {
            if !sign.allows(first, second, rules.hands) {
                found.push(Violation::Sign { edge });
            }
        }
    }
    found
}

/// Whether `cells` is a solution of `puzzle`: a board of the same size on
/// which every cell is filled, every given of the puzzle is kept and no rule
/// is broken.
///
/// This is the test for a board that a player has filled in. A board that
/// is known to keep the rules has its own type, [`Solution`](crate::Solution).
pub fn is_solved(puzzle: &Puzzle, cells: &Grid) -> bool {
    cells.size() == puzzle.size()
        && cells.is_full()
        && puzzle
            .givens()
            .filled()
            .all(|(cell, hand)| cells.get(cell) == Some(hand))
        && violations(puzzle, cells).is_empty()
}

/// Appends the breaks of the two rules about lines to `found`: first every
/// triple, then every quota that is exceeded, each in the order that
/// [`violations`] documents.
pub(crate) fn line_violations(rules: Rules, cells: &Grid, found: &mut Vec<Violation>) {
    let n = cells.size();
    for line in Line::all(n) {
        // The contents of the two cells before the current position.
        let mut older = None;
        let mut newer = None;
        for (pos, current) in (0..n).zip(cells.line(line)) {
            if let Some(hand) = current {
                if older == current && newer == current {
                    let start = pos - 2;
                    found.push(Violation::Triple { line, start, hand });
                }
            }
            older = newer;
            newer = current;
        }
    }
    for line in Line::all(n) {
        let mut counts = [0u8; Hand::ALL.len()];
        for hand in cells.line(line).flatten() {
            counts[hand.index()] += 1;
        }
        for hand in Hand::ALL {
            let quota = if rules.hands.contains(hand) {
                rules.quota(n)
            } else {
                0
            };
            let count = counts[hand.index()];
            if count > quota {
                found.push(Violation::Quota { line, hand, count });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{Cell, Dir};
    use crate::grid::Signs;
    use crate::hand::Hands;
    use crate::sign::Sign;
    use crate::testing::{grid, stripes};
    use Hand::{Paper as P, Rock as R, Scissors as S};

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    fn right(row: u8, col: u8) -> Edge {
        Edge::new(Cell::new(row, col), Dir::Right)
    }

    fn down(row: u8, col: u8) -> Edge {
        Edge::new(Cell::new(row, col), Dir::Down)
    }

    /// A puzzle without givens that carries the listed signs.
    fn puzzle(rules: Rules, n: u8, signs: &[(Edge, Sign)]) -> Puzzle {
        let mut puzzle = Puzzle::new(rules, Grid::new(n), Signs::new(n)).unwrap();
        for &(edge, sign) in signs {
            puzzle.set_sign(edge, Some(sign)).unwrap();
        }
        puzzle
    }

    /// The violations of `rows` on a board without signs.
    fn check(rules: Rules, rows: &[&str]) -> Vec<Violation> {
        let cells = grid(rows);
        violations(&puzzle(rules, cells.size(), &[]), &cells)
    }

    /// The board of size `n` whose first row holds the digits of `code` in
    /// base `k`, the number of hands, as hand indices; the other rows are
    /// empty.
    fn first_row(rules: Rules, n: u8, mut code: usize) -> Grid {
        let k = rules.hands.count();
        let mut cells = Grid::new(n);
        for col in 0..n {
            cells.set(Cell::new(0, col), Hand::from_index(code % k));
            code /= k;
        }
        cells
    }

    /// The number of ways to fill one line of a board of size `n` without
    /// breaking a rule.
    fn count_lines(rules: Rules, n: u8) -> usize {
        let empty = puzzle(rules, n, &[]);
        let fillings = rules.hands.count().pow(u32::from(n));
        (0..fillings)
            .filter(|&code| violations(&empty, &first_row(rules, n, code)).is_empty())
            .count()
    }

    #[test]
    fn an_empty_board_breaks_nothing() {
        for (rules, n) in [(TWO, 4), (TWO, 16), (THREE, 6), (THREE, 12)] {
            let empty = puzzle(rules, n, &[]);
            assert_eq!(violations(&empty, &Grid::new(n)), []);
            assert!(!is_solved(&empty, &Grid::new(n)));
        }
    }

    #[test]
    fn striped_boards_keep_every_rule() {
        for rules in [TWO, THREE] {
            for &n in rules.sizes() {
                let empty = puzzle(rules, n, &[]);
                let cells = stripes(rules, n);
                assert_eq!(violations(&empty, &cells), [], "{rules:?}, size {n}");
                assert!(is_solved(&empty, &cells));
            }
        }
    }

    #[test]
    fn three_equal_hands_in_a_row() {
        let rows = ["PPP...", "......", "......", "......", "......", "......"];
        let triple = Violation::Triple {
            line: Line::Row(0),
            start: 0,
            hand: P,
        };
        assert_eq!(check(TWO, &rows), [triple]);

        let rows = ["......", "......", "....R.", "....R.", "....R.", "......"];
        let triple = Violation::Triple {
            line: Line::Col(4),
            start: 2,
            hand: R,
        };
        assert_eq!(check(TWO, &rows), [triple]);

        let rows = ["......", "...RRR", "......", "......", "......", "......"];
        let triple = Violation::Triple {
            line: Line::Row(1),
            start: 3,
            hand: R,
        };
        assert_eq!(check(TWO, &rows), [triple]);
    }

    #[test]
    fn a_run_of_four_holds_two_triples() {
        let rows = [
            "........", "........", "..RRRR..", "........", "........", "........", "........",
            "........",
        ];
        let triples = [2, 3].map(|start| Violation::Triple {
            line: Line::Row(2),
            start,
            hand: R,
        });
        assert_eq!(check(TWO, &rows), triples);
    }

    #[test]
    fn gaps_and_other_hands_interrupt_a_run() {
        let rows = ["RR.R..", "PPRP..", "R.R.R.", "......", "......", "......"];
        assert_eq!(check(TWO, &rows), []);
    }

    #[test]
    fn triples_with_three_hands() {
        let rows = [
            ".........",
            ".........",
            "....SSS..",
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
        ];
        let triple = Violation::Triple {
            line: Line::Row(2),
            start: 4,
            hand: S,
        };
        assert_eq!(check(THREE, &rows), [triple]);

        // On a board of size 6 three equal hands also exceed the quota of 2.
        let rows = ["......", ".P....", ".P....", ".P....", "......", "......"];
        let expected = [
            Violation::Triple {
                line: Line::Col(1),
                start: 1,
                hand: P,
            },
            Violation::Quota {
                line: Line::Col(1),
                hand: P,
                count: 3,
            },
        ];
        assert_eq!(check(THREE, &rows), expected);
    }

    #[test]
    fn a_hand_beyond_its_quota() {
        let rows = ["RR.R", "....", "....", "...."];
        let quota = Violation::Quota {
            line: Line::Row(0),
            hand: R,
            count: 3,
        };
        assert_eq!(check(TWO, &rows), [quota]);

        let rows = [".P..", ".P..", "....", ".P.."];
        let quota = Violation::Quota {
            line: Line::Col(1),
            hand: P,
            count: 3,
        };
        assert_eq!(check(TWO, &rows), [quota]);

        let rows = ["......", "......", "PP.PP.", "......", "......", "......"];
        let quota = Violation::Quota {
            line: Line::Row(2),
            hand: P,
            count: 4,
        };
        assert_eq!(check(TWO, &rows), [quota]);
    }

    #[test]
    fn a_full_quota_is_fine() {
        let rows = ["RR.P", "R..P", "P...", "PP.R"];
        assert_eq!(check(TWO, &rows), []);
        let rows = ["RRPPSS", "R.....", "P.....", "P.....", "S.....", "S....."];
        assert_eq!(check(THREE, &rows), []);
    }

    #[test]
    fn quotas_with_three_hands() {
        let rows = ["S.S.S.", "......", "......", "......", "......", "......"];
        let quota = Violation::Quota {
            line: Line::Row(0),
            hand: S,
            count: 3,
        };
        assert_eq!(check(THREE, &rows), [quota]);

        // Every hand has its own count, and they are reported by hand index.
        let rows = ["...R..", "...P..", "...R..", "...P..", "...R..", "...P.."];
        let quotas = [R, P].map(|hand| Violation::Quota {
            line: Line::Col(3),
            hand,
            count: 3,
        });
        assert_eq!(check(THREE, &rows), quotas);
    }

    #[test]
    fn a_hand_that_is_not_in_play_has_a_quota_of_zero() {
        let rows = ["....", "..S.", "....", "...."];
        let quotas = [Line::Row(1), Line::Col(2)].map(|line| Violation::Quota {
            line,
            hand: S,
            count: 1,
        });
        assert_eq!(check(TWO, &rows), quotas);
    }

    #[test]
    fn same_and_differ_signs() {
        let edge = right(0, 1);
        for (sign, broken, kept) in [(Sign::Same, ".RP.", ".PP."), (Sign::Differ, ".RR.", ".PR.")] {
            let puzzle = puzzle(TWO, 4, &[(edge, sign)]);
            let cells = grid(&[broken, "....", "....", "...."]);
            assert_eq!(violations(&puzzle, &cells), [Violation::Sign { edge }]);
            let cells = grid(&[kept, "....", "....", "...."]);
            assert_eq!(violations(&puzzle, &cells), []);
        }
    }

    #[test]
    fn a_sign_needs_both_cells() {
        let puzzle = puzzle(
            TWO,
            4,
            &[(right(0, 1), Sign::Same), (down(1, 3), Sign::Differ)],
        );
        for rows in [
            [".R..", "...R", "....", "...."],
            ["..P.", "....", "...R", "...."],
        ] {
            assert_eq!(violations(&puzzle, &grid(&rows)), []);
        }
    }

    #[test]
    fn signs_between_the_cells_of_a_column() {
        let edge = down(2, 3);
        let puzzle = puzzle(TWO, 4, &[(edge, Sign::Same)]);
        let cells = grid(&["....", "....", "...R", "...P"]);
        assert_eq!(violations(&puzzle, &cells), [Violation::Sign { edge }]);
        let cells = grid(&["....", "....", "...P", "...P"]);
        assert_eq!(violations(&puzzle, &cells), []);
    }

    #[test]
    fn win_signs_with_three_hands() {
        // Paper beats rock, scissors beat paper, rock beats scissors.
        let first_wins = ["PR", "SP", "RS"];
        let second_wins = ["RP", "PS", "SR"];
        let ties = ["RR", "PP", "SS"];
        for (sign, kept, broken) in [
            (Sign::FirstWins, first_wins, [second_wins, ties]),
            (Sign::SecondWins, second_wins, [first_wins, ties]),
        ] {
            for (edge, vertical) in [(right(0, 0), false), (down(0, 0), true)] {
                let puzzle = puzzle(THREE, 6, &[(edge, sign)]);
                let board = |pair: &str| {
                    let mut cells = Grid::new(6);
                    let mut hands = pair.chars().map(Hand::from_letter);
                    cells.set(edge.first(), hands.next().unwrap());
                    cells.set(edge.second(), hands.next().unwrap());
                    cells
                };
                for pair in kept {
                    assert_eq!(violations(&puzzle, &board(pair)), [], "{sign} {pair}");
                }
                for pair in broken.into_iter().flatten() {
                    assert_eq!(
                        violations(&puzzle, &board(pair)),
                        [Violation::Sign { edge }],
                        "{sign} {pair}, vertical: {vertical}"
                    );
                }
            }
        }
    }

    #[test]
    fn differ_with_three_hands() {
        let edge = right(3, 4);
        let puzzle = puzzle(THREE, 6, &[(edge, Sign::Differ)]);
        let rows = ["......", "......", "......", "....SS", "......", "......"];
        assert_eq!(
            violations(&puzzle, &grid(&rows)),
            [Violation::Sign { edge }]
        );
        let rows = ["......", "......", "......", "....SR", "......", "......"];
        assert_eq!(violations(&puzzle, &grid(&rows)), []);
    }

    #[test]
    fn violations_come_in_a_fixed_order() {
        let signs = [
            (down(0, 0), Sign::Differ),
            (right(3, 4), Sign::Same),
            (right(0, 0), Sign::Differ),
            (down(4, 5), Sign::Same),
        ];
        let puzzle = puzzle(TWO, 6, &signs);
        let rows = ["RRRR.P", "R.....", "R.....", "....RP", ".PPP.R", "P....P"];
        let expected = [
            // Triples: rows before columns, then by start position.
            Violation::Triple {
                line: Line::Row(0),
                start: 0,
                hand: R,
            },
            Violation::Triple {
                line: Line::Row(0),
                start: 1,
                hand: R,
            },
            Violation::Triple {
                line: Line::Row(4),
                start: 1,
                hand: P,
            },
            Violation::Triple {
                line: Line::Col(0),
                start: 0,
                hand: R,
            },
            // Quotas: rows before columns.
            Violation::Quota {
                line: Line::Row(0),
                hand: R,
                count: 4,
            },
            // Signs: edges that point right before edges that point down.
            Violation::Sign { edge: right(0, 0) },
            Violation::Sign { edge: right(3, 4) },
            Violation::Sign { edge: down(0, 0) },
            Violation::Sign { edge: down(4, 5) },
        ];
        assert_eq!(violations(&puzzle, &grid(&rows)), expected);
    }

    #[test]
    fn size_16_reports_the_far_corner() {
        let last_edge = down(14, 15);
        let puzzle = puzzle(TWO, 16, &[(last_edge, Sign::Same)]);
        let mut cells = stripes(TWO, 16);
        assert_eq!(
            violations(&puzzle, &cells),
            [Violation::Sign { edge: last_edge }]
        );

        // The last row of the stripes ends with rock, paper, rock.
        cells.set(Cell::new(15, 14), Some(R));
        let expected = [
            Violation::Triple {
                line: Line::Row(15),
                start: 13,
                hand: R,
            },
            Violation::Quota {
                line: Line::Row(15),
                hand: R,
                count: 9,
            },
            Violation::Quota {
                line: Line::Col(14),
                hand: R,
                count: 9,
            },
            Violation::Sign { edge: last_edge },
        ];
        assert_eq!(violations(&puzzle, &cells), expected);
    }

    #[test]
    #[should_panic(expected = "the grid and the puzzle differ in size")]
    fn violations_reject_a_grid_of_another_size() {
        violations(&puzzle(TWO, 6, &[]), &Grid::new(4));
    }

    #[test]
    fn solved_means_full_valid_and_true_to_the_givens() {
        let solution = ["RRPP", "PRPR", "RPRP", "PPRR"];
        let mut puzzle = puzzle(
            TWO,
            4,
            &[(right(0, 0), Sign::Same), (down(2, 3), Sign::Differ)],
        );
        puzzle.set_given(Cell::new(1, 1), Some(R)).unwrap();
        puzzle.set_given(Cell::new(3, 0), Some(P)).unwrap();
        assert!(is_solved(&puzzle, &grid(&solution)));

        // One cell is still empty.
        let cells = grid(&["RRPP", "PRPR", "RP.P", "PPRR"]);
        assert_eq!(violations(&puzzle, &cells), []);
        assert!(!is_solved(&puzzle, &cells));

        // A rule is broken.
        let cells = grid(&["RRPP", "PRPR", "RPPP", "PPRR"]);
        assert_ne!(violations(&puzzle, &cells), []);
        assert!(!is_solved(&puzzle, &cells));

        // Swapping the two hands everywhere keeps every rule and every sign
        // but not the givens.
        let cells = grid(&["PPRR", "RPRP", "PRPR", "RRPP"]);
        assert_eq!(violations(&puzzle, &cells), []);
        assert!(!is_solved(&puzzle, &cells));

        // A board of another size is no solution either.
        assert!(!is_solved(&puzzle, &stripes(TWO, 6)));
    }

    #[test]
    fn messages_count_from_one() {
        let triple = Violation::Triple {
            line: Line::Row(2),
            start: 1,
            hand: R,
        };
        assert_eq!(
            triple.to_string(),
            "rock three times in a row in row 3, from column 2 to column 4"
        );
        let triple = Violation::Triple {
            line: Line::Col(4),
            start: 13,
            hand: S,
        };
        assert_eq!(
            triple.to_string(),
            "scissors three times in a row in column 5, from row 14 to row 16"
        );
        let quota = Violation::Quota {
            line: Line::Col(0),
            hand: P,
            count: 4,
        };
        assert_eq!(
            quota.to_string(),
            "paper 4 times in column 1, more than the quota allows"
        );
        let sign = Violation::Sign { edge: down(1, 2) };
        assert_eq!(
            sign.to_string(),
            "the hands at row 2, column 3 and row 3, column 3 break the sign between them"
        );
        // A value that was built by hand may name places beyond every board.
        let sign = Violation::Sign { edge: down(255, 0) };
        assert_eq!(
            sign.to_string(),
            "the hands at row 256, column 1 and row 257, column 1 break the sign between them"
        );
        let triple = Violation::Triple {
            line: Line::Row(255),
            start: 255,
            hand: P,
        };
        assert_eq!(
            triple.to_string(),
            "paper three times in a row in row 256, from column 256 to column 258"
        );
    }

    #[test]
    fn counts_the_ways_to_fill_a_line() {
        // The numbers are known from independent enumeration.
        for (n, lines) in [(4, 6), (6, 14), (8, 34), (10, 84), (12, 208)] {
            assert_eq!(count_lines(TWO, n), lines, "two hands, size {n}");
        }
        for (n, lines) in [(6, 90), (9, 1_314)] {
            assert_eq!(count_lines(THREE, n), lines, "three hands, size {n}");
        }
    }

    #[test]
    #[ignore = "enumerates 600,000 lines; run with --ignored, preferably in release mode"]
    fn counts_the_ways_to_fill_a_long_line() {
        assert_eq!(count_lines(TWO, 14), 518);
        assert_eq!(count_lines(TWO, 16), 1_296);
        assert_eq!(count_lines(THREE, 12), 21_084);
    }

    #[test]
    fn counts_the_solved_boards_of_size_4() {
        // Every way to fill a board of size 4 with two hands; 90 of them
        // keep the rules.
        let empty = puzzle(TWO, 4, &[]);
        let mut cells = Grid::new(4);
        let mut solved = 0;
        for code in 0..1u32 << 16 {
            for (bit, cell) in Cell::all(4).enumerate() {
                cells.set(cell, Hand::from_index(((code >> bit) & 1) as usize));
            }
            if violations(&empty, &cells).is_empty() {
                assert!(is_solved(&empty, &cells));
                solved += 1;
            }
        }
        assert_eq!(solved, 90);
    }
}
