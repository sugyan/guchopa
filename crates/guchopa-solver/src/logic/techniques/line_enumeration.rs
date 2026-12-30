//! The technique `line-enumeration`: a cell that holds the same hand in
//! every way to complete its line.

use std::ops::ControlFlow;

use guchopa_core::{Hand, Hands, Rules, Sign};

use super::{Instance, Kind, Visit, bits};
use crate::logic::state::LineView;
use crate::logic::step::{Reason, Relation};
use crate::patterns::{LineTable, and_assign, count, ones};

/// The number of words that a set of the patterns of the longest line
/// takes: a line of 16 cells has 1,296 patterns.
const MAX_WORDS: usize = 21;

/// The completions of a line: the valid lines that agree with its placed
/// cells and keep its signs, as a set of patterns of the line table.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Completions {
    table: &'static LineTable,
    words: [u64; MAX_WORDS],
}

impl Completions {
    /// The completions of the line of `view`.
    pub(crate) fn of(view: &LineView) -> Completions {
        let rules = Rules { hands: Hands::Two };
        let table = LineTable::get(rules, view.size()).expect("a line of the two-hand game");
        let mut words = [0; MAX_WORDS];
        let set = &mut words[..table.words()];
        table.fill(set);
        for hand in [Hand::Rock, Hand::Paper] {
            for pos in bits(view.held(hand)) {
                and_assign(set, table.cell_set(usize::from(pos), hand));
            }
        }
        for (slots, sign) in [(view.same(), Sign::Same), (view.differ(), Sign::Differ)] {
            for pos in bits(slots) {
                and_assign(set, table.sign_set(usize::from(pos), sign));
            }
        }
        Completions { table, words }
    }

    /// Those of the completions in which the cells at the positions `x` and
    /// `y` are in `relation`.
    pub(crate) fn with(mut self, [x, y]: [u8; 2], relation: Relation) -> Completions {
        let words = self.table.words();
        let rock = |pos: u8| self.table.cell_set(usize::from(pos), Hand::Rock);
        let rocks = rock(x).iter().zip(rock(y));
        for (word, (at_x, at_y)) in self.words[..words].iter_mut().zip(rocks) {
            // The patterns with a rock in one of the two cells only.
            let unequal = at_x ^ at_y;
            *word &= match relation {
                Relation::Same => !unequal,
                Relation::Differ => unequal,
            };
        }
        self
    }

    /// The set of the patterns.
    fn set(&self) -> &[u64] {
        &self.words[..self.table.words()]
    }

    /// The number of completions.
    pub(crate) fn len(&self) -> usize {
        count(self.set())
    }

    /// The positions that hold rock and the positions that hold paper in
    /// every completion. Without a completion there are none.
    pub(crate) fn settled(&self) -> [u16; 2] {
        let [rock, paper, _] = self.table.occurring(self.set());
        [rock & !paper, paper & !rock]
    }

    /// The positions whose cells hold the hand of the cell at `pos` in every
    /// completion, and those whose cells hold the other hand in every
    /// completion. There is at least one completion.
    pub(crate) fn compared(&self, pos: u8) -> [u16; 2] {
        let mut both = [u16::MAX; 2];
        for index in ones(self.set()) {
            let [rock, paper, _] = self.table.masks(index);
            let [same, differ] = if rock >> pos & 1 != 0 {
                [rock, paper]
            } else {
                [paper, rock]
            };
            both = [both[0] & same, both[1] & differ];
        }
        both
    }

    /// The completions as a reason lists them: in lexicographic order, rock
    /// before paper, each with the hands of the line in the order of their
    /// positions.
    pub(crate) fn listed(&self) -> Vec<Vec<Hand>> {
        let hands = |index| self.table.hands(index).collect();
        ones(self.set()).map(hands).collect()
    }
}

/// Visits the line of `view` when it has at least one and at most
/// `max_completions` completions and an empty cell holds the same hand in
/// all of them. Every such cell takes that hand.
pub(super) fn scan(view: &LineView, max_completions: usize, visit: Visit<'_>) -> ControlFlow<()> {
    let empty = view.empty();
    if empty == 0 {
        return ControlFlow::Continue(());
    }
    let completions = Completions::of(view);
    let total = completions.len();
    if total == 0 || total > max_completions {
        return ControlFlow::Continue(());
    }
    let place = completions.settled().map(|positions| positions & empty);
    if place != [0, 0] {
        // The technique has no hand of its own. What a cell holds in every
        // completion depends on every placed cell.
        let kind = Kind::LineEnumeration;
        visit(&Instance::new(view, Hand::Rock, kind, place, view.placed()))?;
    }
    ControlFlow::Continue(())
}

/// The reason of the instance: every completion of the line.
pub(super) fn reason(view: &LineView) -> Reason {
    let completions = Completions::of(view).listed();
    Reason::LineEnumeration {
        line: view.line(),
        total: u16::try_from(completions.len()).expect("a line has few completions"),
        completions,
    }
}

#[cfg(test)]
mod tests {
    use std::ops::ControlFlow;

    use guchopa_core::Hand::{Paper as P, Rock as R};
    use guchopa_core::{Hand, Hands, Line, Puzzle, Rules};

    use super::MAX_WORDS;
    use crate::logic::state::State;
    use crate::logic::step::{Reason, Step, Technique};
    use crate::logic::techniques::testing::{Expected, Sketch, assert_scan_follows, place, steps};
    use crate::patterns::LineTable;

    /// The lines with the given letters, one per cell.
    fn lines(rows: &[&str]) -> Vec<Vec<Hand>> {
        rows.iter()
            .map(|row| row.chars().filter_map(Hand::from_letter).collect())
            .collect()
    }

    /// The steps of the technique on the board that `text` draws when a
    /// step lists at most `max_completions` completions, line by line.
    fn steps_within(max_completions: usize, text: &str) -> Vec<Step> {
        let puzzle: Puzzle = text.parse().expect("the text draws a board");
        let state = State::new(&puzzle, puzzle.givens());
        let mut steps = Vec::new();
        for view in state.lines() {
            let flow = super::scan(&view, max_completions, &mut |instance| {
                steps.push(instance.step());
                ControlFlow::Continue(())
            });
            assert_eq!(flow, ControlFlow::Continue(()));
        }
        steps
    }

    #[test]
    fn a_set_of_patterns_of_every_line_fits() {
        for &n in (Rules { hands: Hands::Two }).sizes() {
            let table = LineTable::get(Rules { hands: Hands::Two }, n).unwrap();
            assert!(table.words() <= MAX_WORDS, "{n}");
        }
    }

    #[test]
    fn every_completion_of_a_row_agrees_on_three_cells() {
        let found = steps(
            Technique::LineEnumeration,
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | R . . . .=. |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        // Two rocks at the end would leave three papers in a row before
        // them.
        let expected = Step {
            technique: Technique::LineEnumeration,
            actions: vec![place(2, 3, R), place(2, 4, P), place(2, 5, P)],
            reason: Reason::LineEnumeration {
                line: Line::Row(2),
                total: 2,
                completions: lines(&["RRPRPP", "RPRRPP"]),
            },
        };
        assert_eq!(found, [expected]);
    }

    #[test]
    fn every_completion_of_a_column_agrees_on_one_cell() {
        let found = steps(
            Technique::LineEnumeration,
            "
            +-----------------+
            | . . . . R . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . P . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . R . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        // A rock at the bottom would leave one rock for the four cells in
        // the middle, and three papers in a row among them.
        let expected = Step {
            technique: Technique::LineEnumeration,
            actions: vec![place(7, 4, P)],
            reason: Reason::LineEnumeration {
                line: Line::Col(4),
                total: 3,
                completions: lines(&["RRPPRPRP", "RPRPRPRP", "RPRPPRRP"]),
            },
        };
        assert_eq!(found, [expected]);
    }

    /// A board whose second row has eight completions, all with a paper in
    /// the last cell.
    const EIGHT: &str = "
        +---------------------+
        | . . . . . . . . . . |
        |                     |
        | R . . . R . . . R . |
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
        +---------------------+";

    #[test]
    fn a_step_lists_as_many_completions_as_the_cap_allows() {
        let expected = Step {
            technique: Technique::LineEnumeration,
            actions: vec![place(1, 9, P)],
            reason: Reason::LineEnumeration {
                line: Line::Row(1),
                total: 8,
                completions: lines(&[
                    "RRPPRRPPRP",
                    "RRPPRPRPRP",
                    "RRPPRPPRRP",
                    "RPRPRRPPRP",
                    "RPRPRPRPRP",
                    "RPRPRPPRRP",
                    "RPPRRPRPRP",
                    "RPPRRPPRRP",
                ]),
            },
        };
        assert_eq!(steps_within(8, EIGHT), std::slice::from_ref(&expected));
        assert_eq!(steps_within(usize::MAX, EIGHT), [expected]);
    }

    #[test]
    fn a_line_with_more_completions_than_the_cap_is_no_instance() {
        assert_eq!(steps_within(7, EIGHT), []);
        assert_eq!(steps_within(0, EIGHT), []);
    }

    #[test]
    fn a_line_whose_completions_agree_on_no_empty_cell_is_no_instance() {
        let found = steps(
            Technique::LineEnumeration,
            "
            +-------------+
            | R . . . . . |
            |             |
            | . . . . . . |
            |             |
            | P R R P R P |
            |             |
            | . . . . . . |
            |             |
            | . .x. . . . |
            |             |
            | . . . . . . |
            +-------------+",
        );
        // The third row is full: its one completion leaves nothing to
        // fill.
        assert_eq!(found, []);
    }

    #[test]
    fn a_line_without_a_completion_is_no_instance() {
        let found = steps(
            Technique::LineEnumeration,
            "
            +---------+
            | R R R . |
            |         |
            | . . . . |
            |         |
            | P=.x. P |
            |         |
            | . . . . |
            +---------+",
        );
        // Three rocks in a row, and a row that would need three papers.
        // Nothing follows from a line that cannot be completed; the columns
        // of the board have completions, which agree on no cell.
        assert_eq!(found, []);
    }

    /// The technique as it is defined: list every way to fill the line
    /// that agrees with the placed cells, holds each hand `h` times, never
    /// has three equal hands in a row and keeps every sign. If there is
    /// one and an empty cell holds the same hand in all of them, every such
    /// cell takes that hand. The step relies on every placed cell.
    fn definition(sketch: &Sketch) -> Vec<Expected> {
        let mut completions = Vec::new();
        complete(sketch, &mut Vec::new(), &mut completions);
        let forced: Vec<(usize, Hand)> = sketch
            .empty()
            .into_iter()
            .filter_map(|pos| {
                let hand = completions.first()?[pos];
                let agreed = completions.iter().all(|line| line[pos] == hand);
                agreed.then_some((pos, hand))
            })
            .collect();
        if forced.is_empty() {
            return Vec::new();
        }
        let placed: Vec<usize> = (0..sketch.len())
            .filter(|&pos| sketch.cells[pos].is_some())
            .collect();
        vec![Expected {
            step: Step {
                technique: Technique::LineEnumeration,
                actions: forced
                    .iter()
                    .map(|&(pos, hand)| sketch.place(pos, hand))
                    .collect(),
                reason: Reason::LineEnumeration {
                    line: sketch.line,
                    total: u16::try_from(completions.len()).unwrap(),
                    completions,
                },
            },
            premises: sketch.cells_at(&placed),
        }]
    }

    /// Appends to `found` every completion of the line of `sketch` that
    /// starts with the hands of `start`, rock before paper.
    fn complete(sketch: &Sketch, start: &mut Vec<Hand>, found: &mut Vec<Vec<Hand>>) {
        let pos = start.len();
        if pos == sketch.len() {
            found.push(start.clone());
            return;
        }
        for hand in [R, P] {
            let fits_cell = sketch.cells[pos].is_none_or(|placed| placed == hand);
            let count = start.iter().filter(|&&earlier| earlier == hand).count();
            let third = pos >= 2 && start[pos - 1] == hand && start[pos - 2] == hand;
            let keeps_sign = pos == 0
                || sketch.signs[pos - 1]
                    .is_none_or(|sign| sign.allows(start[pos - 1], hand, Hands::Two));
            if fits_cell && count < sketch.quota() && !third && keeps_sign {
                start.push(hand);
                complete(sketch, start, found);
                start.pop();
            }
        }
    }

    #[test]
    fn the_scan_follows_the_definition() {
        assert_scan_follows(Technique::LineEnumeration, definition);
    }
}
