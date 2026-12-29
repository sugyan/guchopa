//! The words for the two-hand game: what each reason of its steps rests on,
//! and what goes wrong at the end of a what-if.
//!
//! A cell that does not hold one hand holds the other, so every step of
//! this game fills cells, and its last sentence says with what. The words
//! of a `rectangle`, which speaks of four lines, are in [`rectangle`].

use guchopa_core::{Cell, Edge, Hand, Line, Puzzle, Sign};
use guchopa_solver::logic::{
    Action, Blocked, CappedPair, Contradiction, Implication, Reason, Step, Witness,
};

use super::line_of;
use super::what_if::{Telling, WhatIf, broken_rule};
use super::words::{
    capitalised, cell_name, cross_noun, ends, letters, line_name, listed, listed_apart, noun,
    number_in, places, signs_at, span, symbol, symbol_on,
};

mod rectangle;
#[cfg(test)]
mod tests;

use rectangle::Rectangle;

/// What `step` rests on and what follows.
pub(super) fn step_text(puzzle: &Puzzle, step: &Step) -> String {
    let reason = &step.reason;
    if let Some(what_if) = WhatIf::of(reason) {
        let mut text = what_if.text(&Chain {
            puzzle,
            links: what_if.chain,
        });
        // The cell holds the other hand.
        if let Some(action) = step.actions.first() {
            text += &format!(": it is {}", action.hand());
        }
        return text + ".";
    }
    format!(
        "{}\nSo {}.",
        capitalised(&premise(puzzle, reason, &step.actions)),
        placements(line_of(reason), &step.actions)
    )
}

/// The chain of a what-if on `puzzle`, in the words of this game.
struct Chain<'a> {
    puzzle: &'a Puzzle,
    links: &'a [Implication],
}

impl Telling for Chain<'_> {
    fn moves(&self, deduction: &[Implication]) -> String {
        placements(line_of(&deduction[0].reason), &actions_of(deduction))
    }

    /// Where the reason is about an `=` pair and the chain leaves one of its
    /// cells out, the text says what becomes of that one.
    fn premise(&self, deduction: &[Implication]) -> String {
        let reason = &deduction[0].reason;
        link_premise(self.puzzle, reason, &actions_of(deduction)) + &pair_rest(self.links, reason)
    }

    /// # Panics
    ///
    /// Panics if the contradiction belongs to the three-hand game or is one
    /// of two hands for a cell, which the frame tells itself.
    fn dead_end(&self, contradiction: &Contradiction) -> String {
        match *contradiction {
            Contradiction::Rule { violation } => broken_rule(self.puzzle, violation),
            Contradiction::Conflict { .. } => {
                panic!("the frame tells of two hands for a cell: {contradiction:?}")
            }
            Contradiction::NoHand { .. } | Contradiction::NoPlace { .. } => {
                panic!("no what-if with two hands ends like this: {contradiction:?}")
            }
        }
    }
}

fn actions_of(deduction: &[Implication]) -> Vec<Action> {
    deduction.iter().map(|link| link.action).collect()
}

/// The cells and hands of `actions`, which all lie in `line`, as the main
/// part of a sentence: `row 2, column 3 is paper` for a single cell, and
/// `in row 2, columns 1 and 4 are paper and column 3 is rock` for several,
/// where cells that take the same hand stand together.
fn placements(line: Line, actions: &[Action]) -> String {
    if let [action] = actions {
        return format!("{} is {}", cell_name(action.cell()), action.hand());
    }
    let mut groups: Vec<(Hand, Vec<Cell>)> = Vec::new();
    for action in actions {
        let hand = action.hand();
        match groups.iter_mut().find(|(group, _)| *group == hand) {
            Some((_, cells)) => cells.push(action.cell()),
            None => groups.push((hand, vec![action.cell()])),
        }
    }
    let parts: Vec<String> = groups
        .iter()
        .map(|(hand, cells)| {
            let verb = if cells.len() == 1 { "is" } else { "are" };
            format!("{} {verb} {hand}", places(line, cells))
        })
        .collect();
    format!("in {}, {}", line_name(line), parts.join(" and "))
}

/// What a reason other than a what-if rests on, as one or more sentences
/// that start with a small letter. `actions` are the moves of its step.
///
/// # Panics
///
/// Panics if the reason is a what-if or belongs to the three-hand game.
fn premise(puzzle: &Puzzle, reason: &Reason, actions: &[Action]) -> String {
    let quota = usize::from(puzzle.rules().quota(puzzle.size()));
    match reason {
        Reason::Pair { line, cells, hand } => format!(
            "in {}, the cells in {} both hold {hand}. \
             A third {hand} next to them would make three in a row.",
            line_name(*line),
            places(*line, cells)
        ),
        Reason::Sandwich { line, cells, hand } => {
            let middle = line.position(cells[0]).map_or(0, usize::from) + 2;
            format!(
                "in {}, the empty cell in {} {middle} lies between two cells that hold {hand}. \
                 A third {hand} there would make three in a row.",
                line_name(*line),
                cross_noun(*line)
            )
        }
        Reason::Sign {
            edge,
            sign,
            from,
            hand,
        } => {
            let line = edge.line();
            format!(
                "in {}, an {} sign joins the cells in {}: {}. The cell in {} holds {hand}.",
                line_name(line),
                symbol(*sign, edge.dir),
                places(line, &ends(*edge)),
                meaning(*sign),
                places(line, &[*from])
            )
        }
        Reason::QuotaFull { line, hand, cells } => format!(
            "{} already holds {hand} in {} cells, as many as a {} may hold.",
            line_name(*line),
            cells.len(),
            noun(*line)
        ),
        Reason::EqualPairCapped {
            line,
            edge,
            cap,
            hand,
        } => format!(
            "{} Next to them, the cell in {} holds {hand}, \
             so {hand} in both would make three in a row.",
            equal_pair(*line, *edge),
            places(*line, &[*cap])
        ),
        Reason::EqualPairQuota {
            line,
            edge,
            hand,
            cells,
        } => format!(
            "{} The {} may hold {hand} in {quota} cells and already does in {}, \
             so there is no room for two more.",
            equal_pair(*line, *edge),
            noun(*line),
            cells.len()
        ),
        Reason::CrossPairCount {
            line,
            pairs,
            hand,
            cells,
        } => format!(
            "in {}, {} {}",
            line_name(*line),
            cross_pairs(*line, pairs, *hand),
            used_up(*line, *hand, cells.len(), quota)
        ),
        Reason::LastOne {
            line,
            hand,
            cells: _,
            blocked,
            free,
        } => {
            let shown: Vec<&Blocked> = blocked.iter().collect();
            let mut text = last_one(puzzle, *line, *hand, &shown);
            text += &match free.len() {
                0 => String::from(" No cell is left for it."),
                _ => format!(" That leaves {} for it.", places(*line, free)),
            };
            text
        }
        Reason::LastPair {
            line,
            edge,
            hand,
            cells: _,
            witness,
        } => {
            let rest = other(*hand);
            let pair = places(*line, &ends(*edge));
            let mut text = format!(
                "{} needs exactly two more {hand}. An = sign joins the empty cells in {pair}: {}. \
                 If both were {hand}, ",
                line_name(*line),
                meaning(Sign::Same)
            );
            text += &match *witness {
                // Three of the hand itself: the pair and a cell beside it.
                Witness::Triple { cells, hand: held } if held == *hand => format!(
                    "{} would hold {held} three times in a row.",
                    span(*line, cells[0], cells[2])
                ),
                Witness::Triple { cells, hand: held } => format!(
                    "every other empty cell of the {} would be {rest}, \
                     and {} would hold {held} three times in a row.",
                    noun(*line),
                    span(*line, cells[0], cells[2])
                ),
                Witness::Sign { edge } => format!(
                    "every other empty cell of the {} would be {rest}, \
                     and that would break the {} sign between {}.",
                    noun(*line),
                    symbol_on(puzzle, edge),
                    places(*line, &ends(edge))
                ),
            };
            text
        }
        Reason::GroupCount {
            line,
            hand,
            cells,
            pairs,
            capped,
            triples,
        } => {
            let mut sentences: Vec<String> = Vec::new();
            if !pairs.is_empty() {
                sentences.push(cross_pairs(*line, pairs, *hand));
            }
            if !capped.is_empty() {
                sentences.push(capped_pairs(*line, capped, *hand));
            }
            if !triples.is_empty() {
                sentences.push(triples_text(*line, triples, *hand));
            }
            let groups = pairs.len() + capped.len() + triples.len();
            sentences.push(counted_groups(*line, *hand, groups, cells.len(), quota));
            let mut text = format!("in {},", line_name(*line));
            for (index, sentence) in sentences.iter().enumerate() {
                text.push(' ');
                text += &match index {
                    0 => sentence.clone(),
                    _ => capitalised(sentence),
                };
            }
            text
        }
        Reason::BalancedBlock {
            line,
            blocks,
            pairs,
            hand,
            cells,
        } => {
            let spans: Vec<String> = blocks.iter().map(|&edge| block(*line, edge)).collect();
            let (middle, each) = match spans.len() {
                1 => ("the middle two", "the four cells hold"),
                _ => ("the middle two of each group", "each group holds"),
            };
            let mut text = format!(
                "in {}, {} are empty and an = sign joins {middle}. \
                 Whatever those two hold, the cells beside them hold the other hand, \
                 so {each} {hand} exactly twice.",
                line_name(*line),
                listed(&spans)
            );
            if !pairs.is_empty() {
                text += &format!(" {}", capitalised(&cross_pairs(*line, pairs, *hand)));
            }
            text += &format!(" {}", used_up(*line, *hand, cells.len(), quota));
            text
        }
        Reason::LineEnumeration {
            line,
            total,
            completions,
        } => {
            let filled: Vec<Cell> = actions.iter().map(|action| action.cell()).collect();
            let all = completed(puzzle, *line, completions, &filled);
            match total {
                1 => all + ".",
                _ => all + ". A cell that holds the same hand in all of them is certain.",
            }
        }
        Reason::Rectangle {
            line,
            cells,
            relation,
            sides,
            total: _,
            completions,
        } => Rectangle {
            puzzle,
            line: *line,
            cells: *cells,
            relation: *relation,
            sides,
            completions,
        }
        .premise(actions),
        Reason::LastHand { .. }
        | Reason::LastPlace { .. }
        | Reason::LineCount { .. }
        | Reason::HandFit { .. }
        | Reason::LineFit { .. }
        | Reason::WhatIf { .. } => {
            panic!("no line of the two-hand game gives this reason: {reason:?}")
        }
    }
}

/// What the moves of one instance in one round of a chain rest on: the
/// premise of the reason, cut down to what these moves need. The chain
/// holds only the moves that its contradiction rests on, so they can be a
/// part of what the instance fills.
///
/// A blocked cell of a `last-one` takes the other hand because the missing
/// hand cannot go into that very cell; what stops the hand elsewhere says
/// nothing about it. Such moves are told with their own cells alone. That
/// also holds where no cell at all is left for the hand: the moves are
/// sound each by itself. The text says that the line is beyond help only
/// where the moves are all its empty cells, so that it has told for each
/// of them what stops the hand there. Of a cell that it does not name it
/// claims nothing: the reader could not check the claim, and the chain
/// does not rest on it.
fn link_premise(puzzle: &Puzzle, reason: &Reason, moves: &[Action]) -> String {
    let Reason::LastOne {
        line,
        hand,
        blocked,
        free,
        ..
    } = reason
    else {
        return premise(puzzle, reason, moves);
    };
    let filled = |cell: Cell| moves.iter().any(|action| action.cell() == cell);
    if free.iter().any(|&cell| filled(cell)) {
        return premise(puzzle, reason, moves);
    }
    let shown: Vec<&Blocked> = blocked.iter().filter(|b| filled(b.cell)).collect();
    let mut text = last_one(puzzle, *line, *hand, &shown);
    if free.is_empty() && shown.len() == blocked.len() {
        text += &format!(
            " No cell is left for it, so the {} cannot be completed at all.",
            noun(*line)
        );
    }
    text
}

/// What becomes of the other cell where `reason`, the reason of a deduction
/// of `chain`, is about an `=` pair and the chain fills only one of the two
/// cells: a sentence with a space in front of it. The reason speaks of both
/// cells, so a reader could look for the second one among the moves. The
/// text is empty where there is nothing to say: for a reason that is not
/// about an `=` pair, and where the chain fills both cells, be it by one
/// deduction or by two.
fn pair_rest(chain: &[Implication], reason: &Reason) -> String {
    let (Reason::EqualPairCapped {
        line, edge, hand, ..
    }
    | Reason::EqualPairQuota {
        line, edge, hand, ..
    }
    | Reason::LastPair {
        line, edge, hand, ..
    }) = reason
    else {
        return String::new();
    };
    let filled = |cell: Cell| chain.iter().any(|link| link.action.cell() == cell);
    match ends(*edge).into_iter().find(|&cell| !filled(cell)) {
        Some(cell) => format!(
            " The cell in {} takes {} as well, but the chain does not need it.",
            places(*line, &[cell]),
            other(*hand)
        ),
        None => String::new(),
    }
}

/// All ways to complete `line`, which `completions` lists, and what rules out
/// the others, so that the reader knows what to check. The text has no full
/// stop at its end. `known` are empty cells as for [`restrictions`].
fn completed(puzzle: &Puzzle, line: Line, completions: &[Vec<Hand>], known: &[Cell]) -> String {
    let rules = restrictions(puzzle, line, completions, known);
    let (name, noun) = (line_name(line), noun(line));
    let (direction, ways) = (direction(line), ways(completions));
    match completions.len() {
        1 => format!(
            "{name} can be completed in one way only, {direction}: {ways}. \
             Every other way to fill the {noun} breaks a rule: {rules}"
        ),
        total => format!(
            "{name} can be completed in {total} ways, {direction}: {ways}. \
             These are all the ways to fill the {noun} without breaking a rule: {rules}"
        ),
    }
}

/// The hands of a line for each way to complete it: `R R P P and R P P R`.
fn ways(completions: &[Vec<Hand>]) -> String {
    let ways: Vec<String> = completions.iter().map(|hands| letters(hands)).collect();
    listed(&ways)
}

/// The order in which [`ways`] lists the hands of `line`.
fn direction(line: Line) -> &'static str {
    match line {
        Line::Row(_) => "from left to right",
        Line::Col(_) => "from top to bottom",
    }
}

/// What the `completions` of `line` have to respect, as the parts of one
/// sentence: how many cells of the line each hand still needs, the signs at
/// its empty cells, and the rule against three equal hands. Every way to fill
/// the line that is not listed breaks one of them, or, in a `rectangle`, is no
/// way for its two cells.
///
/// A step does not name the empty cells of a line, but it shows them: they
/// are the cells in which the completions differ and those of `known`. For the
/// line that a step is about these are the cells that it fills, since it fills
/// every empty cell that holds one hand in all of the completions. For the
/// line of a side of a `rectangle` they are the two cells of the side. The
/// completions differ in every other empty cell of that line: they are few
/// enough to list, so the solver would fill a cell on which they agree before
/// it shows a `rectangle`.
fn restrictions(puzzle: &Puzzle, line: Line, completions: &[Vec<Hand>], known: &[Cell]) -> String {
    let no_three = "no three equal hands may stand in a row";
    let Some(first) = completions.first() else {
        return String::from(no_three);
    };
    let n = puzzle.size();
    let hand_at = |hands: &[Hand], pos: u8| hands.get(usize::from(pos)).copied();
    let empty = |pos: u8| {
        let differs = |hands: &Vec<Hand>| hand_at(hands, pos) != hand_at(first, pos);
        completions.iter().any(differs) || known.contains(&line.cell(pos))
    };
    // Every completion holds as many of each hand, so the hands that the
    // first one puts into the empty cells are what the line still needs.
    let needed = |hand: Hand| {
        let cells = (0..n).filter(|&pos| empty(pos) && hand_at(first, pos) == Some(hand));
        match cells.count() {
            0 => format!("no more {hand}"),
            count => format!("{count} more {hand}"),
        }
    };
    let mut rules = vec![format!(
        "the {} needs {} and {}",
        noun(line),
        needed(Hand::Rock),
        needed(Hand::Paper)
    )];
    rules.extend(signs_at(puzzle, line, |cell| {
        line.position(cell).is_some_and(empty)
    }));
    // The parts hold an "and" themselves.
    format!("{}, and {no_three}", rules.join(", "))
}

/// The start of the reason of a `last-one`: what the line needs, and why
/// the missing hand cannot go into each cell of `shown`.
fn last_one(puzzle: &Puzzle, line: Line, hand: Hand, shown: &[&Blocked]) -> String {
    let mut text = format!(
        "{} needs exactly one more {hand}; its other empty cells will be {}.",
        line_name(line),
        other(hand)
    );
    for (index, blocked) in shown.iter().enumerate() {
        let subject = if index == 0 {
            format!("The {hand}")
        } else {
            String::from("It")
        };
        text += &format!(" {subject} {}", blocked_text(puzzle, line, blocked));
    }
    text
}

/// The start of the reason of both techniques with an `=` pair.
fn equal_pair(line: Line, edge: Edge) -> String {
    format!(
        "in {}, an = sign joins the empty cells in {}: {}.",
        line_name(line),
        places(line, &ends(edge)),
        meaning(Sign::Same)
    )
}

/// What the `x` pairs of a line say about `hand`, as a sentence that
/// starts with a small letter.
fn cross_pairs(line: Line, pairs: &[Edge], hand: Hand) -> String {
    match pairs {
        [pair] => format!(
            "an x sign joins the empty cells in {}: exactly one of them is {hand}.",
            places(line, &ends(*pair))
        ),
        pairs => {
            let pairs: Vec<String> = pairs
                .iter()
                .map(|&pair| places(line, &ends(pair)))
                .collect();
            let all = listed_apart(&pairs);
            format!("x signs join the empty cells in {all}: each pair holds {hand} exactly once.")
        }
    }
}

/// What the capped pairs of a line say about `hand`, as a sentence that
/// starts with a small letter: two empty cells that make three in a row
/// together with a placed cell cannot both hold the hand of that cell.
fn capped_pairs(line: Line, capped: &[CappedPair], hand: Hand) -> String {
    let rest = other(hand);
    // Where the placed cell of a pair is: outside of the two or between them.
    let between = |pair: &CappedPair| {
        let [first, second] = pair.cells.map(|cell| number_in(line, cell));
        (first..second).contains(&number_in(line, pair.cap))
    };
    let beside = |pair: &CappedPair| {
        let side = if between(pair) {
            "on both sides of"
        } else {
            "next to"
        };
        format!("{side} the {rest} in {}", places(line, &[pair.cap]))
    };
    if let [pair] = capped {
        // The three cells that would hold the other hand: the pair with its cap.
        let mut three = [pair.cells[0], pair.cells[1], pair.cap];
        three.sort_by_key(|&cell| number_in(line, cell));
        return format!(
            "the empty cells in {} lie {}: if both were {rest}, \
             {} would hold {rest} three times in a row, so at least one of them is {hand}.",
            places(line, &pair.cells),
            beside(pair),
            span(line, three[0], three[2])
        );
    }
    let mut named: Vec<String> = Vec::new();
    for (index, pair) in capped.iter().enumerate() {
        let cells = places(line, &pair.cells);
        named.push(
            match index.checked_sub(1).map(|before| capped[before].cap) {
                None => format!("the empty cells in {cells} lie {}", beside(pair)),
                // Two pairs that share no cell can share their cap only when it
                // is between neither of them.
                Some(cap) if cap == pair.cap => format!("so do those in {cells}"),
                Some(_) => format!("those in {cells} {}", beside(pair)),
            },
        );
    }
    let third = match capped.iter().filter(|pair| between(pair)).count() {
        0 => "next to it",
        all if all == capped.len() => "between them",
        _ => "next to or between them",
    };
    // The names of the pairs hold an "and" themselves.
    format!(
        "{}: two {rest} in such a pair would stand three in a row with the {rest} \
         {third}, so each of these pairs holds at least one {hand}.",
        named.join(", and ")
    )
}

/// What the runs of three empty cells of a line say about `hand`, as a
/// sentence that starts with a small letter: the three cannot all hold the
/// other hand.
fn triples_text(line: Line, triples: &[[Cell; 3]], hand: Hand) -> String {
    let rest = other(hand);
    let spans: Vec<String> = triples
        .iter()
        .map(|cells| span(line, cells[0], cells[2]))
        .collect();
    match spans.len() {
        1 => format!(
            "{} are empty: they cannot all three be {rest}, \
             so at least one of them is {hand}.",
            spans.concat()
        ),
        _ => format!(
            "{} are empty: no three {rest} may stand in a row, \
             so each of these runs of three holds at least one {hand}.",
            listed(&spans)
        ),
    }
}

/// The sentences that count the `groups` groups named before them with
/// the `count` cells that hold `hand`: together they are all that the line
/// may hold. They start with a small letter.
fn counted_groups(line: Line, hand: Hand, groups: usize, count: usize, quota: usize) -> String {
    let cells = if count == 1 { "cell" } else { "cells" };
    let room = format!(
        "the {} already holds {hand} in {count} {cells} and may hold it in {quota}",
        noun(line)
    );
    match groups {
        1 => format!(
            "{room}, so exactly one of them is {hand} \
             and no {hand} is left for the other empty cells."
        ),
        groups => format!(
            "together these {groups} groups hold at least {groups} {hand}. {}, \
             so each group holds exactly one {hand} \
             and no {hand} is left for the other empty cells.",
            capitalised(&room)
        ),
    }
}

/// The sentence that adds the groups named before it to the `count` cells
/// that hold `hand`.
fn used_up(line: Line, hand: Hand, count: usize, quota: usize) -> String {
    let placed = match count {
        0 => String::new(),
        1 => format!("with the 1 cell that already holds {hand}, "),
        count => format!("with the {count} cells that already hold {hand}, "),
    };
    capitalised(&format!(
        "{placed}that makes {quota}, as many as the {} may hold.",
        noun(line)
    ))
}

/// Why the missing hand of a line cannot go into a blocked cell, as the
/// end of a sentence about that hand.
fn blocked_text(puzzle: &Puzzle, line: Line, blocked: &Blocked) -> String {
    let place = places(line, &[blocked.cell]);
    match blocked.witness {
        Witness::Triple { cells, hand } => format!(
            "cannot go into {place}: {} would then hold {hand} three times in a row.",
            span(line, cells[0], cells[2])
        ),
        Witness::Sign { edge } => format!(
            "cannot go into {place}: that would break the {} sign between {}.",
            symbol_on(puzzle, edge),
            places(line, &ends(edge))
        ),
    }
}

fn other(hand: Hand) -> Hand {
    match hand {
        Hand::Rock => Hand::Paper,
        Hand::Paper | Hand::Scissors => Hand::Rock,
    }
}

/// The four cells of the block around `edge`, an `=` in `line`.
fn block(line: Line, edge: Edge) -> String {
    let position = edge.position();
    span(
        line,
        line.cell(position.saturating_sub(1)),
        line.cell(position.saturating_add(2)),
    )
}

/// What a sign of this game says about the two cells that it joins.
fn meaning(sign: Sign) -> &'static str {
    match sign {
        Sign::Same => "they hold the same hand",
        Sign::Differ => "they hold different hands",
        Sign::FirstWins | Sign::SecondWins => "one of them wins",
    }
}
