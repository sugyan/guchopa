//! The words of the tool for hints and for the steps of the logic solver.
//!
//! A hint is told the way a person would tell it to another: where to
//! look, what is there, and what follows. Rows, columns and the cells of a
//! line are counted from 1, and inside a sentence about one line a cell is
//! named by what tells it apart there: its column in a row, its row in a
//! column. Every text that a hint can show is in this module.

use guchopa_core::{Cell, Edge, Hand, Line, Puzzle, Sign, Violation};
use guchopa_solver::logic::{
    Action, Blocked, CappedPair, Contradiction, Hint, Implication, Reason, Step, Technique,
    Witness, chain_length, deductions,
};

/// What `guchopa hint` prints for `hint`, a hint for a board of `puzzle`.
/// The text has one or more lines and no line break at its end.
pub fn hint_text(puzzle: &Puzzle, hint: &Hint) -> String {
    match hint {
        Hint::Mistakes { cells } => {
            let names: Vec<String> = cells.iter().map(|&cell| cell_name(cell)).collect();
            let count = match names.len() {
                1 => String::from("1 entry is"),
                count => format!("{count} entries are"),
            };
            format!("{count} wrong: {}.", names.join("; "))
        }
        Hint::Step(step) => step_text(puzzle, step),
        Hint::Solved => String::from("The board is solved."),
        Hint::Stuck => String::from("No technique finds a step on this board."),
    }
}

/// One step in full: the technique with its tier, what the step rests on
/// and what follows.
fn step_text(puzzle: &Puzzle, step: &Step) -> String {
    let technique = step.technique;
    let tier = technique.difficulty();
    match &step.reason {
        Reason::WhatIf {
            cell,
            assumed,
            chain,
            contradiction,
        } => {
            // A deduction is one instance of a technique in one round, and
            // it is told once, with all the cells that the chain takes
            // from it.
            let mut told: Vec<&[Implication]> = deductions(chain).collect();
            let length = match chain_length(chain, contradiction) {
                1 => String::from("1 deduction"),
                count => format!("{count} deductions"),
            };
            let mut text = format!("{technique} ({tier}), a chain of {length}\n");
            text += &format!("Suppose {} holds {assumed}.", cell_name(*cell));
            // The two deductions that give one cell both hands are no
            // facts of their own: they are the two halves of the
            // contradiction and are told with it.
            let clash = match contradiction {
                Contradiction::Conflict { cell } => clash(&told, *cell),
                Contradiction::Rule { .. }
                | Contradiction::NoHand { .. }
                | Contradiction::NoPlace { .. } => None,
            };
            if let Some((first, second)) = clash {
                told.remove(second);
                told.remove(first);
            }
            // The deductions of a round are found together, on the board
            // as the rounds before left it, so one can speak of a cell as
            // empty that the one above it fills. The heading of a round
            // with several of them says that they stand side by side.
            let rounds: Vec<&[&[Implication]]> =
                told.chunk_by(|a, b| a[0].round == b[0].round).collect();
            for (index, round) in rounds.iter().enumerate() {
                text += match index {
                    0 => " That forces",
                    _ => "Which in turn forces",
                };
                text += match round.len() {
                    1 => ":\n",
                    _ => " at the same time:\n",
                };
                for group in *round {
                    let moves: Vec<Action> = group.iter().map(|link| link.action).collect();
                    let reason = &group[0].reason;
                    text += &format!(
                        "  - {}: {}{}\n",
                        capitalised(&placements(line_of(reason), &moves)),
                        link_premise(puzzle, reason, &moves),
                        pair_rest(chain, reason)
                    );
                }
            }
            if rounds.is_empty() {
                text += "\n";
            }
            text += &contradiction_text(puzzle, chain, contradiction);
            text += &format!("\nSo {} cannot hold {assumed}", cell_name(*cell));
            // With two hands the cell holds the other one. With three it is
            // left with two.
            if let Some(Action::Place { hand, .. }) = step.actions.first() {
                text += &format!(": it is {hand}");
            }
            text + "."
        }
        reason => format!(
            "{technique} ({tier})\n{}\nSo {}.",
            capitalised(&premise(puzzle, reason, &step.actions)),
            placements(line_of(reason), &step.actions)
        ),
    }
}

/// One step on one line, for a list of steps: its number, the technique,
/// the cells with the hands that go into them, such as `r2c3=P`, and the
/// length of the chain of a what-if.
pub fn step_line(number: usize, step: &Step) -> String {
    let mut text = format!("{number:>3}  {:<17}", step.technique);
    for action in &step.actions {
        let Cell { row, col } = action.cell();
        let (row, col) = (usize::from(row) + 1, usize::from(col) + 1);
        let relation = match action {
            Action::Place { .. } => '=',
            Action::Eliminate { .. } => '!',
        };
        let letter = action.hand().letter();
        text += &format!(" r{row}c{col}{relation}{letter}");
    }
    if let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = &step.reason
    {
        text += &format!("  (chain of {})", chain_length(chain, contradiction));
    }
    text
}

/// The positions in `told` of the two deductions that give `cell` both
/// hands at the end of a chain: they are of the last round, and each of
/// them is in the chain for that cell alone.
fn clash(told: &[&[Implication]], cell: Cell) -> Option<(usize, usize)> {
    let last = told.last()?[0].round;
    let mut halves = (0..told.len()).filter(|&index| match told[index] {
        [link] => link.round == last && link.action.cell() == cell,
        _ => false,
    });
    let (first, second) = (halves.next()?, halves.next()?);
    let disagree = told[first][0].action.hand() != told[second][0].action.hand();
    (halves.next().is_none() && disagree).then_some((first, second))
}

/// The line that a reason is about. A what-if is about no line; its cell
/// is named by its row.
fn line_of(reason: &Reason) -> Line {
    match reason {
        Reason::Pair { line, .. }
        | Reason::Sandwich { line, .. }
        | Reason::QuotaFull { line, .. }
        | Reason::EqualPairCapped { line, .. }
        | Reason::EqualPairQuota { line, .. }
        | Reason::CrossPairCount { line, .. }
        | Reason::LastOne { line, .. }
        | Reason::LastPair { line, .. }
        | Reason::GroupCount { line, .. }
        | Reason::BalancedBlock { line, .. }
        | Reason::LineEnumeration { line, .. }
        | Reason::LastPlace { line, .. }
        | Reason::LineCount { line, .. }
        | Reason::HandFit { line, .. }
        | Reason::LineFit { line, .. } => *line,
        Reason::Sign { edge, .. } => edge.line(),
        Reason::LastHand { cell, .. } | Reason::WhatIf { cell, .. } => Line::Row(cell.row),
    }
}

/// What a reason other than a what-if rests on, as one or more sentences
/// that start with a small letter. `actions` are the moves of its step.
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
                symbol(Some(*sign)),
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
                    symbol(puzzle.signs().get(edge)),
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
        // The reasons of the three-hand game are told in short, without
        // what rules a hand out. The tool refuses puzzles of that game for
        // now, so nobody gets to read them.
        Reason::LastHand { cell, excluded, .. } => format!(
            "{} can hold neither {} nor {}.",
            cell_name(*cell),
            excluded[0].hand,
            excluded[1].hand
        ),
        Reason::LastPlace { line, hand, .. } => {
            let count = actions.len();
            format!(
                "in {}, {hand} has to go into {}, and only {count} of the empty cells can \
                 hold it.",
                line_name(*line),
                more_cells(count)
            )
        }
        Reason::LineCount {
            line, hand, need, ..
        } => format!(
            "in {}, {hand} has to go into exactly {}. Some of the ways to fill the empty \
             cells, with those that signs tie together filled as one, would put it into more \
             cells than that or into fewer.",
            line_name(*line),
            more_cells(usize::from(*need))
        ),
        Reason::HandFit {
            line,
            hand,
            need,
            fits,
            ..
        } => {
            let fits: Vec<String> = fits.iter().map(|cells| places(*line, cells)).collect();
            format!(
                "in {}, {hand} has to go into exactly {}, and only this choice is left for \
                 it: {}.",
                line_name(*line),
                more_cells(usize::from(*need)),
                fits.join(", or ")
            )
        }
        Reason::LineFit {
            line, completions, ..
        } => {
            let completions: Vec<String> = completions.iter().map(|hands| letters(hands)).collect();
            format!(
                "{} can only be completed like this: {}.",
                line_name(*line),
                completions.join(", or ")
            )
        }
        Reason::WhatIf { cell, assumed, .. } => format!(
            "{} cannot hold {assumed}, as trying it out shows.",
            cell_name(*cell)
        ),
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
        let symbol = symbol(Some(*sign));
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
            // The names of the pairs hold an "and" themselves.
            let all = match pairs.split_last() {
                Some((last, rest)) if !rest.is_empty() => {
                    format!("{}, and {last}", rest.join(", "))
                }
                _ => pairs.concat(),
            };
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
            symbol(puzzle.signs().get(edge)),
            places(line, &ends(edge))
        ),
    }
}

/// What goes wrong at the end of `chain`, as one statement.
///
/// A broken rule is a sentence about the board. Two hands for one cell
/// are a sentence with the two deductions that give them, each with what
/// it rests on: neither hand is a fact of the board, so neither is told
/// as one.
fn contradiction_text(
    puzzle: &Puzzle,
    chain: &[Implication],
    contradiction: &Contradiction,
) -> String {
    let quota = puzzle.rules().quota(puzzle.size());
    match *contradiction {
        Contradiction::Conflict { cell } => {
            // The two moves that disagree are in the last round.
            let last = chain.last().map_or(0, |link| link.round);
            let moves = chain.iter().filter(|link| link.round == last);
            let moves: Vec<&Implication> =
                moves.filter(|link| link.action.cell() == cell).collect();
            let hands: Vec<String> = moves
                .iter()
                .map(|link| link.action.hand().to_string())
                .collect();
            let mut text = format!(
                "Now {} would have to be {} at once",
                cell_name(cell),
                listed(&hands)
            );
            let told: Vec<&[Implication]> = deductions(chain).collect();
            if clash(&told, cell).is_none() {
                return text + ".";
            }
            text += ":";
            for link in moves {
                text += &format!(
                    "\n  - {}, because {}{}",
                    link.action.hand(),
                    link_premise(puzzle, &link.reason, &[link.action]),
                    pair_rest(chain, &link.reason)
                );
            }
            text
        }
        Contradiction::Rule { violation } => match violation {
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
                    symbol(sign),
                    line_name(edge.line()),
                    places(edge.line(), &ends(edge))
                )
            }
        },
        // Told in short, like the reasons of the three-hand game.
        Contradiction::NoHand { cell, .. } => {
            format!("Now {} cannot hold any hand.", cell_name(cell))
        }
        Contradiction::NoPlace {
            line,
            hand,
            ref cells,
            ref blocked,
        } => format!(
            "Now {} holds {hand} {} times and needs it {quota} times, but {} of its empty \
             cells cannot hold it, and the others are too few.",
            line_name(line),
            cells.len(),
            blocked.len()
        ),
    }
}

/// The cells and hands of `actions`, which all lie in `line`, as the main
/// part of a sentence: `row 2, column 3 is paper` for a single cell, and
/// `in row 2, columns 1 and 4 are paper and column 3 is not rock` for
/// several, where cells that take or that lose the same hand stand
/// together.
fn placements(line: Line, actions: &[Action]) -> String {
    let told = |action: &Action| match action {
        Action::Place { hand, .. } => hand.to_string(),
        Action::Eliminate { hand, .. } => format!("not {hand}"),
    };
    if let [action] = actions {
        return format!("{} is {}", cell_name(action.cell()), told(action));
    }
    let mut groups: Vec<(String, Vec<Cell>)> = Vec::new();
    for action in actions {
        let told = told(action);
        match groups.iter_mut().find(|(group, _)| *group == told) {
            Some((_, cells)) => cells.push(action.cell()),
            None => groups.push((told, vec![action.cell()])),
        }
    }
    let parts: Vec<String> = groups
        .iter()
        .map(|(told, cells)| {
            let verb = if cells.len() == 1 { "is" } else { "are" };
            format!("{} {verb} {told}", places(line, cells))
        })
        .collect();
    format!("in {}, {}", line_name(line), parts.join(" and "))
}

fn other(hand: Hand) -> Hand {
    match hand {
        Hand::Rock => Hand::Paper,
        Hand::Paper | Hand::Scissors => Hand::Rock,
    }
}

/// `1 more cell` or `2 more cells`.
fn more_cells(count: usize) -> String {
    let cells = if count == 1 { "cell" } else { "cells" };
    format!("{count} more {cells}")
}

/// `row` or `column`.
fn noun(line: Line) -> &'static str {
    match line {
        Line::Row(_) => "row",
        Line::Col(_) => "column",
    }
}

/// What tells the cells of `line` apart: `column` in a row, `row` in a
/// column.
fn cross_noun(line: Line) -> &'static str {
    match line {
        Line::Row(_) => "column",
        Line::Col(_) => "row",
    }
}

/// `row 2` or `column 3`.
fn line_name(line: Line) -> String {
    let (Line::Row(index) | Line::Col(index)) = line;
    format!("{} {}", noun(line), usize::from(index) + 1)
}

/// `row 2, column 3`.
fn cell_name(cell: Cell) -> String {
    let (row, col) = (usize::from(cell.row) + 1, usize::from(cell.col) + 1);
    format!("row {row}, column {col}")
}

/// The number that tells `cell` apart in `line`, counted from 1.
fn number_in(line: Line, cell: Cell) -> usize {
    let index = match line {
        Line::Row(_) => cell.col,
        Line::Col(_) => cell.row,
    };
    usize::from(index) + 1
}

/// Cells of `line` by what tells them apart: `column 4`, `columns 4 and
/// 5` or `rows 1, 2 and 6`.
fn places(line: Line, cells: &[Cell]) -> String {
    let numbers: Vec<String> = cells
        .iter()
        .map(|&cell| number_in(line, cell).to_string())
        .collect();
    let plural = if numbers.len() == 1 { "" } else { "s" };
    format!("{}{plural} {}", cross_noun(line), listed(&numbers))
}

/// Neighbouring cells of `line` from `first` to `last`: `columns 3 to 5`.
fn span(line: Line, first: Cell, last: Cell) -> String {
    format!(
        "{}s {} to {}",
        cross_noun(line),
        number_in(line, first),
        number_in(line, last)
    )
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

/// The two cells of an edge.
fn ends(edge: Edge) -> [Cell; 2] {
    [edge.first(), edge.second()]
}

/// The mark of a sign of the two-hand game in the text format.
fn symbol(sign: Option<Sign>) -> &'static str {
    match sign {
        Some(Sign::Same) => "=",
        Some(Sign::Differ) => "x",
        Some(Sign::FirstWins | Sign::SecondWins) | None => "",
    }
}

/// What a sign says about the two cells that it joins.
fn meaning(sign: Sign) -> &'static str {
    match sign {
        Sign::Same => "they hold the same hand",
        Sign::Differ => "they hold different hands",
        Sign::FirstWins => "the first one wins",
        Sign::SecondWins => "the second one wins",
    }
}

/// The hands of a line as letters: `R R P P R P`.
fn letters(hands: &[Hand]) -> String {
    let letters: Vec<String> = hands.iter().map(|hand| hand.letter().to_string()).collect();
    letters.join(" ")
}

/// `a`, `a and b` or `a, b and c`.
fn listed(items: &[String]) -> String {
    match items.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => items.concat(),
    }
}

/// `text` with a capital first letter.
fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The techniques with the number of steps that each made in `steps`, in
/// the order of the ladder. A technique without a step is left out.
pub fn technique_counts(steps: &[Step]) -> Vec<(Technique, usize)> {
    Technique::LADDER
        .into_iter()
        .map(|technique| {
            let made = steps.iter().filter(|step| step.technique == technique);
            (technique, made.count())
        })
        .filter(|&(_, count)| count > 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use guchopa_core::Board;
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
    use guchopa_solver::logic::{Excluded, Exclusion, LogicSolver};

    use super::*;

    fn puzzle(text: &str) -> Puzzle {
        text.parse().expect("the text draws a puzzle")
    }

    /// The step that the solver takes first on the board that `text`
    /// draws, where every hand counts as placed.
    fn first_step(text: &str) -> Step {
        let puzzle = puzzle(text);
        let step = LogicSolver::default().next_step(&puzzle, puzzle.givens());
        step.unwrap().expect("the board has a step")
    }

    /// The words for the first step on the board that `text` draws, line
    /// by line.
    fn told(text: &str) -> Vec<String> {
        let hint = Hint::Step(first_step(text));
        let told = hint_text(&puzzle(text), &hint);
        told.lines().map(String::from).collect()
    }

    #[test]
    fn a_pair_and_a_sandwich_are_told_with_their_line() {
        let pair = told(
            "
            +---------+
            | P P R=R |
            |         |
            | R R . . |
            |         |
            | RxP . . |
            |         |
            | P R R P |
            +---------+",
        );
        assert_eq!(
            pair,
            [
                "pair (easy)",
                "In row 2, the cells in columns 1 and 2 both hold rock. \
                 A third rock next to them would make three in a row.",
                "So row 2, column 3 is paper.",
            ]
        );

        let sandwich = told(
            "
            +---------+
            | . P .=. |
            |         |
            | . . . . |
            |         |
            | RxP . . |
            |         |
            | . . R . |
            +---------+",
        );
        assert_eq!(
            sandwich,
            [
                "sandwich (easy)",
                "In column 2, the empty cell in row 2 lies between two cells that hold paper. \
                 A third paper there would make three in a row.",
                "So row 2, column 2 is rock.",
            ]
        );
    }

    #[test]
    fn a_sign_and_a_full_quota_are_told() {
        let sign = told(
            "
            +---------+
            | .x. P R |
            |         |
            | . . . P |
            |         |
            | . . . R |
            |   =     |
            | P R R P |
            +---------+",
        );
        assert_eq!(
            sign,
            [
                "sign (easy)",
                "In column 2, an = sign joins the cells in rows 3 and 4: \
                 they hold the same hand. The cell in row 4 holds rock.",
                "So row 3, column 2 is rock.",
            ]
        );

        let quota = told(
            "
            +---------+
            | . P .=. |
            |         |
            | . R . . |
            |         |
            | RxP . . |
            |         |
            | . . R . |
            +---------+",
        );
        assert_eq!(
            quota,
            [
                "quota-full (easy)",
                "Column 2 already holds paper in 2 cells, as many as a column may hold.",
                "So row 4, column 2 is rock.",
            ]
        );
    }

    #[test]
    fn the_equal_pairs_are_told_with_what_stops_them() {
        let capped = told(
            "
            +---------+
            | PxRxP R |
            | =       |
            | P . . . |
            |       = |
            | R . . . |
            |         |
            | R . . . |
            +---------+",
        );
        assert_eq!(
            capped,
            [
                "equal-pair-capped (medium)",
                "In column 4, an = sign joins the empty cells in rows 2 and 3: \
                 they hold the same hand. Next to them, the cell in row 1 holds rock, \
                 so rock in both would make three in a row.",
                "So in column 4, rows 2 and 3 are paper.",
            ]
        );

        let quota = told(
            "
            +---------+
            | R . . . |
            |         |
            | . . . . |
            |         |
            | .=. . . |
            | = =     |
            | . . . . |
            +---------+",
        );
        assert_eq!(
            quota,
            [
                "equal-pair-quota (medium)",
                "In column 1, an = sign joins the empty cells in rows 3 and 4: \
                 they hold the same hand. The column may hold rock in 2 cells and \
                 already does in 1, so there is no room for two more.",
                "So in column 1, rows 3 and 4 are paper.",
            ]
        );
    }

    #[test]
    fn cross_pairs_are_counted_with_the_placed_cells() {
        let one = told(
            "
            +---------+
            | P R .x. |
            |       x |
            | R P . . |
            |       x |
            | P R . . |
            |         |
            | R PxR P |
            +---------+",
        );
        assert_eq!(
            one,
            [
                "cross-pair-count (medium)",
                "In column 4, an x sign joins the empty cells in rows 1 and 2: \
                 exactly one of them is paper. With the 1 cell that already holds paper, \
                 that makes 2, as many as the column may hold.",
                "So row 3, column 4 is rock.",
            ]
        );

        let two = told(
            "
            +-------------+
            | P R . . . . |
            |     x     = |
            | . P .x. . . |
            |             |
            | . R P . . . |
            |             |
            | R . .=. . P |
            |   x     =   |
            | P .x. . . R |
            |     x       |
            | RxP . . . . |
            +-------------+",
        );
        assert_eq!(
            two,
            [
                "cross-pair-count (medium)",
                "In column 3, x signs join the empty cells in rows 1 and 2, and rows 5 and 6: \
                 each pair holds paper exactly once. With the 1 cell that already holds paper, \
                 that makes 3, as many as the column may hold.",
                "So row 4, column 3 is rock.",
            ]
        );
    }

    #[test]
    fn a_last_one_names_every_blocked_cell_and_what_is_left() {
        let one_left = told(
            "
            +-------------+
            | P R R P P R |
            |             |
            | . . P R P . |
            |             |
            | . . R P R . |
            |     = x     |
            | P P R R P R |
            |             |
            | . . PxR R P |
            |         =   |
            | . R P P R . |
            +-------------+",
        );
        assert_eq!(
            one_left,
            [
                "last-one (medium)",
                "Column 2 needs exactly one more rock; its other empty cells will be paper. \
                 The rock cannot go into row 2: rows 3 to 5 would then hold paper three times \
                 in a row. It cannot go into row 5: rows 2 to 4 would then hold paper three \
                 times in a row. That leaves row 3 for it.",
                "So in column 2, rows 2 and 5 are paper and row 3 is rock.",
            ]
        );

        let two_left = told(
            "
            +-------------+
            | R . P . . . |
            |             |
            | R R P . . . |
            |             |
            | P . R . .=. |
            |             |
            | R P P R R P |
            |             |
            | P . R . . . |
            |     =       |
            | P R R P P R |
            +-------------+",
        );
        assert_eq!(
            two_left,
            [
                "last-one (medium)",
                "Row 2 needs exactly one more rock; its other empty cells will be paper. \
                 The rock cannot go into column 6: columns 3 to 5 would then hold paper three \
                 times in a row. That leaves columns 4 and 5 for it.",
                "So row 2, column 6 is paper.",
            ]
        );
    }

    /// The words for `step` as a hint on the board that `text` draws, line
    /// by line.
    fn told_of(text: &str, step: Step) -> Vec<String> {
        let told = hint_text(&puzzle(text), &Hint::Step(step));
        told.lines().map(String::from).collect()
    }

    fn place(row: u8, col: u8, hand: Hand) -> Action {
        Action::Place {
            cell: Cell::new(row, col),
            hand,
        }
    }

    /// The step of a `last-pair` for rock in the fifth row of a board of
    /// six, with the `=` between the first two cells.
    fn last_pair(cells: &[Cell], witness: Witness) -> Step {
        Step {
            technique: Technique::LastPair,
            actions: vec![place(4, 0, P), place(4, 1, P)],
            reason: Reason::LastPair {
                line: Line::Row(4),
                edge: Line::Row(4).edge(0),
                hand: R,
                cells: cells.to_vec(),
                witness,
            },
        }
    }

    #[test]
    fn a_last_pair_is_told_with_what_breaks() {
        let row = |fifth: &str| {
            format!(
                "
                +-------------+
                | . . . . . . |
                |             |
                | . . . . . . |
                |             |
                | . . . . . . |
                |             |
                | . . . . . . |
                |             |
                | {fifth} |
                |             |
                | . . . . . . |
                +-------------+"
            )
        };
        let cells = |from: u8| {
            [
                Cell::new(4, from),
                Cell::new(4, from + 1),
                Cell::new(4, from + 2),
            ]
        };

        // Three of the other hand behind the pair.
        let behind = Witness::Triple {
            cells: cells(2),
            hand: P,
        };
        assert_eq!(
            told_of(&row(".=. . . P R"), last_pair(&[Cell::new(4, 5)], behind)),
            [
                "last-pair (medium)",
                "Row 5 needs exactly two more rock. An = sign joins the empty cells in \
                 columns 1 and 2: they hold the same hand. If both were rock, every other \
                 empty cell of the row would be paper, and columns 3 to 5 would hold paper \
                 three times in a row.",
                "So in row 5, columns 1 and 2 are paper.",
            ]
        );

        // A sign between two of the other cells.
        let sign = Witness::Sign {
            edge: Line::Row(4).edge(4),
        };
        assert_eq!(
            told_of(&row(".=. . R .x."), last_pair(&[Cell::new(4, 3)], sign))[1],
            "Row 5 needs exactly two more rock. An = sign joins the empty cells in \
             columns 1 and 2: they hold the same hand. If both were rock, every other \
             empty cell of the row would be paper, and that would break the x sign between \
             columns 5 and 6."
        );

        // Three of the hand itself: the pair and the cell beside it.
        let beside = Witness::Triple {
            cells: cells(0),
            hand: R,
        };
        assert_eq!(
            told_of(&row(".=. R . . P"), last_pair(&[Cell::new(4, 2)], beside))[1],
            "Row 5 needs exactly two more rock. An = sign joins the empty cells in \
             columns 1 and 2: they hold the same hand. If both were rock, columns 1 to 3 \
             would hold rock three times in a row."
        );
    }

    /// A step of a `group-count` for paper in `line`: the positions of the
    /// cells that hold paper, of the `x` signs, of the first cell of every
    /// capped pair with that of its cap, of the first cell of every run of
    /// three, and of the cells that the step fills with rock.
    fn group_count(
        line: Line,
        held: &[u8],
        pairs: &[u8],
        capped: &[(u8, u8)],
        triples: &[u8],
        filled: &[u8],
    ) -> Step {
        let actions = filled.iter().map(|&pos| Action::Place {
            cell: line.cell(pos),
            hand: R,
        });
        Step {
            technique: Technique::GroupCount,
            actions: actions.collect(),
            reason: Reason::GroupCount {
                line,
                hand: P,
                cells: held.iter().map(|&pos| line.cell(pos)).collect(),
                pairs: pairs.iter().map(|&pos| line.edge(pos)).collect(),
                capped: capped
                    .iter()
                    .map(|&(first, cap)| CappedPair {
                        cells: [line.cell(first), line.cell(first + 1)],
                        cap: line.cell(cap),
                    })
                    .collect(),
                triples: triples
                    .iter()
                    .map(|&first| [line.cell(first), line.cell(first + 1), line.cell(first + 2)])
                    .collect(),
            },
        }
    }

    /// An empty board of size `n`. The tests of the `group-count` tell
    /// steps on it that they build by hand: the words of that reason need
    /// the size of the board only.
    fn empty(n: usize) -> String {
        let frame = format!("+{}+", "-".repeat(2 * n + 1));
        let cells = format!("| {} |", vec!["."; n].join(" "));
        let between = format!("| {} |", " ".repeat(2 * n - 1));
        let mut lines = vec![frame.clone()];
        for row in 0..n {
            if row > 0 {
                lines.push(between.clone());
            }
            lines.push(cells.clone());
        }
        lines.push(frame);
        lines.join("\n")
    }

    #[test]
    fn a_group_count_names_every_kind_of_group_once() {
        // The fourth column holds `. . . P R . . P` with an `x` between
        // its first two cells.
        let column = group_count(Line::Col(3), &[3, 7], &[0], &[(5, 4)], &[], &[2]);
        assert_eq!(
            told_of(&empty(8), column),
            [
                "group-count (hard)",
                "In column 4, an x sign joins the empty cells in rows 1 and 2: exactly one \
                 of them is paper. The empty cells in rows 6 and 7 lie next to the rock in \
                 row 5: if both were rock, rows 5 to 7 would hold rock three times in a row, \
                 so at least one of them is paper. Together these 2 groups hold at least 2 \
                 paper. The column already holds paper in 2 cells and may hold it in 4, so \
                 each group holds exactly one paper and no paper is left for the other empty \
                 cells.",
                "So row 3, column 4 is rock.",
            ]
        );

        // The second row holds `P . . P . . . .` with an `x` between its
        // second and its third cell.
        let row = group_count(Line::Row(1), &[0, 3], &[1], &[], &[4], &[7]);
        assert_eq!(
            told_of(&empty(8), row),
            [
                "group-count (hard)",
                "In row 2, an x sign joins the empty cells in columns 2 and 3: exactly one \
                 of them is paper. Columns 5 to 7 are empty: they cannot all three be rock, \
                 so at least one of them is paper. Together these 2 groups hold at least 2 \
                 paper. The row already holds paper in 2 cells and may hold it in 4, so each \
                 group holds exactly one paper and no paper is left for the other empty \
                 cells.",
                "So row 2, column 8 is rock.",
            ]
        );
    }

    #[test]
    fn a_group_count_tells_several_groups_of_a_kind_in_one_sentence() {
        // The first row holds `P . . R . . P .`: both pairs lie next to
        // the same rock.
        let shared = group_count(Line::Row(0), &[0, 6], &[], &[(1, 3), (4, 3)], &[], &[7]);
        assert_eq!(
            told_of(&empty(8), shared)[1],
            "In row 1, the empty cells in columns 2 and 3 lie next to the rock in column 4, \
             and so do those in columns 5 and 6: two rock in such a pair would stand three \
             in a row with the rock next to it, so each of these pairs holds at least one \
             paper. Together these 2 groups hold at least 2 paper. The row already holds \
             paper in 2 cells and may hold it in 4, so each group holds exactly one paper \
             and no paper is left for the other empty cells."
        );

        // The first column of a board of ten holds `R . . P . . R P . P`:
        // each pair has its own rock.
        let apart = group_count(Line::Col(0), &[3, 7, 9], &[], &[(1, 0), (4, 6)], &[], &[8]);
        assert_eq!(
            told_of(&empty(10), apart)[1],
            "In column 1, the empty cells in rows 2 and 3 lie next to the rock in row 1, \
             and those in rows 5 and 6 next to the rock in row 7: two rock in such a pair \
             would stand three in a row with the rock next to it, so each of these pairs \
             holds at least one paper. Together these 2 groups hold at least 2 paper. The \
             column already holds paper in 3 cells and may hold it in 5, so each group \
             holds exactly one paper and no paper is left for the other empty cells."
        );

        // The first row of the board holds `. . . P . . . P P .`, and the
        // second `P . . . . P . . . .` with an `x` behind its second and
        // behind its fourth cell.
        let runs = group_count(Line::Row(0), &[3, 7, 8], &[], &[], &[0, 4], &[9]);
        assert_eq!(
            told_of(&empty(10), runs)[1],
            "In row 1, columns 1 to 3 and columns 5 to 7 are empty: no three rock may stand \
             in a row, so each of these runs of three holds at least one paper. Together \
             these 2 groups hold at least 2 paper. The row already holds paper in 3 cells \
             and may hold it in 5, so each group holds exactly one paper and no paper is \
             left for the other empty cells."
        );
        let mixed = group_count(Line::Row(1), &[0, 5], &[1, 3], &[], &[6], &[9]);
        assert_eq!(
            told_of(&empty(10), mixed)[1],
            "In row 2, x signs join the empty cells in columns 2 and 3, and columns 4 and \
             5: each pair holds paper exactly once. Columns 7 to 9 are empty: they cannot \
             all three be rock, so at least one of them is paper. Together these 3 groups \
             hold at least 3 paper. The row already holds paper in 2 cells and may hold it \
             in 5, so each group holds exactly one paper and no paper is left for the other \
             empty cells."
        );
    }

    #[test]
    fn a_group_count_with_one_group_speaks_of_its_cells() {
        // The first row holds `R . . R P . P P`.
        let pair = group_count(Line::Row(0), &[4, 6, 7], &[], &[(1, 0)], &[], &[5]);
        assert_eq!(
            told_of(&empty(8), pair),
            [
                "group-count (hard)",
                "In row 1, the empty cells in columns 2 and 3 lie next to the rock in column \
                 1: if both were rock, columns 1 to 3 would hold rock three times in a row, \
                 so at least one of them is paper. The row already holds paper in 3 cells \
                 and may hold it in 4, so exactly one of them is paper and no paper is left \
                 for the other empty cells.",
                "So row 1, column 6 is rock.",
            ]
        );

        // The last column holds `. . . . P R P P`.
        let run = group_count(Line::Col(7), &[4, 6, 7], &[], &[], &[0], &[3]);
        assert_eq!(
            told_of(&empty(8), run)[1],
            "In column 8, rows 1 to 3 are empty: they cannot all three be rock, so at least \
             one of them is paper. The column already holds paper in 3 cells and may hold it \
             in 4, so exactly one of them is paper and no paper is left for the other empty \
             cells."
        );
    }

    #[test]
    fn a_balanced_block_is_told_with_its_pairs() {
        let alone = told(
            "
            +-------------+
            | . . R . PxR |
            |         x   |
            | . RxP . R . |
            |     =       |
            | . . P . .x. |
            |           = |
            | . . R . . . |
            |             |
            | . . .=. .=. |
            |             |
            | . . . P . . |
            +-------------+",
        );
        assert_eq!(
            alone,
            [
                "balanced-block (hard)",
                "In column 6, rows 2 to 5 are empty and an = sign joins the middle two. \
                 Whatever those two hold, the cells beside them hold the other hand, \
                 so the four cells hold rock exactly twice. With the 1 cell that already \
                 holds rock, that makes 3, as many as the column may hold.",
                "So row 6, column 6 is paper.",
            ]
        );

        let with_a_pair = told(
            "
            +-----------------+
            | . .x. PxR P R . |
            |                 |
            | . R . . . . P . |
            |           x     |
            | . P . . . . P . |
            |   =             |
            | . P . .x. . R . |
            |                 |
            | . R . . . . P . |
            |                 |
            | . . . P . . R . |
            |         x =     |
            | . . . R . . . . |
            | =               |
            | . . . . . . . . |
            +-----------------+",
        );
        assert_eq!(
            with_a_pair,
            [
                "balanced-block (hard)",
                "In column 6, rows 5 to 8 are empty and an = sign joins the middle two. \
                 Whatever those two hold, the cells beside them hold the other hand, \
                 so the four cells hold paper exactly twice. An x sign joins the empty cells \
                 in rows 2 and 3: exactly one of them is paper. With the 1 cell that already \
                 holds paper, that makes 4, as many as the column may hold.",
                "So row 4, column 6 is rock.",
            ]
        );
    }

    #[test]
    fn a_line_enumeration_lists_the_completions() {
        let two = told(
            "
            +-------------+
            | . . . . . . |
            |       =     |
            | . . . . . . |
            |             |
            | .=. . . . . |
            |             |
            | . . R P . . |
            |             |
            | . . .=. . . |
            |   =         |
            | . . . .x. . |
            +-------------+",
        );
        assert_eq!(
            two,
            [
                "line-enumeration (hard)",
                "Column 4 can be completed in 2 ways, from top to bottom: \
                 R R P P R P and P P R P R R. \
                 These are all the ways to fill the column without breaking a rule: \
                 the column needs 3 more rock and 2 more paper, an = sign joins the cells \
                 in rows 1 and 2, and no three equal hands may stand in a row. \
                 A cell that holds the same hand in all of them is certain.",
                "So row 5, column 4 is rock.",
            ]
        );

        // The most completions that a step lists.
        let three = told(
            "
            +-----------------+
            | R . . R . . .=. |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        assert_eq!(
            three,
            [
                "line-enumeration (hard)",
                "Row 1 can be completed in 3 ways, from left to right: \
                 R R P R P R P P, R P R R P R P P and R P P R P P R R. \
                 These are all the ways to fill the row without breaking a rule: \
                 the row needs 2 more rock and 4 more paper, an = sign joins the cells \
                 in columns 7 and 8, and no three equal hands may stand in a row. \
                 A cell that holds the same hand in all of them is certain.",
                "So row 1, column 5 is paper.",
            ]
        );

        let one = told(
            "
            +-----------------+
            | R . .=. . .=. . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            |                 |
            | . . . . . . . . |
            +-----------------+",
        );
        assert_eq!(
            one,
            [
                "line-enumeration (hard)",
                "Row 1 can be completed in one way only, from left to right: R R P P R P P R. \
                 Every other way to fill the row breaks a rule: the row needs 3 more rock \
                 and 4 more paper, = signs join the cells in columns 3 and 4 and in columns \
                 6 and 7, and no three equal hands may stand in a row.",
                "So in row 1, columns 2, 5 and 8 are rock and columns 3, 4, 6 and 7 are paper.",
            ]
        );
    }

    #[test]
    fn a_line_enumeration_names_what_its_completions_have_to_respect() {
        // The third column needs three of each hand and has two signs of
        // different kinds between its empty cells. The sign between the
        // two hands at its top holds already and is not named.
        let signs = told(
            "
            +-----------------+
            | P P R . . . . . |
            |   x x           |
            | R=R P . . PxRxP |
            | x               |
            | P . . . . .=. . |
            | x               |
            | R . . .x. . . . |
            |                 |
            | . .=. . . .x. . |
            |     x           |
            | . . . . . . . . |
            | =         x =   |
            | . . . .x.x. . . |
            |     = =       x |
            | . . . . . . . . |
            +-----------------+",
        );
        assert_eq!(
            signs,
            [
                "line-enumeration (hard)",
                "Column 3 can be completed in one way only, from top to bottom: \
                 R P R R P R P P. Every other way to fill the column breaks a rule: \
                 the column needs 3 more rock and 3 more paper, an x sign joins the cells \
                 in rows 5 and 6, an = sign joins the cells in rows 7 and 8, and no three \
                 equal hands may stand in a row.",
                "So in column 3, rows 3, 4 and 6 are rock and rows 5, 7 and 8 are paper.",
            ]
        );

        // Without a sign at an empty cell, the count and the rule against
        // three in a row are all there is.
        let line = Line::Row(0);
        let step = Step {
            technique: Technique::LineEnumeration,
            actions: vec![place(0, 3, P)],
            reason: Reason::LineEnumeration {
                line,
                total: 2,
                completions: vec![vec![R, P, P, R, P, R], vec![R, R, P, P, R, P]],
            },
        };
        assert_eq!(
            told_of(&empty(6), step)[1],
            "Row 1 can be completed in 2 ways, from left to right: R P P R P R and \
             R R P P R P. These are all the ways to fill the row without breaking a rule: \
             the row needs 2 more rock and 2 more paper, and no three equal hands may stand \
             in a row. A cell that holds the same hand in all of them is certain."
        );
    }

    #[test]
    fn the_reasons_of_the_three_hand_game_are_told_in_short() {
        let board = format!("hands=3\n{}", empty(6));
        let noted = |row, col, hand| Excluded {
            cell: Cell::new(row, col),
            hand,
            why: Exclusion::Noted,
        };
        let step = Step {
            technique: Technique::LastHand,
            actions: vec![place(0, 3, S)],
            reason: Reason::LastHand {
                cell: Cell::new(0, 3),
                hand: S,
                excluded: [noted(0, 3, R), noted(0, 3, P)],
            },
        };
        assert_eq!(
            told_of(&board, step),
            [
                "last-hand (easy)",
                "Row 1, column 4 can hold neither rock nor paper.",
                "So row 1, column 4 is scissors.",
            ]
        );
        let last_place = |actions: Vec<Action>, blocked| Step {
            technique: Technique::LinkedLastPlace,
            actions,
            reason: Reason::LastPlace {
                line: Line::Col(1),
                hand: S,
                cells: vec![],
                blocked,
            },
        };
        assert_eq!(
            told_of(
                &board,
                last_place(vec![place(4, 1, S), place(5, 1, S)], vec![noted(0, 1, S)])
            ),
            [
                "linked-last-place (medium)",
                "In column 2, scissors has to go into 2 more cells, and only 2 of the empty \
                 cells can hold it.",
                "So in column 2, rows 5 and 6 are scissors.",
            ]
        );
        assert_eq!(
            told_of(&board, last_place(vec![place(4, 1, S)], vec![]))[1],
            "In column 2, scissors has to go into 1 more cell, and only 1 of the empty cells \
             can hold it."
        );

        let ruled_out = |row, col, hand| Action::Eliminate {
            cell: Cell::new(row, col),
            hand,
        };
        let row = Line::Row(4);
        let count = Step {
            technique: Technique::LineCount,
            actions: vec![ruled_out(4, 2, P)],
            reason: Reason::LineCount {
                line: row,
                hand: P,
                need: 1,
                cells: vec![],
                units: vec![],
            },
        };
        assert_eq!(
            told_of(&board, count),
            [
                "line-count (hard)",
                "In row 5, paper has to go into exactly 1 more cell. Some of the ways to fill \
                 the empty cells, with those that signs tie together filled as one, would put \
                 it into more cells than that or into fewer.",
                "So row 5, column 3 is not paper.",
            ]
        );
        let cells = |cols: [u8; 2]| cols.map(|col| Cell::new(4, col)).to_vec();
        let fit = Step {
            technique: Technique::HandFit,
            actions: vec![
                ruled_out(4, 2, P),
                ruled_out(4, 3, P),
                ruled_out(4, 4, S),
                place(4, 5, S),
            ],
            reason: Reason::HandFit {
                line: row,
                hand: S,
                need: 2,
                cells: vec![],
                units: vec![],
                fits: vec![cells([0, 1]), cells([2, 3])],
            },
        };
        assert_eq!(
            told_of(&board, fit),
            [
                "hand-fit (hard)",
                "In row 5, scissors has to go into exactly 2 more cells, and only this choice \
                 is left for it: columns 1 and 2, or columns 3 and 4.",
                "So in row 5, columns 3 and 4 are not paper and column 5 is not scissors and \
                 column 6 is scissors.",
            ]
        );
        let line = Step {
            technique: Technique::LineFit,
            actions: vec![place(4, 0, R)],
            reason: Reason::LineFit {
                line: row,
                total: 2,
                completions: vec![vec![R, R, P, P, S, S], vec![R, P, P, S, S, R]],
                excluded: vec![],
            },
        };
        assert_eq!(
            told_of(&board, line)[1],
            "Row 5 can only be completed like this: R R P P S S, or R P P S S R."
        );
    }

    #[test]
    fn a_what_if_of_the_three_hand_game_is_told_in_short() {
        let board = format!("hands=3\n{}", empty(6));
        let noted = |row, col, hand| Excluded {
            cell: Cell::new(row, col),
            hand,
            why: Exclusion::Noted,
        };
        let assumed = Action::Eliminate {
            cell: Cell::new(5, 0),
            hand: P,
        };
        let step = |chain, contradiction| Step {
            technique: Technique::WhatIfShort,
            actions: vec![assumed],
            reason: Reason::WhatIf {
                cell: assumed.cell(),
                assumed: assumed.hand(),
                chain,
                contradiction,
            },
        };
        let no_hand = step(
            vec![],
            Contradiction::NoHand {
                cell: Cell::new(4, 1),
                excluded: [R, P, S].map(|hand| noted(4, 1, hand)),
            },
        );
        assert_eq!(step_line(3, &no_hand), {
            "  3  what-if-short     r6c1!P  (chain of 1)"
        });
        assert_eq!(
            told_of(&board, no_hand),
            [
                "what-if-short (expert), a chain of 1 deduction",
                "Suppose row 6, column 1 holds paper.",
                "Now row 5, column 2 cannot hold any hand.",
                "So row 6, column 1 cannot hold paper.",
            ]
        );
        let implication = Implication {
            round: 1,
            action: place(5, 1, S),
            reason: Reason::Sign {
                edge: Line::Row(5).edge(0),
                sign: Sign::SecondWins,
                from: assumed.cell(),
                hand: P,
            },
        };
        let no_place = step(
            vec![implication],
            Contradiction::NoPlace {
                line: Line::Col(1),
                hand: R,
                cells: vec![],
                blocked: [0, 1, 2, 3].map(|row| noted(row, 1, R)).to_vec(),
            },
        );
        let told = told_of(&board, no_place);
        assert_eq!(told[0], "what-if-short (expert), a chain of 2 deductions");
        assert_eq!(
            told[3..],
            [
                "Now column 2 holds rock 0 times and needs it 2 times, but 4 of its empty cells \
                 cannot hold it, and the others are too few.",
                "So row 6, column 1 cannot hold paper.",
            ]
        );
    }

    #[test]
    fn a_what_if_is_told_round_by_round() {
        let conflict = told(
            "
            +---------+
            | . . . . |
            | x   x   |
            | . . .x. |
            |         |
            | .x. . . |
            |   =     |
            | . . . R |
            +---------+",
        );
        assert_eq!(
            conflict,
            [
                "what-if-short (expert), a chain of 4 deductions",
                "Suppose row 3, column 1 holds paper. That forces at the same time:",
                "  - Row 3, column 2 is rock: in row 3, an x sign joins the cells in columns \
                 1 and 2: they hold different hands. The cell in column 1 holds paper.",
                "  - Row 4, column 1 is rock: in column 1, an x sign joins the empty cells \
                 in rows 1 and 2: exactly one of them is paper. With the 1 cell that already \
                 holds paper, that makes 2, as many as the column may hold.",
                "Now row 4, column 2 would have to be rock and paper at once:",
                "  - rock, because in column 2, an = sign joins the cells in rows 3 and 4: \
                 they hold the same hand. The cell in row 3 holds rock.",
                "  - paper, because row 4 already holds rock in 2 cells, as many as a row \
                 may hold.",
                "So row 3, column 1 cannot hold paper: it is rock.",
            ]
        );
    }

    #[test]
    fn two_hands_for_a_cell_are_one_statement_in_the_first_round_too() {
        // Both deductions rest on the assumed hand alone: nothing is
        // forced before the cell would have to take two hands.
        let board = "
            +---------+
            | .=. . R |
            |         |
            | . . . . |
            |         |
            | . . . . |
            |         |
            | . . . . |
            +---------+";
        let chain = vec![
            Implication {
                round: 1,
                action: place(0, 1, R),
                reason: Reason::Sign {
                    edge: Line::Row(0).edge(0),
                    sign: Sign::Same,
                    from: Cell::new(0, 0),
                    hand: R,
                },
            },
            Implication {
                round: 1,
                action: place(0, 1, P),
                reason: Reason::QuotaFull {
                    line: Line::Row(0),
                    hand: R,
                    cells: vec![Cell::new(0, 0), Cell::new(0, 3)],
                },
            },
        ];
        let step = Step {
            technique: Technique::WhatIfShort,
            actions: vec![place(0, 0, P)],
            reason: Reason::WhatIf {
                cell: Cell::new(0, 0),
                assumed: R,
                chain,
                contradiction: Contradiction::Conflict {
                    cell: Cell::new(0, 1),
                },
            },
        };
        assert_eq!(
            told_of(board, step),
            [
                "what-if-short (expert), a chain of 2 deductions",
                "Suppose row 1, column 1 holds rock.",
                "Now row 1, column 2 would have to be rock and paper at once:",
                "  - rock, because in row 1, an = sign joins the cells in columns 1 and 2: \
                 they hold the same hand. The cell in column 1 holds rock.",
                "  - paper, because row 1 already holds rock in 2 cells, as many as a row \
                 may hold.",
                "So row 1, column 1 cannot hold rock: it is paper.",
            ]
        );
    }

    #[test]
    fn the_moves_of_one_instance_stand_together() {
        // Both ends of the equal pair are moves of the chain.
        let triple = told(
            "
            +---------+
            | . . . . |
            |         |
            | . .=. . |
            |   =     |
            | . .=. . |
            |         |
            | . . R . |
            +---------+",
        );
        assert_eq!(
            triple,
            [
                "what-if-short (expert), a chain of 3 deductions",
                "Suppose row 1, column 2 holds paper. That forces:",
                "  - In column 2, rows 2 and 3 are rock: in column 2, an = sign joins the \
                 empty cells in rows 2 and 3: they hold the same hand. Next to them, the cell \
                 in row 1 holds paper, so paper in both would make three in a row.",
                "Which in turn forces at the same time:",
                "  - Row 2, column 3 is rock: in row 2, an = sign joins the cells in columns \
                 2 and 3: they hold the same hand. The cell in column 2 holds rock.",
                "  - Row 3, column 3 is rock: in row 3, an = sign joins the cells in columns \
                 2 and 3: they hold the same hand. The cell in column 2 holds rock.",
                "Now column 3 holds rock three times in a row, in rows 2 to 4.",
                "So row 1, column 2 cannot hold paper: it is rock.",
            ]
        );
    }

    #[test]
    fn a_hand_too_many_and_a_broken_sign_end_a_chain() {
        let quota = told(
            "
            +---------+
            | . . R . |
            |         |
            | . R . . |
            |       = |
            | P . . . |
            |         |
            | .x.x. . |
            +---------+",
        );
        assert_eq!(quota.len(), 8);
        assert_eq!(quota[1], "Suppose row 1, column 2 holds rock. That forces:");
        assert_eq!(quota[3], "Which in turn forces at the same time:");
        assert_eq!(
            quota[2],
            "  - In row 1, columns 1 and 4 are paper: in row 1, the cells in columns 2 and 3 \
             both hold rock. A third rock next to them would make three in a row."
        );
        assert_eq!(
            quota[6..],
            [
                "Now row 2 holds rock in 3 cells, but it may hold it in 2 only.",
                "So row 1, column 2 cannot hold rock: it is paper.",
            ]
        );

        let sign = told(
            "
            +---------+
            | . . .x. |
            | x   =   |
            | . .x.x. |
            |   x     |
            | P . . . |
            |         |
            | R . . . |
            +---------+",
        );
        assert_eq!(sign.len(), 8);
        assert_eq!(
            sign[2],
            "  - In row 3, columns 2 and 3 are rock: row 3 already holds paper in 2 cells, \
             as many as a row may hold."
        );
        assert_eq!(
            sign[6..],
            [
                "Now the x sign in row 2 joins two equal hands, in columns 2 and 3.",
                "So row 3, column 4 cannot hold paper: it is rock.",
            ]
        );
    }

    /// A puzzle whose first step is a what-if with two `last-one` of
    /// three cells, one of two and one of a single cell.
    const LAST_ONES: &str = "
        +---------+
        | . .=. . |
        | x       |
        | . . P . |
        |   =     |
        | . . . . |
        |         |
        | .=. . . |
        +---------+";

    #[test]
    fn a_witness_of_a_broken_sign_names_the_sign() {
        let long = told(LAST_ONES);
        assert_eq!(long.len(), 11);
        // Eight moves in five deductions.
        assert_eq!(long[0], "what-if-long (master), a chain of 5 deductions");
        assert_eq!(
            long[1..3],
            [
                "Suppose row 2, column 2 holds rock. That forces:",
                "  - In column 2, rows 1 and 4 are paper and row 3 is rock: column 2 needs \
                 exactly one more rock; its other empty cells will be paper. The rock cannot \
                 go into row 1: that would break the = sign between rows 2 and 3. It cannot \
                 go into row 4: that would break the = sign between rows 2 and 3. That \
                 leaves row 3 for it.",
            ]
        );
        assert_eq!(
            long[9],
            "Now row 3 holds rock three times in a row, in columns 1 to 3."
        );
    }

    #[test]
    fn a_last_pair_in_a_chain_is_told_with_its_whole_reason() {
        // The chain needs one of the two cells of the equal pair: what
        // stops the paper in both is the reason for that cell too.
        let pair = told(
            "
            +-------------+
            | R . . P R P |
            |   =   =     |
            | . . RxP . R |
            |   x       = |
            | . . . R P R |
            |             |
            | R . . P RxP |
            |   x         |
            | .=. . R P . |
            |   x         |
            | P . . R . . |
            +-------------+",
        );
        assert_eq!(
            pair,
            [
                "what-if-short (expert), a chain of 3 deductions",
                "Suppose row 6, column 3 holds rock. That forces:",
                "  - In row 6, columns 2 and 5 are paper: in row 6, the cells in columns 3 \
                 and 4 both hold rock. A third rock next to them would make three in a row.",
                "Which in turn forces at the same time:",
                "  - Row 2, column 5 is rock: column 5 already holds paper in 3 cells, as \
                 many as a column may hold.",
                "  - Row 2, column 2 is rock: column 2 needs exactly two more paper. An = \
                 sign joins the empty cells in rows 1 and 2: they hold the same hand. If \
                 both were paper, every other empty cell of the column would be rock, and \
                 rows 3 to 5 would hold rock three times in a row. The cell in row 1 takes \
                 rock as well, but the chain does not need it.",
                "Now row 2 holds rock in 4 cells, but it may hold it in 3 only.",
                "So row 6, column 3 cannot hold rock: it is paper.",
            ]
        );
    }

    /// The lines of `text` that say what becomes of the other cell of an
    /// `=` pair.
    fn remarks(text: &[String]) -> Vec<&str> {
        let remarked = |line: &&String| line.contains("the chain does not need it");
        text.iter().filter(remarked).map(String::as_str).collect()
    }

    #[test]
    fn the_other_cell_of_an_equal_pair_is_told_where_no_move_fills_it() {
        // Both deductions of the last round fill one cell of their pair,
        // one because of the paper above it and one for the lack of room.
        let both = told(
            "
            +---------+
            | .=. . . |
            |         |
            | . . . . |
            |   =     |
            | . . . P |
            | =   x   |
            | . . . . |
            +---------+",
        );
        assert_eq!(
            both,
            [
                "what-if-short (expert), a chain of 3 deductions",
                "Suppose row 1, column 3 holds paper. That forces:",
                "  - In row 1, columns 1 and 2 are rock: in row 1, an = sign joins the empty \
                 cells in columns 1 and 2: they hold the same hand. Next to them, the cell in \
                 column 3 holds paper, so paper in both would make three in a row.",
                "Which in turn forces at the same time:",
                "  - Row 3, column 2 is paper: in column 2, an = sign joins the empty cells \
                 in rows 2 and 3: they hold the same hand. Next to them, the cell in row 1 \
                 holds rock, so rock in both would make three in a row. The cell in row 2 \
                 takes paper as well, but the chain does not need it.",
                "  - Row 3, column 1 is paper: in column 1, an = sign joins the empty cells \
                 in rows 3 and 4: they hold the same hand. The column may hold rock in 2 \
                 cells and already does in 1, so there is no room for two more. The cell in \
                 row 4 takes paper as well, but the chain does not need it.",
                "Now row 3 holds paper in 3 cells, but it may hold it in 2 only.",
                "So row 1, column 3 cannot hold paper: it is rock.",
            ]
        );

        // The pair gives one of the two hands of the contradiction.
        let conflict = told(
            "
            +---------+
            | . . . . |
            |         |
            | . P . . |
            |     =   |
            | . . . P |
            | =       |
            | .x. . . |
            +---------+",
        );
        assert_eq!(
            remarks(&conflict),
            [
                "  - paper, because in column 1, an = sign joins the empty cells in rows 3 and \
              4: they hold the same hand. Next to them, the cell in row 2 holds rock, so \
              rock in both would make three in a row. The cell in row 4 takes paper as well, \
              but the chain does not need it."
            ]
        );
    }

    #[test]
    fn the_other_cell_of_an_equal_pair_is_left_out_where_a_move_fills_it() {
        // The = pair of column 3 gives the paper in row 6. The chain takes
        // the paper in row 5 from the = pair of row 5, which gives the
        // cell next to it as well.
        let elsewhere = told(
            "
            +-------------+
            | . . . .=. . |
            |     =       |
            | . . . . . P |
            |             |
            | . . . . . R |
            |   =     x = |
            | P . . . . R |
            |             |
            | R . .=. . P |
            |   x =       |
            | . . . . . . |
            +-------------+",
        );
        assert_eq!(
            elsewhere[10..12],
            [
                "  - In row 5, columns 3 and 4 are paper: in row 5, an = sign joins the empty \
                 cells in columns 3 and 4: they hold the same hand. Next to them, the cell in \
                 column 2 holds rock, so rock in both would make three in a row.",
                "  - Row 6, column 3 is paper: in column 3, an = sign joins the empty cells in \
                 rows 5 and 6: they hold the same hand. Next to them, the cell in row 4 holds \
                 rock, so rock in both would make three in a row.",
            ]
        );
        assert_eq!(remarks(&elsewhere), [""; 0]);
    }

    #[test]
    fn a_last_one_in_a_chain_is_told_with_the_cells_of_its_moves() {
        // The last move of this chain fills the one cell that is left for
        // the rock of column 1, which rests on what stops the rock in
        // every other cell.
        let left = told(LAST_ONES);
        assert_eq!(
            left[8],
            "  - Row 3, column 1 is rock: column 1 needs exactly one more rock; its other \
             empty cells will be paper. The rock cannot go into row 2: that would break the \
             x sign between rows 1 and 2. That leaves row 3 for it."
        );
        // Of the three cells that the `last-one` of row 1 fills, the
        // chain needs two.
        assert_eq!(
            left[5],
            "  - In row 1, column 1 is rock and column 3 is paper: row 1 needs exactly one \
             more paper; its other empty cells will be rock. The paper cannot go into \
             column 1: that would break the = sign between columns 2 and 3. It cannot go \
             into column 4: that would break the = sign between columns 2 and 3. That \
             leaves column 3 for it."
        );

        // No cell of row 2 can take its last paper. The chain needs the
        // rock in columns 3 and 4, which rests on these two cells alone,
        // so the text says nothing about the other empty cells of the row.
        let none = told(
            "
            +-----------------+
            | . . P R R P=P R |
            |                 |
            | P R . .=. . . . |
            |                 |
            | . . . . P R . P |
            |                 |
            | . . P . . . .=. |
            |                 |
            | . .x. . R P=P R |
            |                 |
            | . . . . P R R P |
            |   x             |
            | . . P R=R P R P |
            |   x             |
            | . .=. . PxR P R |
            +-----------------+",
        );
        assert_eq!(
            none,
            [
                "what-if-short (expert), a chain of 4 deductions",
                "Suppose row 2, column 7 holds paper. That forces:",
                "  - Row 4, column 7 is rock: column 7 already holds paper in 4 cells, as \
                 many as a column may hold.",
                "Which in turn forces:",
                "  - Row 4, column 8 is rock: in row 4, an = sign joins the cells in columns \
                 7 and 8: they hold the same hand. The cell in column 7 holds rock.",
                "Which in turn forces:",
                "  - Row 2, column 8 is paper: column 8 already holds rock in 4 cells, as \
                 many as a column may hold.",
                "Which in turn forces:",
                "  - In row 2, columns 3 and 4 are rock: row 2 needs exactly one more paper; \
                 its other empty cells will be rock. The paper cannot go into column 3: \
                 columns 4 to 6 would then hold rock three times in a row. It cannot go \
                 into column 4: that would break the = sign between columns 4 and 5.",
                "Now row 2 holds rock three times in a row, in columns 2 to 4.",
                "So row 2, column 7 cannot hold paper: it is rock.",
            ]
        );
    }

    #[test]
    fn a_line_beyond_help_is_called_so_only_where_every_cell_was_told() {
        // No cell of column 1 can take its last rock, and the chain ends
        // with a paper too many in that column: it needs all four cells.
        // The text has told what stops the rock in each of them, so it can
        // say that none is left.
        let all = told(
            "
            +-------------+
            | . . .x. R P |
            |             |
            | . . . . P . |
            | x       =   |
            | . R . . P . |
            | x   x       |
            | . . . . R P |
            |     x       |
            | . . . . . R |
            | x         = |
            | . . .x. . R |
            +-------------+",
        );
        assert_eq!(all.len(), 10);
        assert_eq!(
            all[7..],
            [
                "  - In column 1, rows 2, 3, 5 and 6 are paper: column 1 needs exactly one \
                 more rock; its other empty cells will be paper. The rock cannot go into row \
                 2: that would break the x sign between rows 5 and 6. It cannot go into row \
                 3: that would break the x sign between rows 3 and 4. It cannot go into row \
                 5: that would break the x sign between rows 2 and 3. It cannot go into row \
                 6: that would break the x sign between rows 2 and 3. No cell is left for \
                 it, so the column cannot be completed at all.",
                "Now column 1 holds paper in 4 cells, but it may hold it in 3 only.",
                "So row 2, column 2 cannot hold rock: it is paper.",
            ]
        );

        // Column 2 has no cell for its last paper either, but the chain
        // needs one of its cells only, as one of the two hands that the
        // cell would have to take. What stops the paper there is all that
        // the text says: a claim about the other cells would be one that
        // the reader cannot check, and the chain does not rest on it.
        let one = told(
            "
            +-------------+
            | . . . . . . |
            |       =   x |
            | . . . . . . |
            |           x |
            | . .=. . . . |
            |   =         |
            | P . . . . . |
            |           x |
            | . . . .x. . |
            |   = x       |
            | .x. . .x. . |
            +-------------+",
        );
        assert_eq!(one.len(), 10);
        assert_eq!(
            one[6..],
            [
                "Now row 4, column 2 would have to be paper and rock at once:",
                "  - paper, because in column 2, an = sign joins the cells in rows 3 and 4: \
                 they hold the same hand. The cell in row 3 holds paper.",
                "  - rock, because column 2 needs exactly one more paper; its other empty \
                 cells will be rock. The paper cannot go into row 4: that would break the = \
                 sign between rows 5 and 6.",
                "So row 5, column 1 cannot hold paper: it is rock.",
            ]
        );
    }

    #[test]
    fn the_other_hints_are_one_sentence() {
        let puzzle = puzzle(
            "
            +---------+
            | .=. . . |
            |         |
            | .xR . . |
            |         |
            | . . . . |
            |       x |
            | P . . . |
            +---------+",
        );
        let one = Hint::Mistakes {
            cells: vec![Cell::new(0, 3)],
        };
        assert_eq!(
            hint_text(&puzzle, &one),
            "1 entry is wrong: row 1, column 4."
        );
        let three = Hint::Mistakes {
            cells: vec![Cell::new(0, 3), Cell::new(1, 0), Cell::new(3, 2)],
        };
        assert_eq!(
            hint_text(&puzzle, &three),
            "3 entries are wrong: row 1, column 4; row 2, column 1; row 4, column 3."
        );
        assert_eq!(hint_text(&puzzle, &Hint::Solved), "The board is solved.");
        assert_eq!(
            hint_text(&puzzle, &Hint::Stuck),
            "No technique finds a step on this board."
        );

        // The hints of the solver come out the same way.
        let mut board = Board::new(puzzle.givens().clone());
        board.set(Cell::new(0, 3), Some(R));
        let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
        assert_eq!(hint, one);
        board.set(Cell::new(0, 3), Some(P));
        let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
        assert!(hint_text(&puzzle, &hint).starts_with("sign (easy)\n"));
    }

    #[test]
    fn a_step_fits_on_one_line_of_a_list() {
        let pair = first_step(
            "
            +---------+
            | P P R=R |
            |         |
            | R R . . |
            |         |
            | RxP . . |
            |         |
            | P R R P |
            +---------+",
        );
        assert_eq!(step_line(1, &pair), "  1  pair              r2c3=P");
        let behind = Witness::Triple {
            cells: [Cell::new(4, 2), Cell::new(4, 3), Cell::new(4, 4)],
            hand: P,
        };
        assert_eq!(
            step_line(7, &last_pair(&[Cell::new(4, 5)], behind)),
            "  7  last-pair         r5c1=P r5c2=P"
        );
        let counted = group_count(Line::Col(3), &[3, 7], &[0], &[(5, 4)], &[], &[2]);
        assert_eq!(step_line(31, &counted), " 31  group-count       r3c4=R");
        let capped = first_step(
            "
            +---------+
            | PxRxP R |
            | =       |
            | P . . . |
            |       = |
            | R . . . |
            |         |
            | R . . . |
            +---------+",
        );
        assert_eq!(
            step_line(12, &capped),
            " 12  equal-pair-capped r2c4=P r3c4=P"
        );
        let what_if = first_step(
            "
            +---------+
            | . .=. . |
            | x       |
            | . . P . |
            |   =     |
            | . . . . |
            |         |
            | .=. . . |
            +---------+",
        );
        assert_eq!(
            step_line(100, &what_if),
            "100  what-if-long      r2c2=P  (chain of 5)"
        );

        let steps = [pair.clone(), capped, pair, what_if];
        assert_eq!(
            technique_counts(&steps),
            [
                (Technique::Pair, 2),
                (Technique::EqualPairCapped, 1),
                (Technique::WhatIfLong, 1),
            ]
        );
        assert_eq!(technique_counts(&[]), []);
    }
}
