//! A reader for the words of a three-hand step: it takes the sentences apart
//! again and holds what they say to the board.
//!
//! The pinned texts of the tests show what a hint says; the reader asks
//! whether it is true. It knows every sentence by its form, a template with
//! the words that change ([`words`]). A sentence that it does not know is an
//! error, so a new wording has to be written down here together with what it
//! claims.
//!
//! The reader sees the puzzle, the board and the text. It takes nothing
//! from the reason of the step, and of the modules that write the words it
//! uses none. Only the frame is held to the step: the name of the technique,
//! what the last sentence says follows, how many signs the text looks
//! through, which is what the forms of a technique differ in, how many ways to
//! complete a line it lists, which is what tells `line-fit` and
//! `long-line-fit` apart, and how many deductions a what-if has.
//!
//! What a sentence says about the cell of another one is read in the order
//! of the text: `it` is the cell of the sentence before, and what is left
//! for a cell or for a line is counted against the hands that the text has
//! ruled out by then. A last sentence that says more or less than what the
//! others have shown is wrong as well.
//!
//! Where a sentence lists everything of a kind, such as the ways to complete a
//! line, the reader finds the list itself and compares. It also knows every
//! hand that the board rules out, so a text about a whole line that keeps one of
//! them back is refused as well.
//!
//! A what-if is read round by round: the board that its sentences are held to
//! grows with what the rounds before have filled, and the length in the heading
//! has to be the number of the deductions that the text tells.
//!
//! [`reasons`], [`exclusions`], [`lines`] and [`completions`] have the sentences
//! of what a step rests on, and [`what_if`] has the lines of a what-if. This
//! module has the frame of a text around them, its last lines, and what the
//! reader knows of the board.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use guchopa_core::{
    Board, Cell, Dir, Edge, Grid, Hand, HandSet, Hands, Line, Puzzle, Sign, Solution,
};
use guchopa_solver::logic::{Action, LogicConfig, Reason, Step, Technique, chain_length};

mod completions;
mod exclusions;
mod lines;
mod reasons;
mod what_if;
mod words;

#[cfg(test)]
mod tests;

use completions::Completion;
use lines::Tally;
use what_if::Chain;
use words::{Places, Word};

/// What a text says that a player should do.
#[derive(Debug)]
pub(super) struct Reading {
    pub(super) actions: Vec<Action>,
    /// What to write into the notes of which cells.
    pub(super) notes: Vec<(Cell, HandSet)>,
}

/// A reader of the hints for one board after the other.
#[derive(Debug, Default)]
pub(super) struct Reader {
    /// How often each form of a sentence was read.
    pub(super) forms: BTreeMap<&'static str, usize>,
    /// How many claims were held to a board.
    pub(super) claims: usize,
}

impl Reader {
    /// Reads `text`, the words for `step` as a hint for `board`, and says
    /// what it tells the player to do. The solution is the one of the
    /// puzzle, or `None` for a board that is only an example.
    ///
    /// The error names the sentence that is unknown or wrong.
    pub(super) fn read(
        &mut self,
        puzzle: &Puzzle,
        board: &Board,
        solution: Option<&Solution>,
        step: &Step,
        text: &str,
    ) -> Result<Reading, String> {
        let mut page = Page {
            reader: self,
            puzzle,
            board,
            placed: board.cells().clone(),
            solution,
            line: None,
            cell: None,
            edge: None,
            wanted: None,
            out: Vec::new(),
            fresh: Vec::new(),
            way: Vec::new(),
            signs: 0,
            tally: Tally::default(),
            completion: None,
            chain: Chain::default(),
            shown: Vec::new(),
        };
        page.read(step, text).map_err(|error| {
            let drawn = Puzzle::new(
                puzzle.rules(),
                board.cells().clone(),
                puzzle.signs().clone(),
            );
            let drawn = drawn.expect("the board fits the puzzle");
            format!(
                "{error}\n\n{text}\n\n{drawn}\n{:?}\n{step:?}",
                board.notes()
            )
        })
    }
}

/// The hint that is being read, with what its sentences have said so far.
struct Page<'a> {
    reader: &'a mut Reader,
    puzzle: &'a Puzzle,
    board: &'a Board,
    /// The filled cells of the board that the text speaks of. Inside a what-if
    /// there are more of them than on the board of the hint.
    placed: Grid,
    /// The solution, which a sentence has to agree with. There is none for what
    /// follows from a supposition.
    solution: Option<&'a Solution>,
    /// The line that the text is about.
    line: Option<Line>,
    /// The cell that `it` means.
    cell: Option<Cell>,
    /// The sign that the text is about, with its winner.
    edge: Option<(Edge, Option<Cell>)>,
    /// The hand that a line needs, and how often.
    wanted: Option<(Hand, usize)>,
    /// The hands that the text has ruled out.
    out: Vec<(Cell, Hand)>,
    /// Those of them that the last sentence of the kind has ruled out.
    fresh: Vec<(Cell, Hand)>,
    /// The hands that the signs of that sentence ask for on their way.
    way: Vec<(Cell, Hand)>,
    /// The most signs that a sentence has looked through.
    signs: usize,
    /// The groups of cells of the line, and what is left of their ways.
    tally: Tally,
    /// The ways to complete the line, once the text has listed them.
    completion: Option<Completion>,
    /// What a what-if fills.
    chain: Chain,
    /// What the text has shown to follow.
    shown: Vec<Action>,
}

type Read<T> = Result<T, String>;

/// How many ways to complete a line a step of `technique` lists, which is
/// `line-fit` or `long-line-fit`, when a hint has the usual limits.
fn listed_ways(technique: Technique) -> RangeInclusive<usize> {
    let limits = LogicConfig::default();
    let short = usize::from(limits.max_completions);
    match technique {
        Technique::LongLineFit => short + 1..=usize::from(limits.max_long_completions),
        _ => 1..=short,
    }
}

impl Page<'_> {
    fn read(&mut self, step: &Step, text: &str) -> Read<Reading> {
        let technique = step.technique;
        let mut lines = text.lines();
        let heading = lines.next().ok_or("there is no text")?;
        let mut named = format!("{technique} ({})", technique.difficulty());
        let body = lines.next().ok_or("the text ends after its heading")?;
        let supposed = matches!(step.reason, Reason::WhatIf { .. });
        let mut told_length = None;
        if supposed {
            let solution = self.solution;
            let (cell, hand, length) = self.what_if(body, &mut lines)?;
            self.solution = solution;
            self.shown.push(Action::Eliminate { cell, hand });
            named += &match length {
                0 => String::from(", a chain without a deduction"),
                1 => String::from(", a chain of 1 deduction"),
                length => format!(", a chain of {length} deductions"),
            };
            told_length = Some(length);
        } else {
            for sentence in sentences(body)? {
                self.sentence(sentence)?;
            }
        }
        self.claim(heading == named, heading)?;
        let last = lines.next().ok_or("nothing follows")?;
        let actions = self.conclusion(only(sentences(last)?)?, supposed)?;
        // The end is the step, no more and no less.
        self.claim(same(&actions, &step.actions), last)?;
        let notes = match lines.next() {
            Some(line) => self.notes(only(sentences(line)?)?, &actions)?,
            None => Vec::new(),
        };
        let rules_out = |action: &Action| matches!(action, Action::Eliminate { .. });
        self.claim(actions.iter().any(rules_out) != notes.is_empty(), text)?;
        if let Some(line) = lines.next() {
            return Err(format!("there is no more to say: {line}"));
        }
        let told = match technique {
            Technique::Sign => true,
            Technique::LastHand | Technique::LastPlace => self.signs == 0,
            Technique::LinkedLastHand | Technique::LinkedLastPlace => self.signs == 1,
            Technique::ChainedLastHand | Technique::ChainedLastPlace => self.signs >= 2,
            Technique::LineCount | Technique::HandFit => {
                self.settle(technique == Technique::HandFit)?;
                true
            }
            Technique::LineFit | Technique::LongLineFit => {
                let ways = listed_ways(technique);
                self.told_ways().is_some_and(|told| ways.contains(&told))
            }
            _ => match &step.reason {
                Reason::WhatIf {
                    chain,
                    contradiction,
                    ..
                } => told_length == Some(chain_length(chain, contradiction)),
                _ => false,
            },
        };
        self.claim(told, "what the text rests on for this technique")?;
        self.claim(same(&actions, &self.shown.clone()), last)?;
        Ok(Reading { actions, notes })
    }

    /// Counts a claim of `sentence`, which has to hold.
    fn claim(&mut self, holds: bool, sentence: &str) -> Read<()> {
        self.reader.claims += 1;
        if holds {
            Ok(())
        } else {
            Err(format!("not true: {sentence}"))
        }
    }

    /// The words of `text` when it has the form of `template` and names
    /// lines and cells of the board.
    fn form<'t>(&mut self, template: &'static str, text: &'t str) -> Option<Vec<Word<'t>>> {
        let (words, rest) = words::start(template, text)?;
        self.known(template, words, rest.is_empty())
    }

    /// The same for the start of `text`, with what is left of it.
    fn start<'t>(
        &mut self,
        template: &'static str,
        text: &'t str,
    ) -> Option<(Vec<Word<'t>>, &'t str)> {
        let (words, rest) = words::start(template, text)?;
        Some((self.known(template, words, true)?, rest))
    }

    /// Counts a sentence that was read in the form of `template`, if it was:
    /// it has to fit, and everything that it names has to be on the board.
    fn known<'t>(
        &mut self,
        template: &'static str,
        words: Vec<Word<'t>>,
        fits: bool,
    ) -> Option<Vec<Word<'t>>> {
        let n = self.size();
        if !fits || !words.iter().all(|word| word.is_on_board(n)) {
            return None;
        }
        *self.reader.forms.entry(template).or_default() += 1;
        Some(words)
    }

    /// The line that the text is about, for a sentence that does not name it.
    fn along(&self, text: &str) -> Read<Line> {
        self.line.ok_or(format!("of which line? {text}"))
    }

    // What is on the board.

    fn placed(&self, cell: Cell) -> Option<Hand> {
        self.placed.get(cell)
    }

    fn is_empty(&self, cell: Cell) -> bool {
        self.placed(cell).is_none()
    }

    fn size(&self) -> u8 {
        self.puzzle.size()
    }

    fn quota(&self) -> usize {
        usize::from(self.size()) / 3
    }

    fn count(&self, line: Line, hand: Hand) -> usize {
        let cells = line.cells(self.size());
        cells
            .filter(|&cell| self.placed(cell) == Some(hand))
            .count()
    }

    fn empty_cells(&self, line: Line) -> Vec<Cell> {
        let cells = line.cells(self.size());
        cells.filter(|&cell| self.is_empty(cell)).collect()
    }

    /// The edge between two neighbouring cells with its sign, or `None` when
    /// they are no neighbours or have no sign.
    fn sign_between(&self, one: Cell, other: Cell) -> Option<(Edge, Sign)> {
        let first = one.min(other);
        let dir = if one.row == other.row {
            Dir::Right
        } else {
            Dir::Down
        };
        let edge = Edge::new(first, dir);
        let are_ends = edge.is_inside(self.size()) && edge.second() == one.max(other);
        let sign = are_ends.then(|| self.puzzle.signs().get(edge));
        Some((edge, sign??))
    }

    /// The mark of a sign, as the text format draws it.
    fn mark(edge: Edge, sign: Sign) -> &'static str {
        let upright = matches!(edge.line(), Line::Col(_));
        match (sign, upright) {
            (Sign::Same, _) => "=",
            (Sign::Differ, _) => "x",
            (Sign::FirstWins, false) => ">",
            (Sign::SecondWins, false) => "<",
            (Sign::FirstWins, true) => "v",
            (Sign::SecondWins, true) => "^",
        }
    }

    /// The hand in `to` that goes with `hand` in `from` under the sign
    /// between them, or `None` when the sign leaves more than one.
    fn answer(&self, from: Cell, to: Cell, hand: Hand) -> Option<Hand> {
        let (edge, sign) = self.sign_between(from, to)?;
        let mut answers = Hand::ALL.into_iter().filter(|&answer| {
            let (first, second) = if edge.first() == from {
                (hand, answer)
            } else {
                (answer, hand)
            };
            sign.allows(first, second, Hands::Three)
        });
        let answer = answers.next()?;
        answers.next().is_none().then_some(answer)
    }

    fn sentence(&mut self, text: &str) -> Read<()> {
        let known = self.sign(text)?
            || self.exclusion(text)?
            || self.also(text)?
            || self.what_a_line_needs(text)?
            || self.groups(text)?
            || self.miscount(text)?
            || self.choices(text)?
            || self.beside_the_choices(text)?
            || self.forbidden_choices(text)?
            || self.what_the_count_leaves(text)?
            || self.completions(text)?
            || self.what_is_left(text)?
            || self.spare(text)?;
        if known {
            Ok(())
        } else {
            Err(format!("an unknown sentence: {text}"))
        }
    }

    /// The last sentence: what follows. Of a hand that was `supposed`, it says
    /// that the cell cannot hold it.
    fn conclusion(&mut self, text: &str, supposed: bool) -> Read<Vec<Action>> {
        let place = |cell: &Cell, hand: &Hand| Action::Place {
            cell: *cell,
            hand: *hand,
        };
        let eliminate = |cell: &Cell, hand: &Hand| Action::Eliminate {
            cell: *cell,
            hand: *hand,
        };
        let mut actions = Vec::new();
        if supposed {
            let found = self.form("So {cell} cannot hold {hand}", text);
            let Some([Word::Cell(cell), Word::Hand(hand)]) = found.as_deref() else {
                return Err(format!("an unknown end: {text}"));
            };
            actions.push(eliminate(cell, hand));
        } else if let Some([Word::Cell(cell), Word::Hand(hand)]) =
            self.form("So {cell} is {hand}", text).as_deref()
        {
            actions.push(place(cell, hand));
        } else if let Some([Word::Cell(cell), Word::Hand(hand)]) =
            self.form("So {cell} cannot be {hand}", text).as_deref()
        {
            actions.push(eliminate(cell, hand));
        } else {
            let unknown = || format!("an unknown end: {text}");
            let (words, mut rest) = self.start("So in {line}, ", text).ok_or_else(unknown)?;
            let [Word::Line(line)] = words[..] else {
                return Err(unknown());
            };
            loop {
                let forms = [
                    "{cells} is {hand}",
                    "{cells} are {hand}",
                    "{cells} cannot be {hand}",
                ];
                let mut found = None;
                for (kind, form) in forms.into_iter().enumerate() {
                    found = found.or_else(|| Some((kind, self.start(form, rest)?)));
                }
                let (kind, (words, after)) = found.ok_or_else(unknown)?;
                let [Word::Places(cells), Word::Hand(hand)] = &words[..] else {
                    return Err(unknown());
                };
                let cells = cells.in_line(line).ok_or(text)?;
                self.claim(kind == 2 || (cells.len() == 1) == (kind == 0), text)?;
                for cell in &cells {
                    actions.push(match kind {
                        2 => eliminate(cell, hand),
                        _ => place(cell, hand),
                    });
                }
                if after.is_empty() {
                    break;
                }
                rest = after
                    .strip_prefix(", and ")
                    .or_else(|| after.strip_prefix(", "))
                    .ok_or_else(unknown)?;
            }
        }
        for action in &actions {
            self.claim(self.is_empty(action.cell()), text)?;
            if let Some(solution) = self.solution {
                let holds = solution.get(action.cell()) == action.hand();
                self.claim(holds == matches!(action, Action::Place { .. }), text)?;
            }
        }
        Ok(actions)
    }

    /// What to write into the notes after `actions`: for every cell in which
    /// they rule a hand out the hands that the note leaves possible then.
    fn notes(&mut self, text: &str, actions: &[Action]) -> Read<Vec<(Cell, HandSet)>> {
        let mut notes = Vec::new();
        let one = "In the notes, write {note} for {cell}";
        if let Some([Word::Note(note), Word::Cell(cell)]) = self.form(one, text).as_deref() {
            notes.push((*cell, *note));
        } else {
            let unknown = || format!("an unknown note: {text}");
            let start = self.start("In the notes of {line}, write ", text);
            let (words, mut rest) = start.ok_or_else(unknown)?;
            let [Word::Line(line)] = words[..] else {
                return Err(unknown());
            };
            while !rest.is_empty() {
                let part = self.start("{note} in {places}", rest);
                let (words, after) = part.ok_or_else(unknown)?;
                let [Word::Note(note), Word::Places(cells)] = &words[..] else {
                    return Err(unknown());
                };
                let cells = cells.in_line(line).ok_or(text)?;
                notes.extend(cells.into_iter().map(|cell| (cell, *note)));
                rest = after
                    .strip_prefix(", and ")
                    .or_else(|| after.strip_prefix(", "))
                    .unwrap_or(after);
            }
        }

        let mut out: BTreeMap<usize, HandSet> = BTreeMap::new();
        for action in actions {
            if let Action::Eliminate { cell, hand } = *action {
                out.entry(cell.index(self.size())).or_default().insert(hand);
            }
        }
        let cells: BTreeSet<usize> = notes
            .iter()
            .map(|(cell, _)| cell.index(self.size()))
            .collect();
        self.claim(cells.len() == notes.len() && cells.len() == out.len(), text)?;
        for &(cell, note) in &notes {
            let out = out.get(&cell.index(self.size())).ok_or(text)?;
            let before = self.board.note(cell);
            let is_left = |hand: Hand, note: HandSet| note.contains(hand) && !out.contains(hand);
            let knows = Hand::ALL.into_iter().any(|hand| is_left(hand, before));
            let from = if knows {
                before
            } else {
                HandSet::full(Hands::Three)
            };
            let left = Hand::ALL.into_iter().filter(|&hand| is_left(hand, from));
            self.claim(left.eq(note.iter()), text)?;
        }
        Ok(notes)
    }
}

/// The sentences of a line of the text, without the full stops.
fn sentences(line: &str) -> Read<Vec<&str>> {
    let all = line
        .strip_suffix('.')
        .ok_or(format!("no full stop: {line}"))?;
    Ok(all.split(". ").collect())
}

fn only(sentences: Vec<&str>) -> Read<&str> {
    match sentences[..] {
        [sentence] => Ok(sentence),
        _ => Err(format!("more than one sentence: {}", sentences.join(". "))),
    }
}

/// The one cell of `line` that the text names.
fn one(places: &Places, line: Line) -> Option<Cell> {
    match places.in_line(line)?[..] {
        [cell] => Some(cell),
        _ => None,
    }
}

/// The two cells of `line` that the text names.
fn pair(places: &Places, line: Line) -> Option<[Cell; 2]> {
    places.in_line(line)?.try_into().ok()
}

/// Whether two lists hold the same actions, in any order.
fn same(one: &[Action], other: &[Action]) -> bool {
    one.len() == other.len()
        && one.iter().all(|action| other.contains(action))
        && other.iter().all(|action| one.contains(action))
}
