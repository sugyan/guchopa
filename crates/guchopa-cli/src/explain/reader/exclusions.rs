//! The sentences about a hand that a cell cannot hold: the certificate is
//! followed on the board, along the signs that it names, to what stops the
//! hand.

use guchopa_core::{Cell, Hand, Line, Sign};

use super::lines::after_comma;
use super::words::{Places, Word};
use super::{Page, Read, one, pair};

impl Page<'_> {
    /// A hand that a cell cannot hold, with the certificate.
    pub(super) fn exclusion(&mut self, text: &str) -> Read<bool> {
        let Some((title, why)) = text.split_once(": ") else {
            return Ok(false);
        };
        let (cells, hand) = if let Some([Word::Cell(cell), Word::Hand(hand)]) =
            self.form("{cell} cannot be {hand}", title).as_deref()
        {
            (vec![*cell], *hand)
        } else if let Some([Word::Places(places), Word::Hand(hand)]) =
            self.form("{cells} cannot be {hand}", title).as_deref()
        {
            (self.cells_of(places, text)?, *hand)
        } else if let Some([Word::Line(line), Word::Places(places), Word::Hand(hand)]) = self
            .form("In {line}, {cells} cannot be {hand}", title)
            .as_deref()
        {
            // The first sentence of a text can name the line for the others.
            self.claim(self.line.is_none(), text)?;
            self.line = Some(*line);
            (self.cells_of(places, text)?, *hand)
        } else if let Some([Word::Hand(hand)]) = self.form("It cannot be {hand}", title).as_deref()
        {
            (vec![self.cell.ok_or(text)?], *hand)
        } else {
            return Ok(false);
        };
        self.fresh.clear();
        self.way.clear();
        for &cell in &cells {
            self.claim(
                self.is_empty(cell) && !self.out.contains(&(cell, hand)),
                text,
            )?;
            if cells.len() == 1 {
                self.certificate(cell, hand, why)?;
            } else {
                self.shared(cell, hand, why)?;
            }
            if let Some(solution) = self.solution {
                self.claim(solution.get(cell) != hand, text)?;
            }
            self.out.push((cell, hand));
            self.fresh.push((cell, hand));
        }
        self.cell = match cells[..] {
            [cell] => Some(cell),
            _ => None,
        };
        Ok(true)
    }

    /// The cells of `{cells} cannot be ...` where a line is named for them, or
    /// was before.
    fn cells_of(&self, places: &Places, text: &str) -> Read<Vec<Cell>> {
        let cells = places.in_line(self.along(text)?);
        cells.ok_or(format!("no cells of the line: {text}"))
    }

    /// Further hands that the way along the signs of the last sentence has shown
    /// to be out.
    pub(super) fn also(&mut self, text: &str) -> Read<bool> {
        let Some(mut rest) = text.strip_prefix("That also rules out ") else {
            return Ok(false);
        };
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

    /// Holds what a sentence says of several cells at once to one of them. No
    /// sign can lead on from all of them.
    fn shared(&mut self, cell: Cell, hand: Hand, why: &str) -> Read<()> {
        if let Some([Word::Hand(named)]) = self.form("their notes leave {hand} out", why).as_deref()
        {
            let note = self.board.note(cell);
            let shows = !note.is_empty() && !note.contains(hand);
            return self.claim(*named == hand && shows, why);
        }
        self.claim(!why.starts_with("its note"), why)?;
        self.barrier(&[cell], hand, why)
    }

    /// Follows `why` from `cell`, where `hand` is tried, along the signs to
    /// the place where it breaks.
    fn certificate(&mut self, cell: Cell, hand: Hand, why: &str) -> Read<()> {
        let Some(path) = why.strip_prefix("if it were, ") else {
            return self.barrier(&[cell], hand, why);
        };
        let (path, end) = path.rsplit_once("; but ").ok_or(why)?;
        let mut way = vec![cell];
        let mut hand = hand;
        for (index, sign) in path.split("; ").enumerate() {
            let sign = match index {
                0 => sign,
                _ => sign.strip_prefix("then ").ok_or(why)?,
            };
            let forms = [
                "the {mark} sign to {cell} would ask for {hand} there as well",
                "the {mark} sign to {cell} would ask for {hand} there, which beats {hand}",
                "the {mark} sign to {cell} would ask for {hand} there, which loses to {hand}",
            ];
            let mut found = None;
            for (kind, form) in forms.into_iter().enumerate() {
                found = found.or_else(|| Some((kind, self.form(form, sign)?)));
            }
            let (kind, found) = found.ok_or(format!("an unknown sign: {sign}"))?;
            let [
                Word::Mark(mark),
                Word::Cell(to),
                Word::Hand(asked),
                rest @ ..,
            ] = &found[..]
            else {
                return Err(sign.to_owned());
            };
            let from = way[way.len() - 1];
            let (edge, drawn) = self.sign_between(from, *to).ok_or(sign)?;
            self.claim(Page::mark(edge, drawn) == *mark, sign)?;
            self.claim(self.is_empty(*to), sign)?;
            self.claim(self.answer(from, *to, hand) == Some(*asked), sign)?;
            let relation = match (kind, rest) {
                (0, []) => *asked == hand,
                (1, [Word::Hand(other)]) => *other == hand && asked.beats(hand),
                (2, [Word::Hand(other)]) => *other == hand && hand.beats(*asked),
                _ => false,
            };
            self.claim(relation, sign)?;
            way.push(*to);
            self.way.push((*to, *asked));
            hand = *asked;
        }
        self.signs = self.signs.max(way.len() - 1);
        self.barrier(&way, hand, end)
    }

    /// What stops `hand` in the last cell of `way`, which starts at the
    /// cell of the sentence and follows the signs.
    fn barrier(&mut self, way: &[Cell], hand: Hand, text: &str) -> Read<()> {
        let cell = way[way.len() - 1];
        let before = way.len().checked_sub(2).map(|index| way[index]);

        let form = match before {
            None => "its note leaves {hand} out",
            Some(_) => "the note of that cell leaves {hand} out",
        };
        if let Some([Word::Hand(named)]) = self.form(form, text).as_deref() {
            let note = self.board.note(cell);
            let shows = !note.is_empty() && !note.contains(hand);
            return self.claim(*named == hand && shows, text);
        }

        let full = "{line} already holds {hand} in {count cells}, as many as a {noun} may hold";
        let over = "{line} already holds {hand} in {count cells}, more than a {noun} may hold";
        for (form, exact) in [(full, true), (over, false)] {
            if let Some(
                [
                    Word::Line(line),
                    Word::Hand(named),
                    Word::Count(count),
                    Word::Noun(noun),
                ],
            ) = self.form(form, text).as_deref()
            {
                self.claim(*named == hand && line.position(cell).is_some(), text)?;
                self.claim(self.count(*line, hand) == *count, text)?;
                let quota = self.quota();
                let enough = if exact {
                    *count == quota
                } else {
                    *count > quota
                };
                self.claim(enough, text)?;
                return self.claim(line.dir() == noun.dir(), text);
            }
        }

        let beside = "in {line}, {cells} both hold {hand}, \
                      and a third {hand} next to them would make three in a row";
        let between = "in {line}, {cells} both hold {hand}, \
                       and a third {hand} between them would make three in a row";
        for (form, is_between) in [(beside, false), (between, true)] {
            if let Some(
                [
                    Word::Line(line),
                    Word::Places(cells),
                    Word::Hand(named),
                    Word::Hand(third),
                ],
            ) = self.form(form, text).as_deref()
            {
                let [first, second] = pair(cells, *line).ok_or(text)?;
                self.claim([*named, *third] == [hand; 2], text)?;
                let held = [first, second].map(|cell| self.placed(cell));
                self.claim(held == [Some(hand); 2], text)?;
                let middle = consecutive(*line, [first, second, cell]).ok_or(text)?;
                return self.claim((middle == cell) == is_between, text);
            }
        }

        let form = match before {
            None => {
                "the {mark} sign to {cell} asks for different hands, \
                 and that cell already holds {hand}"
            }
            Some(_) => {
                "the {mark} sign from there to {cell} asks for different hands, \
                 and that cell already holds {hand}"
            }
        };
        if let Some([Word::Mark("x"), Word::Cell(other), Word::Hand(named)]) =
            self.form(form, text).as_deref()
        {
            let sign = self.sign_between(cell, *other).map(|(_, sign)| sign);
            self.claim(sign == Some(Sign::Differ), text)?;
            return self.claim(*named == hand && self.placed(*other) == Some(hand), text);
        }

        // The last sign of the way is an `=`, and the two cells that it
        // joins would both hold the hand.
        let together = |page: &Self| {
            let before = before?;
            let (edge, sign) = page.sign_between(before, cell)?;
            (sign == Sign::Same).then(|| (edge.line(), before))
        };
        let room = "{line} has no room for two more: \
                    it holds {hand} in {count cells} and may hold it in {count}";
        if let Some(
            [
                Word::Line(line),
                Word::Hand(named),
                Word::Count(count),
                Word::Count(quota),
            ],
        ) = self.form(room, text).as_deref()
        {
            let (along, _) = together(self).ok_or(text)?;
            self.claim(*named == hand && *line == along, text)?;
            self.claim(self.count(*line, hand) == *count, text)?;
            return self.claim(*quota == self.quota() && count + 2 > *quota, text);
        }
        let capped = "in {line}, {span} would then hold {hand} three times in a row, \
                      because the cell in {places} holds it already";
        if let Some(
            [
                Word::Line(line),
                Word::Places(span),
                Word::Hand(named),
                Word::Places(cap),
            ],
        ) = self.form(capped, text).as_deref()
        {
            let (along, before) = together(self).ok_or(text)?;
            self.claim(*named == hand && *line == along, text)?;
            let cap = one(cap, *line).ok_or(text)?;
            self.claim(self.placed(cap) == Some(hand), text)?;
            consecutive(*line, [cap, before, cell]).ok_or(text)?;
            let mut three = [cap, before, cell];
            three.sort_unstable_by_key(|&cell| line.position(cell));
            return self.claim(span.in_line(*line).as_deref() == Some(&three[..]), text);
        }
        Err(format!("an unknown certificate: {text}"))
    }

    /// Every hand that an empty cell cannot hold, as far as the board shows it: a
    /// line has it often enough, it would be a third in a row or equal across an
    /// `x`, an `=` pair has no room for it, or a sign asks for a hand behind it
    /// that is out there. What a note leaves out counts only where the text says
    /// so: the solver concludes nothing from a note that it cannot confirm.
    ///
    /// The answer tells for every hand of every cell, in row-major order,
    /// whether it is out.
    pub(super) fn all_that_is_out(&self) -> Vec<[bool; 3]> {
        let n = self.size();
        let mut out = vec![[false; 3]; Cell::count(n)];
        for (cell, hand) in &self.out {
            out[cell.index(n)][hand.index()] = true;
        }
        for line in Line::all(n) {
            let cells: Vec<Cell> = line.cells(n).collect();
            let held: Vec<Option<Hand>> = cells.iter().map(|&cell| self.placed(cell)).collect();
            for hand in Hand::ALL {
                let mut rule_out = |at: usize| out[cells[at].index(n)][hand.index()] = true;
                let holds = |at: usize| held[at] == Some(hand);
                let count = (0..held.len()).filter(|&at| holds(at)).count();
                if count >= self.quota() {
                    (0..held.len()).for_each(&mut rule_out);
                }
                for at in 2..held.len() {
                    if (at - 2..=at).filter(|&at| holds(at)).count() == 2 {
                        (at - 2..=at).for_each(&mut rule_out);
                    }
                }
                for at in 1..held.len() {
                    let ends = [at - 1, at];
                    let breaks = match self.puzzle.signs().get(line.edge(at as u8 - 1)) {
                        Some(Sign::Differ) => ends.into_iter().filter(|&at| holds(at)).count() == 1,
                        Some(Sign::Same) if ends.iter().all(|&at| held[at].is_none()) => {
                            count + 2 > self.quota()
                                || (at > 1 && holds(at - 2))
                                || (at + 1 < held.len() && holds(at + 1))
                        }
                        _ => false,
                    };
                    if breaks {
                        ends.into_iter().for_each(&mut rule_out);
                    }
                }
            }
        }

        // The signs that tie two empty cells, from either end, with what each
        // hand asks for at the other one.
        let mut ties: Vec<(usize, usize, [usize; 3])> = Vec::new();
        for (edge, _) in self.puzzle.signs().placed() {
            for (from, to) in [(edge.first(), edge.second()), (edge.second(), edge.first())] {
                if self.is_empty(from) && self.is_empty(to) {
                    let asked = Hand::ALL.map(|hand| self.answer(from, to, hand));
                    if let [Some(rock), Some(paper), Some(scissors)] = asked {
                        let asked = [rock, paper, scissors].map(Hand::index);
                        ties.push((from.index(n), to.index(n), asked));
                    }
                }
            }
        }
        loop {
            let mut more = false;
            for (from, to, asked) in &ties {
                for hand in 0..3 {
                    if out[*to][asked[hand]] && !out[*from][hand] {
                        out[*from][hand] = true;
                        more = true;
                    }
                }
            }
            if !more {
                return out;
            }
        }
    }
}

/// The middle one of three cells that stand in a row in `line`, or `None`
/// when they do not.
fn consecutive(line: Line, cells: [Cell; 3]) -> Option<Cell> {
    let mut at = Vec::new();
    for cell in cells {
        at.push(line.position(cell)?);
    }
    at.sort_unstable();
    (at[1] == at[0] + 1 && at[2] == at[1] + 1).then(|| line.cell(at[1]))
}
