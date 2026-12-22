//! The sentences of the reasons of one cell and of one hand: a sign, what a
//! line needs and what is left, and those of the what-if.

use guchopa_core::{Hand, Sign};
use guchopa_solver::logic::Action;

use super::words::Word;
use super::{Page, Read, one, pair};

impl Page<'_> {
    /// The two sentences about a sign with one filled end.
    pub(super) fn sign(&mut self, text: &str) -> Read<bool> {
        let same = "In {line}, an {mark} sign joins {cells}: they hold the same hand";
        let wins = "In {line}, a {mark} sign joins {cells}: the one in {places} wins";
        let found = self.form(same, text).or_else(|| self.form(wins, text));
        if let Some(
            [
                Word::Line(line),
                Word::Mark(mark),
                Word::Places(cells),
                rest @ ..,
            ],
        ) = found.as_deref()
        {
            let cells = pair(cells, *line).ok_or(text)?;
            let (edge, sign) = self.sign_between(cells[0], cells[1]).ok_or(text)?;
            self.claim(edge.line() == *line, text)?;
            self.claim(Page::mark(edge, sign) == *mark, text)?;
            let winner = match rest {
                [Word::Places(winner)] => Some(one(winner, *line).ok_or(text)?),
                _ => None,
            };
            let named = match sign {
                Sign::Same => None,
                Sign::FirstWins => Some(edge.first()),
                Sign::SecondWins => Some(edge.second()),
                Sign::Differ => return Err(format!("the sign fixes no hand: {text}")),
            };
            self.claim(winner == named, text)?;
            self.edge = Some((edge, winner));
            return Ok(true);
        }

        let beats = "{cells} holds {hand}, and {hand} beats {hand}";
        let found = self
            .form(beats, text)
            .or_else(|| self.form("{cells} holds {hand}", text));
        let Some([Word::Places(from), Word::Hand(hand), rest @ ..]) = found.as_deref() else {
            return Ok(false);
        };
        let (edge, winner) = self.edge.ok_or(text)?;
        let from = one(from, edge.line()).ok_or(text)?;
        let to = if edge.first() == from {
            edge.second()
        } else {
            edge.first()
        };
        self.claim([edge.first(), edge.second()].contains(&from), text)?;
        self.claim(self.placed(from) == Some(*hand), text)?;
        self.claim(self.is_empty(to), text)?;
        let follows = match rest {
            [Word::Hand(stronger), Word::Hand(weaker)] => {
                self.claim(stronger.beats(*weaker), text)?;
                let wins = winner == Some(from);
                self.claim(*hand == if wins { *stronger } else { *weaker }, text)?;
                if wins { *weaker } else { *stronger }
            }
            _ => {
                self.claim(winner.is_none(), text)?;
                *hand
            }
        };
        self.claim(self.answer(from, to, *hand) == Some(follows), text)?;
        self.shown.push(Action::Place {
            cell: to,
            hand: follows,
        });
        Ok(true)
    }

    /// How often a line holds a hand and needs it.
    pub(super) fn what_a_line_needs(&mut self, text: &str) -> Read<bool> {
        let none = "{line} holds no {hand} yet and needs it in {count cells}";
        let some = "{line} holds {hand} in {count cells} and needs it in {count} more";
        let (line, hand, count, need) =
            if let Some([Word::Line(line), Word::Hand(hand), Word::Count(need)]) =
                self.form(none, text).as_deref()
            {
                (*line, *hand, 0, *need)
            } else if let Some(
                [
                    Word::Line(line),
                    Word::Hand(hand),
                    Word::Count(count),
                    Word::Count(need),
                ],
            ) = self.form(some, text).as_deref()
            {
                self.claim(*count > 0, text)?;
                (*line, *hand, *count, *need)
            } else {
                return Ok(false);
            };
        self.claim(self.count(line, hand) == count, text)?;
        self.claim(need > 0 && count + need == self.quota(), text)?;
        self.line = Some(line);
        self.wanted = Some((hand, need));
        Ok(true)
    }

    /// What is left for a cell or for a line.
    pub(super) fn what_is_left(&mut self, text: &str) -> Read<bool> {
        if let Some([Word::Hand(hand)]) = self.form("That leaves {hand}", text).as_deref() {
            let cell = self.cell.ok_or(text)?;
            let left = |other: &Hand| !self.out.contains(&(cell, *other));
            let left: Vec<Hand> = Hand::ALL.into_iter().filter(left).collect();
            self.claim(left == [*hand], text)?;
            self.shown.push(Action::Place { cell, hand: *hand });
            return Ok(true);
        }

        let forms = [
            "That leaves only {cells} for {hand}, as many as the {noun} needs",
            "That leaves only {cells} for {hand}",
            "Only {cells} are empty, as many as the {noun} needs",
            "Only {cells} is empty",
        ];
        let mut found = None;
        for form in forms {
            found = found.or_else(|| self.form(form, text));
        }
        let Some([Word::Places(cells), rest @ ..]) = found.as_deref() else {
            return Ok(false);
        };
        let line = self.line.ok_or(text)?;
        let (hand, need) = self.wanted.ok_or(text)?;
        let cells = cells.in_line(line).ok_or(text)?;
        for word in rest {
            let fits = match word {
                Word::Hand(named) => *named == hand,
                Word::Noun(noun) => noun.dir() == line.dir() && cells.len() > 1,
                _ => false,
            };
            self.claim(fits, text)?;
        }
        // Without a word about the hand, no cell has been ruled out.
        let mut left = self.empty_cells(line);
        if rest.iter().any(|word| matches!(word, Word::Hand(_))) {
            self.claim(!self.out.is_empty(), text)?;
            left.retain(|&cell| !self.out.contains(&(cell, hand)));
        }
        self.claim(cells == left && cells.len() == need, text)?;
        let fill = cells.into_iter().map(|cell| Action::Place { cell, hand });
        self.shown.extend(fill);
        Ok(true)
    }

    /// The sentences of the what-if, which is told in short.
    pub(super) fn in_short(&mut self, text: &str) -> Read<bool> {
        if self
            .form("What that forces ends in a contradiction", text)
            .is_some()
        {
            return Ok(true);
        }

        let supposed = "Suppose {cell} holds {hand}";
        if let Some([Word::Cell(cell), Word::Hand(hand)]) = self.form(supposed, text).as_deref() {
            self.claim(self.is_empty(*cell), text)?;
            if let Some(solution) = self.solution {
                self.claim(solution.get(*cell) != *hand, text)?;
            }
            return Ok(true);
        }

        Ok(false)
    }
}
