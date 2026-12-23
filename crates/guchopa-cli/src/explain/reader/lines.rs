//! The sentences about one hand in a whole line: the groups of cells that signs
//! tie together with the ways to fill them, what is out, what a count or the
//! choices for the hand rule out, and what is left.
//!
//! The reader finds the groups and the choices itself, from the board and from
//! the hands that the text has shown to be out, by trying out every one. Every
//! list of a text has to be the whole list, and every number the one that is
//! counted here.

use guchopa_core::{Cell, Hand, Line, Sign};
use guchopa_solver::logic::Action;

use super::words::{Places, Word};
use super::{Page, Read};

/// Empty neighbours of a line of which each decides the next through a sign, or
/// an empty cell by itself.
#[derive(Debug)]
struct Group {
    cells: Vec<Cell>,
    ways: [Way; 3],
    /// Whether the text has named the group with its ways.
    named: bool,
    /// Whether the text has said what is left for it.
    left: bool,
}

/// One of the three ways to fill a group.
#[derive(Debug)]
struct Way {
    hands: Vec<Hand>,
    state: State,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Possible,
    /// It has a hand that cannot be in its cell.
    Out,
    /// A count or the choices for a hand have ruled it out.
    Refuted,
}

/// What a text about the groups of a line has said so far.
#[derive(Debug, Default)]
pub(super) struct Tally {
    groups: Vec<Group>,
    /// The choices of cells for the hand, once the text has listed them.
    fits: Vec<Vec<Cell>>,
    /// Whether the text has said what is wrong with the other choices, if there
    /// are any.
    others: bool,
    /// The choices of the list of which it has said that an `x` sign forbids them.
    forbidden: Vec<Vec<Cell>>,
    /// Whether the text speaks of the ways of groups.
    counts: bool,
    /// Whether everything that is out from the start was told when the text began
    /// to count.
    checked: bool,
}

/// What can be wrong with a choice of cells for a hand.
#[derive(Debug, Default, PartialEq, Eq)]
struct Faults {
    /// It takes a cell by itself that cannot hold the hand.
    takes: bool,
    /// It lacks a cell by itself that cannot hold another hand.
    lacks: bool,
    /// The groups that it goes with in none of the ways that are left.
    breaks: Vec<usize>,
    /// It makes three in a row.
    three: bool,
}

impl Faults {
    fn are_there(&self) -> bool {
        *self != Faults::default()
    }
}

/// How a text counts what the empty cells bring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bound {
    Exactly,
    AtLeast,
    AtMost,
}

impl Group {
    /// The ways that were possible from the start. What a count or the choices
    /// have ruled out is one of them: each such sentence counts from the start.
    fn open(&self) -> impl Iterator<Item = &Way> {
        self.ways.iter().filter(|way| way.state != State::Out)
    }

    /// How many cells hold `hand` in each of these.
    fn counts(&self, hand: Hand) -> impl Iterator<Item = usize> {
        self.open().map(move |way| way.count(hand))
    }

    /// The number of the way with these hands.
    fn position(&self, hands: &[Hand]) -> Option<usize> {
        self.ways.iter().position(|way| way.hands == hands)
    }
}

impl Way {
    fn count(&self, hand: Hand) -> usize {
        self.hands.iter().filter(|&&other| other == hand).count()
    }
}

impl Page<'_> {
    /// Finds the groups of the line when the text first speaks of one, and
    /// brings what is out up to date.
    fn find_groups(&mut self, text: &str) -> Read<()> {
        let line = self.along(text)?;
        self.tally.counts = true;
        if self.tally.groups.is_empty() {
            let mut runs: Vec<Vec<Cell>> = Vec::new();
            for cell in self.empty_cells(line) {
                let tied = runs.last_mut().filter(|run| {
                    let before = run[run.len() - 1];
                    self.answer(before, cell, Hand::Rock).is_some()
                });
                match tied {
                    Some(run) => run.push(cell),
                    None => runs.push(vec![cell]),
                }
            }
            for cells in runs {
                let ways = Hand::ALL.map(|first| {
                    let mut hands = vec![first];
                    for pair in cells.windows(2) {
                        let hand = hands[hands.len() - 1];
                        let next = self.answer(pair[0], pair[1], hand);
                        hands.push(next.expect("a sign ties the two"));
                    }
                    Way {
                        hands,
                        state: State::Possible,
                    }
                });
                self.tally.groups.push(Group {
                    cells,
                    ways,
                    named: false,
                    left: false,
                });
            }
        }
        // A cell by itself needs no word about its ways: they are its hands.
        for group in self.tally.groups.iter_mut().filter(|g| g.cells.len() == 1) {
            for way in &mut group.ways {
                if self.out.contains(&(group.cells[0], way.hands[0])) {
                    way.state = State::Out;
                }
            }
        }
        Ok(())
    }

    /// The number of the group of these cells.
    fn group(&self, places: &Places, text: &str) -> Read<usize> {
        let cells = places.in_line(self.along(text)?).ok_or(text)?;
        let found = self.tally.groups.iter().position(|g| g.cells == cells);
        found.ok_or(format!("no group of cells: {text}"))
    }

    /// The numbers of the groups that these cells are by themselves.
    fn lone(&self, places: &Places, text: &str) -> Read<Vec<usize>> {
        let cells = places.in_line(self.along(text)?).ok_or(text)?;
        let number = |cell: &Cell| {
            let mut groups = self.tally.groups.iter();
            groups.position(|group| group.cells == [*cell])
        };
        let found: Option<Vec<usize>> = cells.iter().map(number).collect();
        found.ok_or(format!("the cell is in a group: {text}"))
    }

    /// Sets the state of ways of a group, which have to be possible and listed in
    /// their order.
    fn set(&mut self, group: usize, ways: &[Vec<Hand>], state: State, text: &str) -> Read<()> {
        let mut before = None;
        for hands in ways {
            let at = self.tally.groups[group].position(hands).ok_or(text)?;
            self.claim(before < Some(at), text)?;
            before = Some(at);
            let way = &mut self.tally.groups[group].ways[at];
            let was = std::mem::replace(&mut way.state, state);
            self.claim(was == State::Possible, text)?;
        }
        Ok(())
    }

    /// The group that signs tie together, with its ways, and the ways that
    /// fall with a hand.
    pub(super) fn groups(&mut self, text: &str) -> Read<bool> {
        let forms = [
            "A sign ties the empty cells in {group} together: from left to right they are {ways or}",
            "A sign ties the empty cells in {group} together: from top to bottom they are {ways or}",
            "A sign ties the empty cells in {group} together: they are {ways or}",
            "Signs tie the empty cells in {group} together: from left to right they are {ways or}",
            "Signs tie the empty cells in {group} together: from top to bottom they are {ways or}",
            "Signs tie the empty cells in {group} together: they are {ways or}",
        ];
        for (kind, form) in forms.into_iter().enumerate() {
            let found = self.form(form, text);
            let Some([Word::Places(places), Word::Ways(ways)]) = found.as_deref() else {
                continue;
            };
            self.find_groups(text)?;
            let at = self.group(places, text)?;
            let group = &self.tally.groups[at];
            let several = group.cells.len() > 2;
            let whole = group.ways.iter().map(|way| &way.hands).eq(ways);
            let first = self.tally.groups.iter().all(|group| !group.named);
            self.claim(several == (kind >= 3) && whole, text)?;
            self.claim(self.tally.groups[at].cells.len() > 1, text)?;
            // The first group tells how the hands are read.
            let read = match self.along(text)? {
                _ if !first => 2,
                Line::Row(_) => 0,
                Line::Col(_) => 1,
            };
            self.claim(kind % 3 == read, text)?;
            let named = std::mem::replace(&mut self.tally.groups[at].named, true);
            self.claim(!named, text)?;
            return Ok(true);
        }

        let Some((words, mut rest)) = self.start("That rules out {ways and} in {group}", text)
        else {
            return Ok(false);
        };
        self.find_groups(text)?;
        self.cell = None;
        let fresh = std::mem::take(&mut self.fresh);
        let mut words = words;
        loop {
            let [Word::Ways(ways), Word::Places(places)] = &words[..] else {
                return Err(text.to_owned());
            };
            let at = self.group(places, text)?;
            self.claim(self.tally.groups[at].named, text)?;
            for hands in ways {
                let mut held = self.tally.groups[at].cells.iter().zip(hands);
                let falls = held.any(|(&cell, &hand)| fresh.contains(&(cell, hand)));
                self.claim(falls, text)?;
            }
            self.set(at, ways, State::Out, text)?;
            if rest.is_empty() {
                break;
            }
            let next = after_comma(rest).ok_or(text)?;
            (words, rest) = self.start("{ways and} in {group}", next).ok_or(text)?;
        }
        Ok(true)
    }

    /// Whether the text has told everything that is out in the groups before it
    /// counts.
    fn outs_are_told(&mut self, text: &str) -> Read<()> {
        if std::mem::replace(&mut self.tally.checked, true) {
            return Ok(());
        }
        self.find_groups(text)?;
        let out = self.all_that_is_out();
        for group in &self.tally.groups {
            if group.cells.len() > 1 && !group.named {
                return Err(format!("a group has no name: {group:?}: {text}"));
            }
            for way in &group.ways {
                let mut held = group.cells.iter().zip(&way.hands);
                let is_out = held.any(|(cell, hand)| out[cell.index(self.size())][hand.index()]);
                if is_out != (way.state == State::Out) {
                    return Err(format!("not all that is out is told: {way:?}: {text}"));
                }
            }
        }
        self.reader.claims += 1;
        Ok(())
    }

    /// A way that the count of the line rules out.
    pub(super) fn miscount(&mut self, text: &str) -> Read<bool> {
        if !text.starts_with("With ") || text.starts_with("With that, ") {
            return Ok(false);
        }
        self.outs_are_told(text)?;
        let line = self.along(text)?;
        let (hand, need) = self.wanted.ok_or(text)?;

        // What is tried: the groups, the ways and the number of the hand.
        let mut subject = None;
        for (kind, form) in [
            "With {ways or} in {group}, ",
            "With {hand} in {either}, ",
            "With no {hand} in one of {cells}, ",
            "With no {hand} in {places}, ",
        ]
        .into_iter()
        .enumerate()
        {
            subject = subject.or_else(|| Some((kind, self.start(form, text)?)));
        }
        let (kind, (words, rest)) = subject.ok_or(format!("an unknown count: {text}"))?;
        let (tried, tests): (Vec<usize>, Vec<Vec<Vec<Hand>>>) = match &words[..] {
            [Word::Ways(ways), Word::Places(places)] => {
                (vec![self.group(places, text)?], vec![ways.clone()])
            }
            [Word::Hand(named), Word::Places(places)] => {
                self.claim(*named == hand, text)?;
                let groups = self.lone(places, text)?;
                let with = kind == 1;
                let of = |&at: &usize| {
                    let ways = self.tally.groups[at].ways.iter();
                    let fits = ways.filter(|way| {
                        way.state == State::Possible && (way.hands == [hand]) == with
                    });
                    fits.map(|way| way.hands.clone()).collect()
                };
                let ways = groups.iter().map(of).collect();
                (groups, ways)
            }
            _ => return Err(text.to_owned()),
        };
        self.claim(kind != 2 || tried.len() > 1, text)?;
        self.claim(kind != 3 || tried.len() == 1, text)?;
        let count = tests[0].first().map(|hands| of_hand(hands, hand));
        let count = count.ok_or(format!("nothing is tried: {text}"))?;
        let alike = tests
            .iter()
            .all(|ways| !ways.is_empty() && ways.iter().all(|hands| of_hand(hands, hand) == count));
        self.claim(alike, text)?;
        let several = kind == 2;

        // What the line would get.
        let short = if let Some([Word::Noun(noun), Word::Hand(named), Word::Count(needed)]) = self
            .form(
                "the {noun} would get no more {hand}, but it needs {count}",
                rest,
            )
            .as_deref()
        {
            self.claim(
                noun.dir() == line.dir() && *named == hand && *needed == need,
                text,
            )?;
            Some((0, Bound::AtMost, ""))
        } else {
            None
        };
        let (sum, bound, parts) = match short {
            Some(short) => short,
            None => {
                let forms = [
                    (
                        "the {noun} would get {hand} in at least {count more cells}, ",
                        Bound::AtLeast,
                    ),
                    (
                        "the {noun} would get {hand} in at most {count more cells}, ",
                        Bound::AtMost,
                    ),
                ];
                let mut found = None;
                for (form, bound) in forms {
                    found = found.or_else(|| Some((bound, self.start(form, rest)?)));
                }
                let (bound, (words, rest)) = found.ok_or(text)?;
                let [Word::Noun(noun), Word::Hand(named), Word::Count(sum)] = words[..] else {
                    return Err(text.to_owned());
                };
                self.claim(noun.dir() == line.dir() && named == hand, text)?;
                let (parts, end) = match rest.rsplit_once(", but it needs ") {
                    Some(parts) => parts,
                    None => ("", rest.strip_prefix("but it needs ").ok_or(text)?),
                };
                let form = match bound {
                    Bound::AtLeast => "only {count}",
                    _ => "{count}",
                };
                let words = self.form(form, end);
                self.claim(words.as_deref() == Some(&[Word::Count(need)]), text)?;
                (sum, bound, parts)
            }
        };

        // What the other empty cells bring, as the board has it.
        let mut brings: Vec<(Vec<Cell>, usize, Bound)> = Vec::new();
        for (at, group) in self.tally.groups.iter().enumerate() {
            let (least, most) = (group.counts(hand).min(), group.counts(hand).max());
            let (least, most) = least.zip(most).ok_or(format!("no way is left: {text}"))?;
            let brought = if bound == Bound::AtLeast { least } else { most };
            if !tried.contains(&at) && brought > 0 {
                let bound = if least == most { Bound::Exactly } else { bound };
                brings.push((group.cells.clone(), brought, bound));
            }
        }
        let rest: usize = brings.iter().map(|(_, brought, _)| brought).sum();
        // Where one of several cells lacks the hand, the others have it.
        let others = if several { tried.len() - 1 } else { 0 };
        self.claim(count + rest + others == sum, text)?;
        let misses = match bound {
            Bound::AtLeast => sum > need,
            _ => sum < need,
        };
        self.claim(misses, text)?;
        self.parts(parts, line, count, (several, others), brings, text)?;

        for (&at, ways) in tried.iter().zip(&tests) {
            self.set(at, ways, State::Refuted, text)?;
        }
        Ok(true)
    }

    /// What the parts of a count bring: `1 there, at most 1 in rows 3 to 5, and
    /// 1 in each of rows 7 and 9`. They have to be all of `brings`.
    fn parts(
        &mut self,
        parts: &str,
        line: Line,
        count: usize,
        (several, others): (bool, usize),
        mut brings: Vec<(Vec<Cell>, usize, Bound)>,
        text: &str,
    ) -> Read<()> {
        if parts.is_empty() {
            // Then the way that is tried is all there is.
            return self.claim(brings.is_empty() && !several, text);
        }
        let mut rest = parts;
        let mut read = 0;
        let mut there = false;
        loop {
            let after;
            if let Some(next) = rest.strip_prefix("none there") {
                self.claim(count == 0 && !several && read == 0, text)?;
                there = true;
                after = next;
            } else if let Some((words, next)) = self.start("{count} there", rest) {
                let right = words[..] == [Word::Count(count)] && count > 0;
                self.claim(right && !several && read == 0, text)?;
                there = true;
                after = next;
            } else if let Some(next) = rest.strip_prefix("the other ") {
                // The others are all that the line would get.
                let number = match next {
                    "one" => Some(1),
                    next => self
                        .form("{count}", next)
                        .and_then(|words| match words[..] {
                            [Word::Count(count)] if count > 1 => Some(count),
                            _ => None,
                        }),
                };
                self.claim(number == Some(others) && several && read == 0, text)?;
                there = true;
                after = "";
            } else if let Some(next) = rest.strip_prefix("1 in each of the others") {
                self.claim(others > 1 && next.is_empty() && read > 0, text)?;
                there = true;
                after = next;
            } else if let Some(next) = rest.strip_prefix("1 in the other") {
                self.claim(others == 1 && next.is_empty() && read > 0, text)?;
                there = true;
                after = next;
            } else {
                let bounds = [
                    ("at least ", Bound::AtLeast),
                    ("at most ", Bound::AtMost),
                    ("", Bound::Exactly),
                ];
                let mut found = None;
                for (word, bound) in bounds {
                    found = found.or_else(|| Some((bound, rest.strip_prefix(word)?)));
                }
                let (bound, item) = found.ok_or(text)?;
                if let Some((words, next)) = self.start("{count} in each of {places}", item) {
                    let [Word::Count(brought), Word::Places(places)] = &words[..] else {
                        return Err(text.to_owned());
                    };
                    let cells = places.in_line(line).ok_or(text)?;
                    self.claim(cells.len() > 1, text)?;
                    for cell in cells {
                        self.part(&mut brings, &[cell], *brought, bound, text)?;
                    }
                    after = next;
                } else {
                    let part = self.start("{count} in {group}", item);
                    let (words, next) = part.ok_or(format!("an unknown part: {item}"))?;
                    let [Word::Count(brought), Word::Places(places)] = &words[..] else {
                        return Err(text.to_owned());
                    };
                    let cells = places.in_line(line).ok_or(text)?;
                    self.part(&mut brings, &cells, *brought, bound, text)?;
                    after = next;
                }
            }
            read += 1;
            if after.is_empty() {
                break;
            }
            let next = after.strip_prefix(" and ").or_else(|| after_comma(after));
            rest = next.ok_or(text)?;
        }
        self.claim(there && brings.is_empty(), text)
    }

    /// One part of a count, which is taken out of `brings`.
    fn part(
        &mut self,
        brings: &mut Vec<(Vec<Cell>, usize, Bound)>,
        cells: &[Cell],
        brought: usize,
        bound: Bound,
        text: &str,
    ) -> Read<()> {
        let at = brings.iter().position(|(known, ..)| known == cells);
        let (_, known, how) = brings.remove(at.ok_or(format!("it brings nothing: {text}"))?);
        self.claim(known == brought && how == bound, text)
    }

    /// The choices of cells for a hand: one of them holds, and which of them can
    /// is left open.
    pub(super) fn choices(&mut self, text: &str) -> Read<bool> {
        let forms = [
            "The {noun} has to take the one {hand} that it needs in one of {count} ways: ",
            "The {noun} has to take the {count} {hand} that it needs in one of {count} ways: ",
            "The {noun} has to take the one {hand} that it needs ",
            "The {noun} has to take the {count} {hand} that it needs ",
        ];
        for (kind, form) in forms.into_iter().enumerate() {
            let Some((words, mut rest)) = self.start(form, text) else {
                continue;
            };
            self.outs_are_told(text)?;
            let line = self.along(text)?;
            let (hand, need) = self.wanted.ok_or(text)?;
            let named = |word: &Word| match word {
                Word::Noun(noun) => noun.dir() == line.dir(),
                Word::Hand(named) => *named == hand,
                _ => true,
            };
            self.claim(words.iter().all(named), text)?;
            let mut counts = words.iter().filter_map(|word| match word {
                Word::Count(count) => Some(*count),
                _ => None,
            });
            let (one_hand, one_way) = (kind % 2 == 0, kind >= 2);
            let cells = if one_hand { Some(1) } else { counts.next() };
            let ways = if one_way { Some(1) } else { counts.next() };
            self.claim(cells == Some(need) && one_hand == (need == 1), text)?;

            let mut listed = Vec::new();
            loop {
                let (words, after) = self.start("in {places}", rest).ok_or(text)?;
                let [Word::Places(places)] = &words[..] else {
                    return Err(text.to_owned());
                };
                listed.push(places.in_line(line).ok_or(text)?);
                if after.is_empty() {
                    break;
                }
                let next = after
                    .strip_prefix(", or ")
                    .or_else(|| after.strip_prefix(", "));
                rest = next.ok_or(text)?;
            }
            self.claim(ways == Some(listed.len()), text)?;
            self.claim(one_way == (listed.len() == 1), text)?;
            let mut fits = self.every_choice(line, need);
            let count = fits.len();
            fits.retain(|cells| !self.faults(line, hand, cells).are_there());
            self.claim(listed == fits, text)?;
            if let Some(solution) = self.solution {
                let mut chosen = self.empty_cells(line);
                chosen.retain(|&cell| solution.get(cell) == hand);
                self.claim(listed.contains(&chosen), text)?;
            }
            self.tally.others = fits.len() == count;
            self.tally.fits = fits;
            return Ok(true);
        }
        Ok(false)
    }

    /// Every way to choose `need` empty cells of `line`, in the order of the
    /// lists of their positions.
    fn every_choice(&self, line: Line, need: usize) -> Vec<Vec<Cell>> {
        let empty = self.empty_cells(line);
        let mut choices: Vec<Vec<Cell>> = Vec::new();
        for bits in 0_u32..1 << empty.len() {
            if bits.count_ones() as usize == need {
                let chosen = (0..empty.len()).filter(|at| bits >> at & 1 != 0);
                choices.push(chosen.map(|at| empty[at]).collect());
            }
        }
        choices.sort_by_key(|cells| {
            let positions = cells.iter().map(|&cell| line.position(cell));
            positions.collect::<Vec<_>>()
        });
        choices
    }

    /// What is wrong with `chosen` as all further cells for `hand` in `line`.
    fn faults(&self, line: Line, hand: Hand, chosen: &[Cell]) -> Faults {
        let mut faults = Faults::default();
        for (at, group) in self.tally.groups.iter().enumerate() {
            if group.open().any(|way| goes_with(chosen, group, way, hand)) {
                continue;
            }
            match group.cells[..] {
                [cell] if chosen.contains(&cell) => faults.takes = true,
                [_] => faults.lacks = true,
                _ => faults.breaks.push(at),
            }
        }
        let holds = |cell: Cell| chosen.contains(&cell) || self.placed(cell) == Some(hand);
        let cells: Vec<Cell> = line.cells(self.size()).collect();
        faults.three = cells
            .windows(3)
            .any(|three| three.iter().all(|&c| holds(c)));
        faults
    }

    /// What is wrong with every other choice, and the ways that go with none of
    /// the choices.
    pub(super) fn beside_the_choices(&mut self, text: &str) -> Read<bool> {
        if let Some(faults) = text.strip_prefix("Every other choice ") {
            let named = self.faults_told(faults, text)?;
            self.other_choices(named, text)?;
            return Ok(true);
        }
        let start = self.start("No other choice goes with what is left in {group}", text);
        if let Some((words, rest)) = start {
            let mut named = Faults::default();
            let (breaks, rest) = self.more_groups(words, rest, " and in ", text)?;
            named.breaks = breaks;
            self.claim(rest.is_empty(), text)?;
            self.other_choices(named, text)?;
            return Ok(true);
        }

        let quantities = [
            (
                1,
                "This way does not go with ",
                "This way has no ",
                "This way has ",
            ),
            (
                2,
                "Neither of the two ways goes with ",
                "Neither of the two ways has ",
                "Both ways have ",
            ),
            (
                3,
                "None of the 3 ways goes with ",
                "None of the 3 ways has ",
                "All 3 ways have ",
            ),
        ];
        for (number, goes, never, always) in quantities {
            let (rest, form) = if let Some(rest) = text.strip_prefix(goes) {
                (rest, "{ways or} in {group}")
            } else if let Some(rest) = text.strip_prefix(never) {
                (rest, "{hand} in {either}")
            } else if let Some(rest) = text.strip_prefix(always) {
                (rest, "{hand} in {places}")
            } else {
                continue;
            };
            let words = self.form(form, rest).ok_or(text)?;
            let (hand, _) = self.wanted.ok_or(text)?;
            let fits = self.tally.fits.clone();
            self.claim(self.tally.others && fits.len() == number, text)?;
            match &words[..] {
                [Word::Ways(ways), Word::Places(places)] => {
                    let at = self.group(places, text)?;
                    let group = &self.tally.groups[at];
                    let alone = group.cells.len() == 1;
                    let agree = group.ways.iter().any(|way| {
                        let mut fits = fits.iter();
                        ways.contains(&way.hands)
                            && fits.any(|cells| goes_with(cells, group, way, hand))
                    });
                    self.claim(!alone && !agree, text)?;
                    self.set(at, ways, State::Refuted, text)?;
                }
                [Word::Hand(named), Word::Places(places)] => {
                    self.claim(*named == hand, text)?;
                    let holds = form.ends_with("{places}");
                    for at in self.lone(places, text)? {
                        let group = &self.tally.groups[at];
                        let mut fits = fits.iter();
                        let same = fits.all(|cells| cells.contains(&group.cells[0]) == holds);
                        let ways = group.ways.iter().filter(|way| {
                            way.state == State::Possible && (way.hands == [hand]) != holds
                        });
                        let ways: Vec<Vec<Hand>> = ways.map(|way| way.hands.clone()).collect();
                        self.claim(same && !ways.is_empty(), text)?;
                        self.set(at, &ways, State::Refuted, text)?;
                    }
                }
                _ => return Err(text.to_owned()),
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// The choices of the list that an `x` sign of the line forbids, each with a
    /// sign that it breaks.
    pub(super) fn forbidden_choices(&mut self, text: &str) -> Read<bool> {
        let Some(told) = text.strip_suffix(", but the step does not need that") else {
            return Ok(false);
        };
        let line = self.along(text)?;
        let (hand, need) = self.wanted.ok_or(text)?;
        let (mut form, mut rest) = ("{Hand} in {places}", told);
        loop {
            let (mut words, mut after) = self.start(form, rest).ok_or(text)?;
            self.claim(words.first() == Some(&Word::Hand(hand)), text)?;
            let mut choices = Vec::new();
            loop {
                let Some(Word::Places(places)) = words.last() else {
                    return Err(text.to_owned());
                };
                choices.push(places.in_line(line).ok_or(text)?);
                let next = after.strip_prefix(" or in ");
                let next = next.or_else(|| after.strip_prefix(", in "));
                match next.and_then(|next| self.start("{places}", next)) {
                    Some(more) => (words, after) = more,
                    None => break,
                }
            }
            let them = self.start(" would break the x sign between them", after);
            let (ends, next) = if let Some((_, next)) = them {
                self.claim(choices.len() == 1 && need == 2, text)?;
                (choices[0].clone(), next)
            } else {
                let form = " would break the x sign between {places}";
                let (words, next) = self.start(form, after).ok_or(text)?;
                let [Word::Places(ends)] = &words[..] else {
                    return Err(text.to_owned());
                };
                self.claim(need > 2, text)?;
                (ends.in_line(line).ok_or(text)?, next)
            };
            let [one, other] = ends[..] else {
                return Err(format!("a sign joins two cells: {text}"));
            };
            self.claim(self.differ(one, other), text)?;
            for cells in choices {
                let breaks = cells.contains(&one) && cells.contains(&other);
                let again = self.tally.forbidden.contains(&cells);
                self.claim(breaks && self.tally.fits.contains(&cells) && !again, text)?;
                self.tally.forbidden.push(cells);
            }
            if next.is_empty() {
                return Ok(true);
            }
            (form, rest) = ("{hand} in {places}", after_comma(next).ok_or(text)?);
        }
    }

    /// Whether an `x` sign joins two cells.
    fn differ(&self, one: Cell, other: Cell) -> bool {
        let sign = self.sign_between(one, other);
        sign.is_some_and(|(_, sign)| sign == Sign::Differ)
    }

    /// The numbers of the groups that a sentence names one after the other, the
    /// first of which is in `words`, and what is left of the text.
    fn more_groups<'t>(
        &mut self,
        words: Vec<Word<'t>>,
        rest: &'t str,
        last: &str,
        text: &str,
    ) -> Read<(Vec<usize>, &'t str)> {
        let mut groups = Vec::new();
        let (mut words, mut rest) = (words, rest);
        loop {
            let [Word::Places(places)] = &words[..] else {
                return Err(text.to_owned());
            };
            groups.push(self.group(places, text)?);
            let next = rest.strip_prefix(last);
            let next = next.or_else(|| rest.strip_prefix(", in "));
            match next.and_then(|next| self.start("{group}", next)) {
                Some(more) => (words, rest) = more,
                None => return Ok((groups, rest)),
            }
        }
    }

    /// The faults that a sentence about the choices that are not listed names.
    fn faults_told(&mut self, faults: &str, text: &str) -> Read<Faults> {
        let (hand, _) = self.wanted.ok_or(text)?;
        let mut named = Faults::default();
        let mut rest = faults;
        loop {
            let takes = self.start("takes a cell that cannot be {hand}", rest);
            let lacks = self.start("leaves out a cell that can only be {hand}", rest);
            let after = if let Some((words, next)) = takes {
                self.claim(words == [Word::Hand(hand)] && !named.are_there(), text)?;
                named.takes = true;
                next
            } else if let Some((words, next)) = lacks {
                let first = named.breaks.is_empty() && !named.lacks && !named.three;
                self.claim(words == [Word::Hand(hand)] && first, text)?;
                named.lacks = true;
                next
            } else if let Some(next) = rest.strip_prefix("makes three in a row") {
                self.claim(!named.three, text)?;
                named.three = true;
                next
            } else {
                let form = "does not go with what is left in {group}";
                let part = self.start(form, rest);
                let (words, next) = part.ok_or(format!("an unknown fault: {rest}"))?;
                self.claim(named.breaks.is_empty() && !named.three, text)?;
                let (breaks, next) = self.more_groups(words, next, " or in ", text)?;
                named.breaks = breaks;
                next
            };
            if after.is_empty() {
                break;
            }
            let next = after
                .strip_prefix(", or ")
                .or_else(|| after.strip_prefix(", "));
            rest = next.ok_or(text)?;
        }
        // Groups alone are told in a sentence of their own.
        let alone = !named.takes && !named.lacks && !named.three;
        self.claim(!alone, text)?;
        Ok(named)
    }

    /// Holds `named` to the choices that are not listed: each of them has one of
    /// these faults, and none is named without need.
    fn other_choices(&mut self, named: Faults, text: &str) -> Read<()> {
        let line = self.along(text)?;
        let (hand, need) = self.wanted.ok_or(text)?;
        let mut found = Faults::default();
        for cells in self.every_choice(line, need) {
            let mut faults = self.faults(line, hand, &cells);
            self.claim(faults.are_there() != self.tally.fits.contains(&cells), text)?;
            found.takes |= faults.takes;
            found.lacks |= faults.lacks;
            // Three in a row counts where nothing else is wrong.
            let only = !faults.takes && !faults.lacks && faults.breaks.is_empty();
            found.three |= faults.three && only;
            found.breaks.append(&mut faults.breaks);
        }
        found.breaks.sort_unstable();
        found.breaks.dedup();
        self.claim(!self.tally.others && found == named, text)?;
        self.tally.others = true;
        Ok(())
    }

    /// What is left for a group of cells or for cells by themselves.
    pub(super) fn what_the_count_leaves(&mut self, text: &str) -> Read<bool> {
        if !self.tally.counts {
            return Ok(false);
        }
        let one_way = self.form("That leaves only {ways or} in {group}", text);
        let only = one_way.is_some();
        let found = one_way.or_else(|| self.form("That leaves {ways or} in {group}", text));
        if let Some([Word::Ways(ways), Word::Places(places)]) = found.as_deref() {
            let at = self.group(places, text)?;
            self.leaves(at, ways, text)?;
            self.claim(self.tally.groups[at].cells.len() > 1, text)?;
            self.claim(only == (ways.len() == 1), text)?;
            return Ok(true);
        }
        let start = self.start("That leaves only {hand} for {cells}", text);
        let Some((mut words, mut rest)) = start else {
            return Ok(false);
        };
        let mut hands = Vec::new();
        loop {
            let [Word::Hand(hand), Word::Places(places)] = &words[..] else {
                return Err(text.to_owned());
            };
            self.claim(!hands.contains(hand), text)?;
            hands.push(*hand);
            for at in self.lone(places, text)? {
                self.leaves(at, &[vec![*hand]], text)?;
            }
            if rest.is_empty() {
                return Ok(true);
            }
            let next = after_comma(rest).ok_or(text)?;
            (words, rest) = self.start("only {hand} for {cells}", next).ok_or(text)?;
        }
    }

    /// Holds `ways` to what is left for a group in which something was ruled
    /// out.
    fn leaves(&mut self, at: usize, ways: &[Vec<Hand>], text: &str) -> Read<()> {
        let group = &mut self.tally.groups[at];
        let left = group.ways.iter().filter(|way| way.state == State::Possible);
        let right = left.map(|way| &way.hands).eq(ways);
        let ruled = group.ways.iter().any(|way| way.state == State::Refuted);
        let again = std::mem::replace(&mut group.left, true);
        self.claim(right && ruled && !again, text)
    }

    /// What follows when the count or, with `choices`, the choices are told: what
    /// is left for every group in which they ruled a way out. The text has to
    /// have said so, unless the end of the hint says the same.
    pub(super) fn settle(&mut self, choices: bool) -> Read<()> {
        self.claim(self.tally.fits.is_empty() != choices, "how it is found out")?;
        self.claim(self.tally.others == choices, "the other choices")?;
        // A choice that everybody sees to be impossible is named.
        for cells in self.tally.fits.clone() {
            let breaks = cells.windows(2).any(|pair| self.differ(pair[0], pair[1]));
            let told = self.tally.forbidden.contains(&cells);
            self.claim(breaks == told, "the choices that an x sign forbids")?;
        }
        let wanted = self.wanted.map(|(hand, _)| hand);
        for group in &self.tally.groups {
            let of = |state| group.ways.iter().filter(move |way| way.state == state);
            if of(State::Refuted).count() == 0 {
                continue;
            }
            let left: Vec<&Way> = of(State::Possible).collect();
            let alone = group.cells.len() == 1;
            let needless = match left[..] {
                [way] => alone && Some(way.hands[0]) == wanted,
                _ => alone,
            };
            if group.left == needless {
                return Err(format!("is it told what is left? {group:?}"));
            }
            for (at, &cell) in group.cells.iter().enumerate() {
                self.shown.push(match left[..] {
                    [way] => Action::Place {
                        cell,
                        hand: way.hands[at],
                    },
                    [_, _] => {
                        let ways = of(State::Refuted).next();
                        let hand = ways.expect("one way is out").hands[at];
                        Action::Eliminate { cell, hand }
                    }
                    _ => return Err(format!("nothing follows for {group:?}")),
                });
            }
        }
        self.reader.claims += 1;
        Ok(())
    }
}

/// Whether `chosen` has just the cells of `group` that hold `hand` in the way
/// `way`.
fn goes_with(chosen: &[Cell], group: &Group, way: &Way, hand: Hand) -> bool {
    let mut held = group.cells.iter().zip(&way.hands);
    held.all(|(cell, &other)| chosen.contains(cell) == (other == hand))
}

fn of_hand(hands: &[Hand], hand: Hand) -> usize {
    hands.iter().filter(|&&other| other == hand).count()
}

/// What follows the comma between the items of a list.
pub(super) fn after_comma(text: &str) -> Option<&str> {
    text.strip_prefix(", and ")
        .or_else(|| text.strip_prefix(", "))
}
