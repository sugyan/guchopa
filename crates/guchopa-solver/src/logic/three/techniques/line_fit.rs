//! The techniques `line-fit` and `long-line-fit`: the ways to complete a line
//! are few enough to list, and what they have in common is certain. The two
//! differ only in how long the list is.

use std::ops::{ControlFlow, RangeInclusive};

use guchopa_core::{Hand, Hands, Line, Rules, Sign};

use super::{Effect, Instance, Kind, Visit};
use crate::logic::step::Reason;
use crate::logic::techniques::bits;
use crate::logic::three::cells::Cells;
use crate::logic::three::state::State;
use crate::logic::three::table::{Level, Table};
use crate::patterns::LineTable;

/// The completions of a line: the valid lines that keep its placed cells and
/// its signs and give every empty cell one of its candidates at the level
/// [`Level::Full`].
///
/// They are kept as what a pattern of the line table has to agree with, and
/// the patterns are only looked for as far as somebody asks for them.
struct Completions {
    table: &'static LineTable,
    /// The sets of patterns that hold every completion: one for each placed
    /// cell and each sign.
    within: Vec<&'static [u64]>,
    /// The sets of patterns that hold none: one for each excluded hand.
    outside: Vec<&'static [u64]>,
}

impl Completions {
    /// For the lines of the boards of size `n`, without a line so far.
    fn new(n: u8) -> Completions {
        let rules = Rules {
            hands: Hands::Three,
        };
        Completions {
            table: LineTable::get(rules, n).expect("a size of the three-hand game"),
            within: Vec::new(),
            outside: Vec::new(),
        }
    }

    /// Turns to `line`. `excluded` holds, for every hand, the empty cells in
    /// which it is excluded.
    fn read(&mut self, state: &State, excluded: &[Cells; 3], line: Line) {
        self.within.clear();
        self.outside.clear();
        for hand in Hand::ALL {
            let patterns = |pos: u8| self.table.cell_set(usize::from(pos), hand);
            let held = state.held(hand).line(line);
            self.within.extend(bits(held).map(patterns));
            let excluded = excluded[hand.index()].line(line);
            self.outside.extend(bits(excluded).map(patterns));
        }
        for sign in Sign::ALL {
            let patterns = |slot: u8| self.table.sign_set(usize::from(slot), sign);
            self.within
                .extend(bits(state.slots(line, sign)).map(patterns));
        }
    }

    /// Iterates over the patterns in lexicographic order.
    fn iter(&self) -> impl Iterator<Item = usize> {
        self.table.common(&self.within, &self.outside)
    }
}

/// Visits the lines, rows first, with an empty cell and with as many
/// completions as `totals` allows, when these say something new about a cell:
/// a cell that holds the same hand in all of them takes it, and any other
/// loses each candidate that it holds in none. The instances are of `kind`.
///
/// `totals` never holds 0: from no completion anything would follow.
pub(super) fn scan(
    state: &State,
    table: &mut Table,
    kind: Kind,
    totals: RangeInclusive<usize>,
    visit: Visit<'_>,
) -> ControlFlow<()> {
    table.raise(state, Level::Full);
    let excluded = table.excluded(Level::Full);
    let mut completions = Completions::new(state.size());
    for line in Line::all(state.size()) {
        let empty = state.empty().line(line);
        if empty == 0 {
            continue;
        }
        completions.read(state, excluded, line);
        let mut total = 0;
        let mut seen = [0; 3];
        // One completion too many is enough to leave the line out.
        for index in completions.iter().take(totals.end().saturating_add(1)) {
            total += 1;
            for (seen, held) in seen.iter_mut().zip(completions.table.masks(index)) {
                *seen |= held;
            }
        }
        if !totals.contains(&total) {
            continue;
        }
        let [rock, paper, scissors] = seen;
        let several = rock & paper | rock & scissors | paper & scissors;
        let effect = Effect {
            place: seen.map(|held| held & empty & !several),
            eliminate: std::array::from_fn(|hand| {
                empty & several & !seen[hand] & !excluded[hand].line(line)
            }),
        };
        if effect != Effect::default() {
            visit(&Instance { kind, line, effect })?;
        }
    }
    ControlFlow::Continue(())
}

/// The reason of the instance in `line`.
pub(super) fn reason(state: &State, table: &Table, line: Line) -> Reason {
    let excluded = table.excluded(Level::Full);
    let mut completions = Completions::new(state.size());
    completions.read(state, excluded, line);
    let hands = |index| completions.table.hands(index).collect();
    let completions: Vec<Vec<Hand>> = completions.iter().map(hands).collect();
    let is_excluded = |&(pos, hand): &(u8, Hand)| excluded[hand.index()].contains(line.cell(pos));
    Reason::LineFit {
        line,
        total: u16::try_from(completions.len()).expect("a line has fewer than 65,536 patterns"),
        completions,
        excluded: bits(state.empty().line(line))
            .flat_map(|pos| Hand::ALL.map(|hand| (pos, hand)))
            .filter(is_excluded)
            .map(|(pos, hand)| table.entry(state, line.cell(pos), hand))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
    use guchopa_core::{Cell, Hand, Line};

    use crate::logic::step::{Action, Excluded, Exclusion, Reason, Step, Technique};
    use crate::logic::three::techniques::Limits;
    use crate::logic::three::testing::{
        cell, eliminate, excluded, linked, place, quota, right, steps_within,
    };

    /// The step of `technique` about `line` when a `line-fit` lists as many
    /// completions as `most` says first, and a `long-line-fit` as many as it
    /// says then. There is one at most.
    fn step_of(
        technique: Technique,
        most: [usize; 2],
        board: &str,
        marked: &[(Cell, Hand)],
        line: Line,
    ) -> Option<Step> {
        let [completions, long_completions] = most;
        let limits = Limits {
            completions,
            long_completions,
            fits: 0,
        };
        let mut found = steps_within(limits, technique, board, marked);
        found.retain(
            |step| matches!(step.reason, Reason::LineFit { line: about, .. } if about == line),
        );
        assert!(found.len() <= 1, "{found:?}");
        found.pop()
    }

    /// The `line-fit` about `line` when it lists as many completions as
    /// `max_completions`.
    fn step(
        max_completions: usize,
        board: &str,
        marked: &[(Cell, Hand)],
        line: Line,
    ) -> Option<Step> {
        let most = [max_completions, 0];
        step_of(Technique::LineFit, most, board, marked, line)
    }

    /// The step about `line` with the completions in letters.
    fn line_fit(
        line: Line,
        completions: &[&str],
        excluded: Vec<Excluded>,
        actions: Vec<Action>,
    ) -> Step {
        let hands = |text: &&str| text.chars().filter_map(Hand::from_letter).collect();
        Step {
            technique: Technique::LineFit,
            actions,
            reason: Reason::LineFit {
                line,
                total: u16::try_from(completions.len()).unwrap(),
                completions: completions.iter().map(hands).collect(),
                excluded,
            },
        }
    }

    /// The board of size 6 with the first row `row` and nothing else.
    fn first_row(row: &str) -> String {
        let bare = "| . . . . . . |";
        let gap = "|             |";
        let rows = [&format!("| {row} |"), bare, bare, bare, bare, bare];
        let edge = "+-------------+";
        format!("{edge}\n{}\n{edge}", rows.join(&format!("\n{gap}\n")))
    }

    /// The first row of a board.
    const ROW: Line = Line::Row(0);

    #[test]
    fn a_cell_takes_what_all_completions_have_and_loses_what_none_has() {
        // The `=` puts scissors into the fifth cell. The pair cannot be
        // scissors, which the row lacks only once, so it is rock or paper
        // and the two cells behind it are the other one of the two.
        let pair = |col| {
            let why = Exclusion::PairQuota {
                edge: right(0, 0),
                line: ROW,
                cells: vec![cell(0, 5)],
            };
            excluded(0, col, S, why)
        };
        let expected = line_fit(
            ROW,
            &["RRPPSS", "PPRRSS"],
            vec![pair(0), pair(1)],
            vec![eliminate(0, 2, S), eliminate(0, 3, S), place(0, 4, S)],
        );
        let board = first_row(".=. . . .=S");
        assert_eq!(step(3, &board, &[], ROW), Some(expected.clone()));
        assert_eq!(step(2, &board, &[], ROW), Some(expected));
        assert_eq!(step(1, &board, &[], ROW), None);
    }

    #[test]
    fn every_exclusion_of_the_line_is_listed() {
        // Rock is full, and what the `<` makes of that. One way is left.
        let full = quota(ROW, &[0, 1]);
        let through = |col| linked(right(0, 3), cell(0, col), R, full.clone());
        let listed = vec![
            excluded(0, 2, R, full.clone()),
            excluded(0, 3, R, full.clone()),
            excluded(0, 3, S, through(4)),
            excluded(0, 4, R, full.clone()),
            excluded(0, 4, P, through(3)),
        ];
        let actions = vec![place(0, 2, P), place(0, 3, P), place(0, 4, S)];
        let expected = line_fit(ROW, &["RRPPSS"], listed, actions);
        assert_eq!(step(1, &first_row("R R . .<. S"), &[], ROW), Some(expected));
    }

    #[test]
    fn a_differ_inside_the_line_is_kept() {
        // Two papers and a scissors are left for three cells, and the two
        // papers do not lie side by side under the `x`.
        let full = quota(ROW, &[0, 1]);
        let listed = [2, 3, 4].map(|col| excluded(0, col, R, full.clone()));
        let expected = line_fit(
            ROW,
            &["RRPSPS", "RRSPPS"],
            listed.to_vec(),
            vec![place(0, 4, P)],
        );
        assert_eq!(step(3, &first_row("R R .x. . S"), &[], ROW), Some(expected));
        // Without the sign a third way is there, in which the last of the
        // cells is scissors, and the completions have nothing in common.
        assert_eq!(step(3, &first_row("R R . . . S"), &[], ROW), None);
    }

    #[test]
    fn a_line_with_too_many_completions_is_no_instance() {
        // The two scissors stand at the end of the row, and rock and paper
        // in any order before them, which are six ways.
        let board = first_row(". . . . .=S");
        assert_eq!(step(5, &board, &[], ROW), None);
        let Some(found) = step(6, &board, &[], ROW) else {
            panic!("six ways are few enough");
        };
        let expected = [
            eliminate(0, 0, S),
            eliminate(0, 1, S),
            eliminate(0, 2, S),
            eliminate(0, 3, S),
            place(0, 4, S),
        ];
        assert_eq!(found.actions, expected);
        let Reason::LineFit { completions, .. } = found.reason else {
            panic!("a line-fit has a reason of its kind");
        };
        let letters = |hands: &Vec<Hand>| hands.iter().map(|hand| hand.letter()).collect();
        let listed: Vec<String> = completions.iter().map(letters).collect();
        let expected = ["RRPPSS", "RPRPSS", "RPPRSS", "PRRPSS", "PRPRSS", "PPRRSS"];
        assert_eq!(listed, expected);
    }

    #[test]
    fn a_longer_list_belongs_to_the_other_technique() {
        // The row of six ways again. Its step is the same under either name
        // and belongs to the technique that the first limit asks for.
        let board = first_row(". . . . .=S");
        let both = |most| {
            [Technique::LineFit, Technique::LongLineFit]
                .map(|technique| step_of(technique, most, &board, &[], ROW))
        };
        let [Some(short), None] = both([6, 6]) else {
            panic!("six ways are few enough for a line-fit");
        };
        let long = Step {
            technique: Technique::LongLineFit,
            ..short.clone()
        };
        for most in [[3, 6], [5, 6], [0, 6], [3, 7], [3, usize::MAX]] {
            assert_eq!(both(most), [None, Some(long.clone())], "{most:?}");
        }
        for most in [[6, 0], [7, 6], [usize::MAX, usize::MAX]] {
            assert_eq!(both(most), [Some(short.clone()), None], "{most:?}");
        }
        for most in [[3, 5], [5, 5], [5, 3], [0, 0]] {
            assert_eq!(both(most), [None, None], "{most:?}");
        }
    }

    #[test]
    fn a_long_list_shows_every_exclusion_and_can_be_without_news() {
        // The marks leave the fourth cell with paper and the row with four
        // ways, which have nothing else in common.
        let marked = [(cell(0, 2), P), (cell(0, 3), R), (cell(0, 3), S)];
        let noted = |&(Cell { row, col }, hand): &_| excluded(row, col, hand, Exclusion::Noted);
        let expected = Step {
            technique: Technique::LongLineFit,
            ..line_fit(
                ROW,
                &["RRSPPS", "RPRPSS", "RPSPRS", "RSRPPS"],
                marked.iter().map(noted).collect(),
                vec![place(0, 3, P)],
            )
        };
        let long =
            |board: &str, marked: &[_]| step_of(Technique::LongLineFit, [3, 6], board, marked, ROW);
        assert_eq!(long(&first_row("R . . . . S"), &marked), Some(expected));
        // Six ways that say nothing that the full scissors have not said.
        assert_eq!(long(&first_row(". . . . S S"), &[]), None);
    }

    #[test]
    fn a_line_without_news_or_without_a_completion_is_no_instance() {
        // Both completions are what the candidates say already.
        let board = first_row(".=. . . S S");
        let found = step(3, &board, &[], ROW);
        assert_eq!(found, None);
        // The pair is left without a hand.
        let first = cell(0, 0);
        assert_eq!(step(3, &board, &[(first, R), (first, P)], ROW), None);
        // A full line has a single completion, which is the line itself.
        assert_eq!(step(3, &first_row("R R P P S S"), &[], ROW), None);
    }
}
