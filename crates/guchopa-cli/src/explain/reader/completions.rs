//! The sentences about the ways to complete a line, and about hands that are out
//! in it because another one is.
//!
//! The reader finds the ways itself: every line that keeps the rules and has
//! none of the hands that the text has shown to be out.

use std::collections::BTreeSet;

use guchopa_core::{Cell, Hand, Hands, Line};
use guchopa_solver::logic::Action;

use super::lines::after_comma;
use super::words::Word;
use super::{Page, Read};

/// What a text has said about the ways to complete a line.
#[derive(Debug, Clone, Copy)]
pub(super) struct Completion {
    ways: usize,
    /// Whether it has told the rules that leave no other way.
    rules: bool,
    /// Whether it has told what several ways have in common.
    follows: bool,
}

impl Page<'_> {
    /// Whether the text has said all that there is to say about the ways to
    /// complete the line.
    pub(super) fn is_complete(&self) -> bool {
        let told = |done: Completion| done.rules && done.follows == (done.ways > 1);
        self.completion.is_some_and(told)
    }

    /// Further hands that the way along the signs of the last sentence has shown
    /// to be out, and the ways to complete the line.
    pub(super) fn completions(&mut self, text: &str) -> Read<bool> {
        if let Some(mut rest) = text.strip_prefix("That also rules out ") {
            let line = self.along(text)?;
            let way = std::mem::take(&mut self.way);
            loop {
                let (words, after) = self.start("{hand} for {cells}", rest).ok_or(text)?;
                let [Word::Hand(hand), Word::Places(places)] = &words[..] else {
                    return Err(text.to_owned());
                };
                for cell in places.in_line(line).ok_or(text)? {
                    let item = (cell, *hand);
                    self.claim(way.contains(&item) && !self.out.contains(&item), text)?;
                    self.out.push(item);
                }
                if after.is_empty() {
                    self.cell = None;
                    return Ok(true);
                }
                rest = after_comma(after).ok_or(text)?;
            }
        }

        let forms = [
            "{line} can be completed in one way only, from left to right: {ways and}",
            "{line} can be completed in one way only, from top to bottom: {ways and}",
            "{line} can be completed in {count} ways, from left to right: {ways and}",
            "{line} can be completed in {count} ways, from top to bottom: {ways and}",
        ];
        let item = text.strip_prefix("With that, ");
        let mut found = None;
        for (kind, form) in forms.into_iter().enumerate() {
            found = found.or_else(|| Some((kind, self.form(form, item.unwrap_or(text))?)));
        }
        if let Some((kind, words)) = found {
            let (line, count, ways) = match &words[..] {
                [Word::Line(line), Word::Ways(ways)] => (*line, 1, ways),
                [Word::Line(line), Word::Count(count), Word::Ways(ways)] => (*line, *count, ways),
                _ => return Err(text.to_owned()),
            };
            self.claim(self.line.is_none_or(|known| known == line), text)?;
            self.line = Some(line);
            self.claim(item.is_some() != self.out.is_empty(), text)?;
            self.claim(matches!(line, Line::Row(_)) == (kind % 2 == 0), text)?;
            self.claim(count == ways.len() && (kind < 2) == (count == 1), text)?;
            // The text has told everything that is out in the line.
            let empty = self.empty_cells(line);
            let out = self.all_that_is_out();
            let mut told = empty.iter().flat_map(|&cell| {
                let is_out = out[cell.index(self.size())];
                Hand::ALL.map(|hand| !is_out[hand.index()] || self.out.contains(&(cell, hand)))
            });
            self.claim(told.all(|told| told), text)?;
            self.claim(*ways == self.every_completion(line), text)?;
            self.shown_by(line, ways);
            self.completion = Some(Completion {
                ways: ways.len(),
                rules: false,
                follows: false,
            });
            return Ok(true);
        }

        let limits = [
            (
                "These are all the ways to fill the {noun} without breaking a rule: ",
                false,
                false,
            ),
            (
                "These are all the ways to fill the {noun} without a hand that is out and without \
                 breaking a rule: ",
                false,
                true,
            ),
            (
                "Every other way to fill the {noun} breaks a rule: ",
                true,
                false,
            ),
            (
                "Every other way to fill the {noun} uses a hand that is out or breaks a rule: ",
                true,
                true,
            ),
        ];
        for (form, single, outs) in limits {
            let Some((words, rules)) = self.start(form, text) else {
                continue;
            };
            let line = self.along(text)?;
            self.claim(
                matches!(words[..], [Word::Noun(n)] if n.dir() == line.dir()),
                text,
            )?;
            self.claim(outs != self.out.is_empty(), text)?;
            self.rules_of(line, rules, text)?;
            let completion = self.completion.as_mut().ok_or(text)?;
            let right = !completion.rules && (completion.ways == 1) == single;
            completion.rules = true;
            self.claim(right, text)?;
            return Ok(true);
        }

        let follows = [
            (
                "A cell that holds the same hand in all of them is certain",
                true,
                false,
            ),
            (
                "A hand that a cell holds in none of them is out there",
                false,
                true,
            ),
            (
                "A cell that holds the same hand in all of them is certain, \
                 and a hand that a cell holds in none of them is out there",
                true,
                true,
            ),
        ];
        for (form, places, out) in follows {
            if self.form(form, text).is_some() {
                let places_one = |action: &Action| matches!(action, Action::Place { .. });
                let any = self.shown.iter().any(places_one);
                let all = self.shown.iter().all(places_one);
                self.claim(any == places && all != out, text)?;
                let completion = self.completion.as_mut().ok_or(text)?;
                let right = !completion.follows && completion.ways > 1;
                completion.follows = true;
                self.claim(right, text)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The rules that every completion of `line` keeps: how often it needs each
    /// hand and the signs at its empty cells, all of them, and the ban on three
    /// in a row.
    fn rules_of(&mut self, line: Line, rules: &str, text: &str) -> Read<()> {
        let end = ", and no three equal hands may stand in a row";
        let rules = rules.strip_suffix(end).ok_or(text)?;
        let (words, mut rest) = self.start("the {noun} needs ", rules).ok_or(text)?;
        self.claim(
            matches!(words[..], [Word::Noun(n)] if n.dir() == line.dir()),
            text,
        )?;
        let mut needs = Vec::new();
        while let Some((words, after)) = self.start("{count} more {hand}", rest) {
            let [Word::Count(count), Word::Hand(hand)] = words[..] else {
                return Err(text.to_owned());
            };
            needs.push((hand, count));
            rest = after
                .strip_prefix(" and ")
                .or_else(|| after.strip_prefix(", "))
                .unwrap_or(after);
        }
        let needed = Hand::ALL.map(|hand| (hand, self.quota() - self.count(line, hand)));
        let needed = needed.into_iter().filter(|(_, count)| *count > 0);
        self.claim(needed.eq(needs), text)?;

        let mut told: BTreeSet<(usize, &str)> = BTreeSet::new();
        let mut kinds: Vec<&str> = Vec::new();
        while !rest.is_empty() {
            let forms = [
                "an {mark} sign joins the cells in {places}",
                "a {mark} sign joins the cells in {places}",
                "{mark} signs join the cells in {places}",
            ];
            let mut found = None;
            for (kind, form) in forms.into_iter().enumerate() {
                found = found.or_else(|| Some((kind, self.start(form, rest)?)));
            }
            let (kind, (words, mut after)) = found.ok_or(format!("an unknown rule: {rest}"))?;
            let [Word::Mark(mark), Word::Places(places)] = &words[..] else {
                return Err(text.to_owned());
            };
            self.claim(kind == 2 || (kind == 0) == matches!(*mark, "=" | "x"), text)?;
            self.claim(!kinds.contains(mark), text)?;
            kinds.push(mark);
            let mut joined = vec![places.clone()];
            loop {
                let next = after
                    .strip_prefix(" and in ")
                    .or_else(|| after.strip_prefix(", in "));
                let Some((words, next)) = next.and_then(|next| self.start("{places}", next)) else {
                    break;
                };
                let [Word::Places(places)] = &words[..] else {
                    return Err(text.to_owned());
                };
                joined.push(places.clone());
                after = next;
            }
            self.claim((kind == 2) == (joined.len() > 1), text)?;
            for places in joined {
                let cells = places.in_line(line).ok_or(text)?;
                let (edge, sign) = match cells[..] {
                    [one, other] => self.sign_between(one, other).ok_or(text)?,
                    _ => return Err(text.to_owned()),
                };
                self.claim(Page::mark(edge, sign) == *mark, text)?;
                self.claim(told.insert((edge.index(self.size()), mark)), text)?;
            }
            rest = after.strip_prefix(", ").unwrap_or(after);
        }
        let open = line.edges(self.size()).filter(|&edge| {
            let is_open = self.is_empty(edge.first()) || self.is_empty(edge.second());
            is_open && self.puzzle.signs().get(edge).is_some()
        });
        self.claim(open.count() == told.len(), text)
    }

    /// Every way to fill `line` that keeps the rules and has none of the hands
    /// that the text has shown to be out, rock before paper before scissors.
    fn every_completion(&self, line: Line) -> Vec<Vec<Hand>> {
        let cells: Vec<Cell> = line.cells(self.size()).collect();
        let mut out = Vec::new();
        self.complete(&cells, &mut Vec::new(), &mut out);
        out
    }

    fn complete(&self, cells: &[Cell], hands: &mut Vec<Hand>, out: &mut Vec<Vec<Hand>>) {
        let at = hands.len();
        let Some(&cell) = cells.get(at) else {
            out.push(hands.clone());
            return;
        };
        for hand in Hand::ALL {
            let agrees = match self.placed(cell) {
                Some(placed) => placed == hand,
                None => !self.out.contains(&(cell, hand)),
            };
            let room = hands.iter().filter(|&&other| other == hand).count() < self.quota();
            let third = at > 1 && hands[at - 1] == hand && hands[at - 2] == hand;
            let sign = at.checked_sub(1).and_then(|before| {
                let (_, sign) = self.sign_between(cells[before], cell)?;
                Some(sign.allows(hands[before], hand, Hands::Three))
            });
            if agrees && room && !third && sign != Some(false) {
                hands.push(hand);
                self.complete(cells, hands, out);
                hands.pop();
            }
        }
    }

    /// What the completions `ways` of `line` say about its empty cells.
    fn shown_by(&mut self, line: Line, ways: &[Vec<Hand>]) {
        for (at, cell) in line.cells(self.size()).enumerate() {
            if !self.is_empty(cell) {
                continue;
            }
            let held = |hand: &Hand| ways.iter().any(|hands| hands[at] == *hand);
            let left: Vec<Hand> = Hand::ALL.into_iter().filter(held).collect();
            if let [hand] = left[..] {
                self.shown.push(Action::Place { cell, hand });
                continue;
            }
            let gone = Hand::ALL.into_iter().filter(|hand| !left.contains(hand));
            for hand in gone.filter(|&hand| !self.out.contains(&(cell, hand))) {
                self.shown.push(Action::Eliminate { cell, hand });
            }
        }
    }
}
