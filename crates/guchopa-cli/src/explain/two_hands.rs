//! The words for the two-hand game: what each reason of its steps rests on,
//! and what goes wrong at the end of a what-if.
//!
//! A cell that does not hold one hand holds the other, so every step of
//! this game fills cells, and its last sentence says with what.

use guchopa_core::{Cell, Edge, Hand, Line, Puzzle, Sign, Violation};
use guchopa_solver::logic::{
    Action, Blocked, CappedPair, Contradiction, Implication, Reason, Step, Witness,
};

use super::line_of;
use super::what_if::{Telling, WhatIf};
use super::words::{
    capitalised, cell_name, cross_noun, ends, letters, line_name, listed, listed_apart, noun,
    number_in, places, span, symbol, symbol_on,
};

#[cfg(test)]
mod tests;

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

    fn dead_end(&self, contradiction: &Contradiction) -> String {
        broken_rule(self.puzzle, contradiction)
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
            let rules = restrictions(puzzle, *line, completions, actions);
            let completions: Vec<String> = completions.iter().map(|hands| letters(hands)).collect();
            let direction = match line {
                Line::Row(_) => "from left to right",
                Line::Col(_) => "from top to bottom",
            };
            // A step lists every completion of its line, so the list is
            // all there is. The text says so and names what rules the
            // other ways out, so that the reader knows what to check.
            match total {
                1 => format!(
                    "{} can be completed in one way only, {direction}: {}. \
                     Every other way to fill the {} breaks a rule: {rules}.",
                    line_name(*line),
                    listed(&completions),
                    noun(*line)
                ),
                total => format!(
                    "{} can be completed in {total} ways, {direction}: {}. \
                     These are all the ways to fill the {} without breaking a rule: {rules}. \
                     A cell that holds the same hand in all of them is certain.",
                    line_name(*line),
                    listed(&completions),
                    noun(*line)
                ),
            }
        }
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

/// What the completions of a `line-enumeration` have to respect, as the
/// parts of one sentence: how many cells of `line` each hand still needs,
/// the signs at its empty cells, and the rule against three equal hands.
/// Every way to fill the line that is not listed breaks one of them.
///
/// The step does not name the empty cells of its line, but it shows them:
/// they are the cells that it fills and the cells in which its completions
/// differ, since it fills every empty cell that holds one hand in all of
/// them.
fn restrictions(
    puzzle: &Puzzle,
    line: Line,
    completions: &[Vec<Hand>],
    actions: &[Action],
) -> String {
    let no_three = "no three equal hands may stand in a row";
    let Some(first) = completions.first() else {
        return String::from(no_three);
    };
    let n = puzzle.size();
    let hand_at = |hands: &[Hand], pos: u8| hands.get(usize::from(pos)).copied();
    let empty = |pos: u8| {
        let differs = |hands: &Vec<Hand>| hand_at(hands, pos) != hand_at(first, pos);
        let filled = |action: &Action| action.cell() == line.cell(pos);
        completions.iter().any(differs) || actions.iter().any(filled)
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
    // A sign between two placed cells holds already and rules nothing out.
    // The signs of a kind are told together, the kind first that comes
    // first in the line.
    let mut signs: Vec<(Sign, Vec<String>)> = Vec::new();
    for pos in 0..n.saturating_sub(1) {
        let edge = line.edge(pos);
        let Some(sign) = puzzle.signs().get(edge) else {
            continue;
        };
        if empty(pos) || empty(pos + 1) {
            let joined = format!("in {}", places(line, &ends(edge)));
            match signs.iter_mut().find(|(kind, _)| *kind == sign) {
                Some((_, all)) => all.push(joined),
                None => signs.push((sign, vec![joined])),
            }
        }
    }
    for (sign, joined) in &signs {
        let symbol = symbol(*sign, line.dir());
        rules.push(match joined.as_slice() {
            [one] => format!("an {symbol} sign joins the cells {one}"),
            all => format!("{symbol} signs join the cells {}", listed(all)),
        });
    }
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
/// starts with a small letter: two empty neighbours beside a placed cell
/// with the other hand cannot both hold that other hand.
fn capped_pairs(line: Line, capped: &[CappedPair], hand: Hand) -> String {
    let rest = other(hand);
    let beside = |pair: &CappedPair| format!("the {rest} in {}", places(line, &[pair.cap]));
    if let [pair] = capped {
        // The three cells that would hold the other hand: the pair with
        // its cap before or behind it.
        let (first, last) = if number_in(line, pair.cap) < number_in(line, pair.cells[0]) {
            (pair.cap, pair.cells[1])
        } else {
            (pair.cells[0], pair.cap)
        };
        return format!(
            "the empty cells in {} lie next to {}: if both were {rest}, \
             {} would hold {rest} three times in a row, so at least one of them is {hand}.",
            places(line, &pair.cells),
            beside(pair),
            span(line, first, last)
        );
    }
    let mut named: Vec<String> = Vec::new();
    for (index, pair) in capped.iter().enumerate() {
        let cells = places(line, &pair.cells);
        named.push(
            match index.checked_sub(1).map(|before| capped[before].cap) {
                None => format!("the empty cells in {cells} lie next to {}", beside(pair)),
                Some(cap) if cap == pair.cap => format!("so do those in {cells}"),
                Some(_) => format!("those in {cells} next to {}", beside(pair)),
            },
        );
    }
    // The names of the pairs hold an "and" themselves.
    format!(
        "{}: two {rest} in such a pair would stand three in a row with the {rest} \
         next to it, so each of these pairs holds at least one {hand}.",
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

/// The rule that is broken at the end of a what-if, as a sentence about the
/// board.
///
/// # Panics
///
/// Panics if the contradiction belongs to the three-hand game or is one of
/// two hands for a cell, which the frame of a what-if tells itself.
fn broken_rule(puzzle: &Puzzle, contradiction: &Contradiction) -> String {
    let Contradiction::Rule { violation } = *contradiction else {
        panic!("no rule of the two-hand game is broken here: {contradiction:?}");
    };
    let quota = puzzle.rules().quota(puzzle.size());
    match violation {
        Violation::Triple { line, start, hand } => format!(
            "Now {} holds {hand} three times in a row, in {}.",
            line_name(line),
            span(line, line.cell(start), line.cell(start.saturating_add(2)))
        ),
        Violation::Quota { line, hand, count } => format!(
            "Now {} holds {hand} in {count} cells, but it may hold it in {quota} only.",
            line_name(line)
        ),
        Violation::Sign { edge } => {
            let sign = puzzle.signs().get(edge);
            let hands = match sign {
                Some(Sign::Same) => "different hands",
                _ => "equal hands",
            };
            format!(
                "Now the {} sign in {} joins two {hands}, in {}.",
                symbol_on(puzzle, edge),
                line_name(edge.line()),
                places(edge.line(), &ends(edge))
            )
        }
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
