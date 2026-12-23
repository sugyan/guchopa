//! The lines of a what-if: the supposition, the rounds with their deductions
//! and the contradiction.
//!
//! The reader keeps the board of the text: the board of the hint with the
//! supposed hand, and after every round with what its deductions fill. The
//! reason of a deduction is read on the board before its round, so a cell that
//! another deduction of the same round fills is still empty there. The length
//! of the chain is counted from the text.

use std::str::Lines;

use guchopa_core::{Cell, Hand, Sign};
use guchopa_solver::logic::Action;

use super::words::Word;
use super::{Page, Read, one, only, pair, sentences};

/// What the text of a what-if has said so far about cells that its deductions
/// fill.
#[derive(Debug, Default)]
pub(super) struct Chain {
    /// The cells that the deductions fill, one of a conflict included.
    filled: Vec<Cell>,
    /// The cells that a deduction fills as well and the chain does not need. Two
    /// deductions can say so of the same cell.
    spare: Vec<Cell>,
    /// Those of them that the deduction has named that is being read.
    named: Vec<Cell>,
    /// The cells that a deduction fills as well and that have to be told as part
    /// of another one.
    owed: Vec<Cell>,
}

impl Page<'_> {
    /// Reads a what-if from `first`, its first line, to the contradiction. The
    /// answer is what cannot be, and how many deductions the text tells.
    pub(super) fn what_if(
        &mut self,
        first: &str,
        lines: &mut Lines<'_>,
    ) -> Read<(Cell, Hand, usize)> {
        let supposed = self.start("Suppose {cell} holds {hand}.", first);
        let (words, rest) = supposed.ok_or(format!("nothing is supposed: {first}"))?;
        let [Word::Cell(cell), Word::Hand(hand)] = words[..] else {
            return Err(first.to_owned());
        };
        self.claim(self.is_empty(cell), first)?;
        // From here on the text speaks of a board without a solution.
        if let Some(solution) = self.solution.take() {
            self.claim(solution.get(cell) != hand, first)?;
        }
        self.placed.set(cell, Some(hand));

        let mut count = 0;
        let mut round = match rest {
            "" => None,
            rest => Some(rest.strip_prefix(" That forces").ok_or(first)?),
        };
        let mut end = None;
        while let Some(heading) = round {
            let mut found: Vec<Vec<Action>> = Vec::new();
            let after = loop {
                let line = lines.next().ok_or("the round does not end")?;
                let Some(item) = line.strip_prefix("  - ") else {
                    break line;
                };
                found.push(self.deduction(item)?);
            };
            let several = match heading {
                ":" => false,
                " at the same time:" => true,
                _ => return Err(format!("an unknown round: {heading}")),
            };
            self.claim(!found.is_empty() && (found.len() > 1) == several, heading)?;
            count += found.len();
            for action in found.concat() {
                self.claim(self.is_empty(action.cell()), "a cell is filled twice")?;
                self.placed.set(action.cell(), Some(action.hand()));
            }
            round = after.strip_prefix("Which in turn forces");
            end = Some(after);
        }
        let end = match end {
            Some(end) => end,
            None => lines.next().ok_or("nothing goes wrong")?,
        };
        count += self.dead_end(end, lines)?;

        // What the text has left for others to tell was told, and what the chain
        // does not need is no part of it.
        let Chain {
            filled,
            spare,
            owed,
            ..
        } = std::mem::take(&mut self.chain);
        self.claim(owed.iter().all(|cell| filled.contains(cell)), first)?;
        self.claim(!spare.iter().any(|cell| filled.contains(cell)), first)?;
        self.start_over();
        self.placed = self.board.cells().clone();
        Ok((cell, hand, count))
    }

    /// Forgets what the sentences before have said, for a text of its own.
    fn start_over(&mut self) {
        (self.line, self.cell, self.edge, self.wanted) = (None, None, None, None);
        self.signs = 0;
        for list in [&mut self.out, &mut self.fresh, &mut self.way] {
            list.clear();
        }
        self.shown.clear();
    }

    /// One deduction with what it rests on. The answer is what it fills.
    fn deduction(&mut self, text: &str) -> Read<Vec<Action>> {
        let (title, why) = text.split_once(": ").ok_or(text)?;
        let place = |cell: Cell, hand: Hand| Action::Place { cell, hand };
        let one = self.form("{cell} is {hand}", title);
        let moves = if let Some([Word::Cell(cell), Word::Hand(hand)]) = one.as_deref() {
            vec![place(*cell, *hand)]
        } else {
            let several = self.form("In {line}, {cells} are {hand}", title);
            let Some([Word::Line(line), Word::Places(cells), Word::Hand(hand)]) =
                several.as_deref()
            else {
                return Err(format!("an unknown deduction: {title}"));
            };
            let cells = cells.in_line(*line).ok_or(text)?;
            self.claim(cells.len() > 1, text)?;
            cells.into_iter().map(|cell| place(cell, *hand)).collect()
        };
        self.reason_of(&moves, why)?;
        Ok(moves)
    }

    /// Reads what `moves` rest on. The sentences have to show each of them, and
    /// what they show beyond that has to be told as well.
    fn reason_of(&mut self, moves: &[Action], why: &str) -> Read<()> {
        self.start_over();
        if let [action] = moves {
            self.cell = Some(action.cell());
        }
        let why = capitalised(why);
        for sentence in sentences(&why)? {
            self.sentence(sentence)?;
        }
        // Two hands that are out leave the third.
        if let ([action], true) = (moves, self.shown.is_empty()) {
            let cell = action.cell();
            let left = |hand: &Hand| !self.out.contains(&(cell, *hand));
            let left: Vec<Hand> = Hand::ALL.into_iter().filter(left).collect();
            if let [hand] = left[..] {
                self.shown.push(Action::Place { cell, hand });
            }
        }
        let shown = std::mem::take(&mut self.shown);
        self.claim(moves.iter().all(|action| shown.contains(action)), &why)?;
        // A what-if looks through one sign at most.
        self.claim(self.signs <= 1, &why)?;
        self.chain
            .filled
            .extend(moves.iter().map(|action| action.cell()));
        for action in shown {
            let cell = action.cell();
            if !moves.contains(&action) && !self.chain.named.contains(&cell) {
                self.chain.owed.push(cell);
            }
        }
        self.chain.spare.append(&mut self.chain.named);
        Ok(())
    }

    /// The cells that a deduction fills although the chain does not need them.
    pub(super) fn spare(&mut self, text: &str) -> Read<bool> {
        let one = "{cells} takes {hand} as well, but the chain does not need it";
        let several = "{cells} take {hand} as well, but the chain does not need them";
        for (form, single) in [(one, true), (several, false)] {
            let found = self.form(form, text);
            let Some([Word::Places(cells), Word::Hand(hand)]) = found.as_deref() else {
                continue;
            };
            let cells = cells.in_line(self.along(text)?).ok_or(text)?;
            self.claim((cells.len() == 1) == single, text)?;
            for cell in cells {
                let hand = *hand;
                self.claim(self.shown.contains(&Action::Place { cell, hand }), text)?;
                self.claim(!self.chain.named.contains(&cell), text)?;
                self.chain.named.push(cell);
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// What goes wrong, from the line `text` on. The answer is how many
    /// deductions it adds to the chain.
    fn dead_end(&mut self, text: &str, lines: &mut Lines<'_>) -> Read<usize> {
        self.start_over();
        let both = "Now {cell} would have to be {hand} and {hand} at once:";
        if let Some([Word::Cell(cell), Word::Hand(first), Word::Hand(second)]) =
            self.form(both, text).as_deref()
        {
            self.claim(self.is_empty(*cell) && first != second, text)?;
            for hand in [*first, *second] {
                let line = lines.next().ok_or("a hand has no reason")?;
                let (words, why) = self.start("  - {hand}, because ", line).ok_or(line)?;
                self.claim(words == [Word::Hand(hand)], line)?;
                self.reason_of(&[Action::Place { cell: *cell, hand }], why)?;
            }
            return Ok(2);
        }

        if let Some((words, rest)) = self.start("Now no hand is left for {cell}. ", text) {
            let [Word::Cell(cell)] = words[..] else {
                return Err(text.to_owned());
            };
            self.claim(self.is_empty(cell), text)?;
            self.cell = Some(cell);
            for sentence in sentences(rest)? {
                let known = self.exclusion(sentence)?;
                self.claim(known, sentence)?;
            }
            let out = Hand::ALL.map(|hand| (cell, hand));
            self.claim(out.iter().all(|item| self.out.contains(item)), text)?;
            self.claim(self.out.len() == 3 && self.signs <= 1, text)?;
            return Ok(1);
        }

        if self.broken_rule(only(sentences(text)?).unwrap_or_default())? {
            return Ok(0);
        }

        let needs = text
            .strip_prefix("Now ")
            .ok_or(format!("an unknown end: {text}"))?;
        let needs = capitalised(needs);
        let mut told = sentences(&needs)?;
        let last = told.pop().ok_or(text)?;
        let mut told = told.into_iter();
        let known = self.what_a_line_needs(told.next().ok_or(text)?)?;
        self.claim(known, text)?;
        for sentence in told {
            let known = self.exclusion(sentence)? || self.also(sentence)?;
            self.claim(known, sentence)?;
        }
        self.claim(self.signs <= 1, text)?;
        let line = self.along(text)?;
        let (hand, need) = self.wanted.ok_or(text)?;
        let mut free = self.empty_cells(line);
        free.retain(|&cell| !self.out.contains(&(cell, hand)));
        self.claim(free.len() < need, last)?;
        let none = "That leaves no cell for {hand}, so the {noun} cannot be completed";
        let few = "That leaves only {cells} for {hand}, but the {noun} needs it in {count}";
        let words = self.form(none, last).or_else(|| self.form(few, last));
        let (cells, named, noun, count) = match words.as_deref() {
            Some([Word::Hand(named), Word::Noun(noun)]) => (vec![], *named, *noun, need),
            Some(
                [
                    Word::Places(cells),
                    Word::Hand(named),
                    Word::Noun(noun),
                    Word::Count(count),
                ],
            ) => (cells.in_line(line).ok_or(last)?, *named, *noun, *count),
            _ => return Err(format!("an unknown end: {last}")),
        };
        self.claim(cells == free && named == hand, last)?;
        self.claim(noun.dir() == line.dir() && count == need, last)?;
        Ok(1)
    }

    /// A rule that the filled cells of the board break.
    fn broken_rule(&mut self, text: &str) -> Read<bool> {
        let three = "Now {line} holds {hand} three times in a row, in {span}";
        if let Some([Word::Line(line), Word::Hand(hand), Word::Places(span)]) =
            self.form(three, text).as_deref()
        {
            let cells = span.in_line(*line).ok_or(text)?;
            let held = cells.iter().all(|&cell| self.placed(cell) == Some(*hand));
            self.claim(cells.len() == 3 && held, text)?;
            return Ok(true);
        }

        let many = "Now {line} holds {hand} in {count cells}, but it may hold it in {count} only";
        if let Some(
            [
                Word::Line(line),
                Word::Hand(hand),
                Word::Count(count),
                Word::Count(quota),
            ],
        ) = self.form(many, text).as_deref()
        {
            self.claim(self.count(*line, *hand) == *count, text)?;
            self.claim(*quota == self.quota() && count > quota, text)?;
            return Ok(true);
        }

        let different = "Now the {mark} sign in {line} joins two different hands, in {places}";
        let equal = "Now the {mark} sign in {line} joins two equal hands, in {places}";
        let wins = "Now the {mark} sign in {line} is broken, in {places}: the cell in {places} \
                    should win, but its {hand} does not beat the {hand} in {places}";
        for (kind, form) in [different, equal, wins].into_iter().enumerate() {
            let found = self.form(form, text);
            let Some(
                [
                    Word::Mark(mark),
                    Word::Line(line),
                    Word::Places(cells),
                    rest @ ..,
                ],
            ) = found.as_deref()
            else {
                continue;
            };
            let [first, second] = pair(cells, *line).ok_or(text)?;
            let (edge, sign) = self.sign_between(first, second).ok_or(text)?;
            self.claim(
                edge.line() == *line && Page::mark(edge, sign) == *mark,
                text,
            )?;
            let hands = [first, second].map(|cell| self.placed(cell));
            let [Some(one_hand), Some(other_hand)] = hands else {
                return Err(format!("an end of the sign is empty: {text}"));
            };
            let holds = match (kind, sign, rest) {
                (0, Sign::Same, []) => one_hand != other_hand,
                (1, Sign::Differ, []) => one_hand == other_hand,
                (
                    2,
                    Sign::FirstWins | Sign::SecondWins,
                    [
                        Word::Places(winner),
                        Word::Hand(winning),
                        Word::Hand(losing),
                        Word::Places(loser),
                    ],
                ) => {
                    let told = [one(winner, *line), one(loser, *line)];
                    let named = match sign {
                        Sign::FirstWins => [Some(first), Some(second)],
                        _ => [Some(second), Some(first)],
                    };
                    let held = told.map(|cell| cell.and_then(|cell| self.placed(cell)));
                    told == named
                        && held == [Some(*winning), Some(*losing)]
                        && !winning.beats(*losing)
                }
                _ => false,
            };
            self.claim(holds, text)?;
            return Ok(true);
        }
        Ok(false)
    }
}

/// `text` as the start of a sentence.
fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    let first = chars.next().map(|first| first.to_ascii_uppercase());
    first.into_iter().chain(chars).collect()
}
