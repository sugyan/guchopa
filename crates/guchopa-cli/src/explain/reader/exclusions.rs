//! The sentences about a hand that a cell cannot hold: the certificate is
//! followed on the board, along the signs that it names, to what stops the
//! hand.

use guchopa_core::{Cell, Hand, Line, Sign};

use super::words::Word;
use super::{Page, Read, one, pair};

impl Page<'_> {
    /// A hand that a cell cannot hold, with the certificate.
    pub(super) fn exclusion(&mut self, text: &str) -> Read<bool> {
        let Some((title, why)) = text.split_once(": ") else {
            return Ok(false);
        };
        let (cell, hand) = if let Some([Word::Cell(cell), Word::Hand(hand)]) =
            self.form("{cell} cannot be {hand}", title).as_deref()
        {
            (*cell, *hand)
        } else if let Some([Word::Places(places), Word::Hand(hand)]) =
            self.form("{cells} cannot be {hand}", title).as_deref()
        {
            let line = self.line.ok_or(text)?;
            (one(places, line).ok_or(text)?, *hand)
        } else if let Some([Word::Hand(hand)]) = self.form("It cannot be {hand}", title).as_deref()
        {
            (self.cell.ok_or(text)?, *hand)
        } else {
            return Ok(false);
        };
        self.claim(self.is_empty(cell), text)?;
        self.certificate(cell, hand, why)?;
        if let Some(solution) = self.solution {
            self.claim(solution.get(cell) != hand, text)?;
        }
        self.cell = Some(cell);
        self.out.push((cell, hand));
        Ok(true)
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
