//! The calls of the three-hand game.
//!
//! The hints of this game read the notes of the player, and following a hint
//! can write into them. So the boards here have the notes of someone who has
//! followed the hints from the givens, except where a comment says otherwise.

use std::collections::BTreeSet;

use guchopa_core::{Board, Cell, Dir, Edge, Grid, Hand, HandSet, Hands, Puzzle, Sign, Signs};
use guchopa_generator::{GameRng, Style, capabilities, reduce_within, sample_solution};
use guchopa_solver::logic::{
    Action, Difficulty, Hint, LogicSolver, Marks, Reason, Technique, chain_length,
};
use guchopa_wasm::api::{ErrorCode, GenerateResult};
use serde_json::{Value, json};

use super::{
    Call, StepCase, THREE, accept, call_after, codes, empty_cells, follow, found, generated_by,
    hint, hint_params, minimal, named, names, objects, set, solve_params, step,
};

/// A puzzle whose first row asks for three rocks, one more than it holds.
const IMPOSSIBLE: &str = "\
hands=3
+-------------+
| R=.=. . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+
";

/// A master puzzle with many signs. The solver solves it from the givens and
/// has no step on the board of [`without_a_step`].
const MASTER: &str = "\
hands=3
+-------------------+
| . .<. . .=.<. . . |
|                 = |
| . . . . . .>. . . |
|       =     ^ v   |
| . . . .>. . . .=. |
| =                 |
| . .<. .<. .<. . . |
|         ^ ^       |
| . .=. . . . .<. . |
|       = =     ^   |
| . .>. .<. . .<.<. |
|     v           ^ |
| . . . P<.<.<. . . |
|             ^     |
| . . . . . . . . . |
|         = =     v |
| . . . .>. .<. . . |
+-------------------+
";

/// Boards for a step of every technique, of every kind of reason and of
/// exclusion, and with every end of a what-if, found by a search through the
/// puzzles of the first seeds; each is one with a short answer on the smallest
/// board that has it. What makes three in a row does not show on a board of
/// size 6, whose lines are full of a hand with two of it.
const STEPS: [StepCase; 31] = [
    StepCase::new(
        "sign",
        (6, Style::Mixed, Some(Difficulty::Easy), 161),
        1,
        Technique::Sign,
    ),
    // Both hands are out because a line is full of them.
    StepCase::new(
        "last-hand",
        (6, Style::Classic, Some(Difficulty::Easy), 0),
        0,
        Technique::LastHand,
    ),
    // One of the two hands is out because the note of the cell shows it.
    StepCase::new(
        "last-hand-with-a-note",
        (6, Style::Mixed, Some(Difficulty::Hard), 4),
        10,
        Technique::LastHand,
    ),
    // One of the two hands would be the third in a row.
    StepCase::new(
        "last-hand-with-three-in-a-row",
        (9, Style::Mixed, Some(Difficulty::Expert), 3),
        30,
        Technique::LastHand,
    ),
    StepCase::new(
        "last-place",
        (6, Style::Mixed, Some(Difficulty::Hard), 185),
        8,
        Technique::LastPlace,
    ),
    // A win sign leads to a neighbour that cannot hold the hand it asks for.
    StepCase::new(
        "linked-last-hand",
        (6, Style::Mixed, Some(Difficulty::Master), 113),
        8,
        Technique::LinkedLastHand,
    ),
    // An `=` pair needs a hand twice where its line has room for one.
    StepCase::new(
        "linked-last-hand-with-a-pair-without-room",
        (6, Style::Mixed, None, 38),
        9,
        Technique::LinkedLastHand,
    ),
    // An `=` pair would make three in a row with the cell next to it.
    StepCase::new(
        "linked-last-hand-with-a-capped-pair",
        (9, Style::Mixed, Some(Difficulty::Hard), 41),
        37,
        Technique::LinkedLastHand,
    ),
    StepCase::new(
        "linked-last-place",
        (6, Style::Mixed, Some(Difficulty::Hard), 148),
        21,
        Technique::LinkedLastPlace,
    ),
    // The way to the cell that rules a hand out has three signs.
    StepCase::new(
        "chained-last-hand",
        (6, Style::SignHeavy, Some(Difficulty::Hard), 183),
        3,
        Technique::ChainedLastHand,
    ),
    // Here it has two.
    StepCase::new(
        "chained-last-place",
        (6, Style::Mixed, Some(Difficulty::Hard), 177),
        8,
        Technique::ChainedLastPlace,
    ),
    // A step of a whole line can rule hands out, fill cells or do both.
    StepCase::new(
        "line-count-that-rules-out",
        (6, Style::Mixed, Some(Difficulty::Hard), 85),
        10,
        Technique::LineCount,
    ),
    StepCase::new(
        "line-count-that-fills",
        (6, Style::SignHeavy, Some(Difficulty::Hard), 105),
        2,
        Technique::LineCount,
    ),
    StepCase::new(
        "line-count-that-does-both",
        (6, Style::SignHeavy, Some(Difficulty::Hard), 194),
        7,
        Technique::LineCount,
    ),
    // Signs tie cells together, and there are two ways to place the hand.
    StepCase::new(
        "hand-fit",
        (6, Style::SignHeavy, Some(Difficulty::Hard), 28),
        4,
        Technique::HandFit,
    ),
    // One way is left, which fills its cells.
    StepCase::new(
        "hand-fit-with-one-way",
        (9, Style::SignHeavy, Some(Difficulty::Expert), 16),
        69,
        Technique::HandFit,
    ),
    StepCase::new(
        "hand-fit-with-three-ways",
        (9, Style::Mixed, Some(Difficulty::Hard), 41),
        24,
        Technique::HandFit,
    ),
    StepCase::new(
        "line-fit",
        (6, Style::SignHeavy, Some(Difficulty::Hard), 34),
        2,
        Technique::LineFit,
    ),
    StepCase::new(
        "line-fit-that-does-both",
        (6, Style::Mixed, Some(Difficulty::Hard), 168),
        9,
        Technique::LineFit,
    ),
    // A longer list of ways is another technique with the same kind of
    // reason: here with four ways, with five and with six. The first list
    // rules hands out, the second fills a cell, and the third does both.
    StepCase::new(
        "long-line-fit",
        (6, Style::Mixed, None, 144),
        7,
        Technique::LongLineFit,
    ),
    StepCase::new(
        "long-line-fit-with-five-ways",
        (9, Style::Mixed, Some(Difficulty::Expert), 6),
        20,
        Technique::LongLineFit,
    ),
    StepCase::new(
        "long-line-fit-with-six-ways",
        (9, Style::Mixed, Some(Difficulty::Expert), 18),
        16,
        Technique::LongLineFit,
    ),
    // The assumed hand alone leaves a cell without a hand, or a line without
    // a place for one: the chain is empty.
    StepCase::new(
        "what-if-without-a-hand-at-once",
        (6, Style::Mixed, Some(Difficulty::Master), 3),
        1,
        Technique::WhatIfShort,
    ),
    StepCase::new(
        "what-if-without-a-place-at-once",
        (6, Style::Mixed, None, 89),
        8,
        Technique::WhatIfShort,
    ),
    // The same two ends after a chain.
    StepCase::new(
        "what-if-without-a-hand",
        (6, Style::Mixed, Some(Difficulty::Master), 181),
        10,
        Technique::WhatIfShort,
    ),
    StepCase::new(
        "what-if-without-a-place",
        (6, Style::Mixed, Some(Difficulty::Master), 62),
        3,
        Technique::WhatIfShort,
    ),
    // The chain ends with two hands for one cell.
    StepCase::new(
        "what-if-with-a-conflict",
        (6, Style::Mixed, Some(Difficulty::Master), 56),
        6,
        Technique::WhatIfShort,
    ),
    // The chains of the next three end with a broken rule of each kind.
    StepCase::new(
        "what-if-with-three-in-a-row",
        (6, Style::SignHeavy, Some(Difficulty::Master), 118),
        1,
        Technique::WhatIfShort,
    ),
    StepCase::new(
        "what-if-with-a-broken-quota",
        (6, Style::Mixed, None, 38),
        8,
        Technique::WhatIfShort,
    ),
    StepCase::new(
        "what-if-with-a-broken-sign",
        (6, Style::Mixed, None, 70),
        3,
        Technique::WhatIfShort,
    ),
    // A chain with moves by four of the five techniques that a what-if
    // follows; the broken quota above has one by the fifth, a last-place that
    // looks through no sign.
    StepCase::new(
        "what-if-with-many-techniques-in-the-chain",
        (6, Style::SignHeavy, Some(Difficulty::Master), 120),
        13,
        Technique::WhatIfShort,
    ),
];

/// The three-hand puzzle that the generator makes for the parameters.
fn generated(size: u8, style: Style, difficulty: Option<Difficulty>, seed: u64) -> GenerateResult {
    generated_by(THREE, size, style, difficulty, seed)
}

/// A puzzle with a sign that only says that two cells differ, and how many
/// hints lead to a step that rests on it. The generator uses no such sign:
/// here one of its win signs says less than it did, which leaves the puzzle
/// with its one solution.
fn with_a_differ() -> (Puzzle, usize) {
    let mut puzzle = generated(6, Style::Mixed, Some(Difficulty::Hard), 21).puzzle;
    let edge = Edge::new(Cell::new(1, 4), Dir::Down);
    let sign = puzzle.signs().get(edge);
    assert!(matches!(sign, Some(Sign::FirstWins | Sign::SecondWins)));
    puzzle
        .set_sign(edge, Some(Sign::Differ))
        .expect("the game has the sign");
    (puzzle, 16)
}

/// A board of [`MASTER`] with the notes of someone who has followed the hints
/// and who has filled one cell rightly without one, the second of the fourth
/// row. That entry has cost the solver its next step. The solver of the hints
/// has none with everything that the notes show, so a hint for the board is one
/// of last resort.
fn without_a_step() -> (Puzzle, Board) {
    let puzzle: Puzzle = MASTER.parse().expect("a puzzle in the text format");
    let rows = [
        "...PRRP..",
        "...RP....",
        "...RS....",
        ".SRPS....",
        ".PPSR....",
        "...SR....",
        "...PSRP..",
        "...RP.S..",
        "...SP....",
    ];
    let mut board = Board::new(puzzle.givens().clone());
    for (cell, letter) in Cell::all(9).zip(rows.concat().chars()) {
        board.set(cell, Hand::from_letter(letter));
    }
    let (rock, paper, scissors) = (Hand::Rock, Hand::Paper, Hand::Scissors);
    let notes = [
        (Cell::new(3, 0), [rock, paper]),
        (Cell::new(3, 5), [paper, scissors]),
        (Cell::new(3, 7), [rock, paper]),
        (Cell::new(3, 8), [rock, paper]),
        (Cell::new(4, 6), [rock, scissors]),
        (Cell::new(4, 8), [paper, scissors]),
    ];
    let mut marks = Marks::new(9);
    for (cell, hands) in notes {
        board.set_note(cell, HandSet::from_iter(hands));
        for hand in Hand::ALL.into_iter().filter(|hand| !hands.contains(hand)) {
            marks.insert(cell, hand);
        }
    }
    let step = LogicSolver::default().next_step_with_marks(&puzzle, board.cells(), &marks);
    assert_eq!(step, Ok(None));
    (puzzle, board)
}

/// An easy puzzle of the largest size, which the generator does not offer. It
/// is made from the parts of the generator.
fn of_size_12() -> Puzzle {
    let mut rng = GameRng::new(1);
    let full = sample_solution(&mut rng, THREE, 12).expect("the size is drawn");
    reduce_within(&mut rng, &full, Style::Classic, Difficulty::Easy).expect("the game is served")
}

/// The calls that generate a puzzle: for every size and every style one
/// without a difficulty and one with it, so that every difficulty comes up.
pub(crate) fn generate_calls() -> Vec<Call> {
    let requests = [
        (6, Style::Mixed, Difficulty::Medium, "0"),
        // The first attempt gives a puzzle of another tier.
        (6, Style::SignHeavy, Difficulty::Master, "6"),
        (6, Style::Classic, Difficulty::Easy, "2"),
        (9, Style::Mixed, Difficulty::Easy, "1"),
        (9, Style::SignHeavy, Difficulty::Expert, "4"),
        // A seed that no number of JavaScript holds exactly.
        (9, Style::Classic, Difficulty::Hard, "18446744073709551615"),
    ];
    let request =
        |size, style, seed| json!({ "rules": THREE, "size": size, "seed": seed, "style": style });
    let mut calls = Vec::new();
    for (size, style, difficulty, seed) in requests {
        let any = request(size, style, seed);
        let mut asked = any.clone();
        asked["difficulty"] = json!(difficulty);
        let name = format!("generate-three-hands-size-{size}-{style}");
        calls.push(Call::new(name.clone(), "generate", any));
        calls.push(Call::new(format!("{name}-{difficulty}"), "generate", asked));
    }
    calls
}

/// The calls for a hint that succeed.
pub(crate) fn hint_calls() -> Vec<Call> {
    let mut calls = Vec::new();
    let mut add = |name: &str, puzzle: &Puzzle, board: &Board| {
        let name = format!("hint-three-hands-{name}");
        calls.push(Call::new(name, "hint", hint_params(puzzle, board)));
    };

    // Two wrong entries and a right one between them.
    let GenerateResult {
        puzzle, solution, ..
    } = generated(6, Style::Mixed, Some(Difficulty::Easy), 0);
    let empty = empty_cells(&puzzle, 4);
    let other = |hand: Hand| Hand::ALL[(hand as usize + 1) % 3];
    let mut board = Board::new(puzzle.givens().clone());
    board.set(empty[0], Some(other(solution.get(empty[0]))));
    board.set(empty[1], Some(solution.get(empty[1])));
    board.set(empty[2], Some(other(solution.get(empty[2]))));
    // A note is no entry, so a wrong one is no mistake.
    let wrong = HandSet::only(other(solution.get(empty[3])));
    board.set_note(empty[3], wrong);
    assert_eq!(
        hint(&puzzle, &board),
        Hint::Mistakes {
            cells: vec![empty[0], empty[2]]
        }
    );
    add("mistakes", &puzzle, &board);

    let board = Board::new(solution.to_grid());
    assert_eq!(hint(&puzzle, &board), Hint::Solved);
    add("solved", &puzzle, &board);

    // A note that holds every hand shows nothing, and the solver never finds
    // what a wrong one shows. Neither changes a hint.
    let mut board = Board::new(puzzle.givens().clone());
    let without_notes = hint(&puzzle, &board);
    board.set_note(empty[0], HandSet::full(Hands::Three));
    board.set_note(empty[3], wrong);
    assert_eq!(hint(&puzzle, &board), without_notes);
    add("with-notes", &puzzle, &board);

    // Someone who fills a cell leaves the way of the rating. The solver then
    // finds a step that is none of the rating and that only rules a hand out.
    let puzzle = generated(6, Style::Mixed, Some(Difficulty::Master), 109).puzzle;
    let solver = LogicSolver::default();
    let rating = solver
        .solve_with_difficulty(&puzzle)
        .expect("a game that is served");
    let mut board = Board::new(puzzle.givens().clone());
    let entry = Cell::new(3, 1);
    assert_eq!(board.get(entry), None);
    let solution = rating.solution.as_ref().expect("the puzzle is rated");
    board.set(entry, Some(solution.get(entry)));
    for _ in 0..6 {
        let next = step(&puzzle, &board);
        accept(&mut board, &next);
    }
    let found = step(&puzzle, &board);
    for action in &found.actions {
        assert!(matches!(action, Action::Eliminate { .. }), "{found:?}");
        let known = rating
            .steps
            .iter()
            .any(|step| step.actions.contains(action));
        assert!(!known, "{found:?}");
    }
    add("off-the-way-of-the-rating", &puzzle, &board);
    // With that step in the notes the solver finds it again and passes it
    // over: the hint is the step after it.
    accept(&mut board, &found);
    assert_ne!(step(&puzzle, &board), found);
    add("with-the-last-step-in-the-notes", &puzzle, &board);

    let (puzzle, followed) = with_a_differ();
    let (board, _) = follow(&puzzle, followed);
    add("last-hand-with-a-differ", &puzzle, &board);

    // Like those of the two-hand game, the boards for a long chain come from
    // puzzles without a clue to spare.
    let puzzle = minimal(THREE, 6, Style::Mixed, 591);
    let (board, _) = follow(&puzzle, 4);
    assert_eq!(step(&puzzle, &board).technique, Technique::WhatIfLong);
    add("what-if-long", &puzzle, &board);

    // A what-if can have any length.
    let puzzle = minimal(THREE, 6, Style::SignHeavy, 110);
    let (board, _) = follow(&puzzle, 4);
    let step = step(&puzzle, &board);
    let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = &step.reason
    else {
        panic!("the hint is a what-if: {step:?}");
    };
    let length = chain_length(chain, contradiction);
    assert!(length > 12, "{length}");
    assert_eq!(step.technique, Technique::WhatIfLong);
    let long = "what-if-long-with-more-than-twelve-deductions";
    add(long, &puzzle, &board);

    // Where the solver has no step, a hint can still be a what-if, for a hand
    // that the board and its notes rule out already.
    let (puzzle, board) = without_a_step();
    let found = super::step(&puzzle, &board);
    assert_eq!(found.technique, Technique::WhatIfShort);
    assert!(matches!(found.actions[..], [Action::Eliminate { .. }]));
    add("of-last-resort", &puzzle, &board);

    // A puzzle with one solution that the techniques do not find.
    let puzzle = minimal(THREE, 6, Style::Mixed, 150);
    let (board, _) = follow(&puzzle, usize::MAX);
    assert_eq!(hint(&puzzle, &board), Hint::Stuck);
    add("stuck", &puzzle, &board);

    let puzzle = of_size_12();
    add("size-12", &puzzle, &Board::new(puzzle.givens().clone()));

    let steps = STEPS.iter().map(|case| {
        let puzzle = generated(case.size, case.style, case.difficulty, case.seed).puzzle;
        let name = format!("hint-three-hands-{}", case.name);
        call_after(name, &puzzle, case.followed, case.technique)
    });
    steps.chain(calls).collect()
}

/// The calls that solve a puzzle: one of every size, and one for which no
/// hint leads to the end.
pub(crate) fn solve_calls() -> Vec<Call> {
    let puzzle = |size| generated(size, Style::Mixed, None, 0).puzzle;
    let calls = [
        ("solve-three-hands-size-6", puzzle(6)),
        ("solve-three-hands-size-9", puzzle(9)),
        ("solve-three-hands-size-12", of_size_12()),
        (
            "solve-three-hands-beyond-the-techniques",
            minimal(THREE, 6, Style::Mixed, 150),
        ),
    ];
    named(
        "solve",
        calls.map(|(name, puzzle)| (name, solve_params(&puzzle))),
    )
}

/// The calls that fail, with an error of every code that a caller can
/// provoke with this game. `unsupported` comes from `generate` alone: `hint`
/// and `solve` serve every size of the game.
pub(crate) fn error_calls() -> Vec<Call> {
    let GenerateResult { puzzle, .. } = generated(6, Style::Classic, None, 0);
    let (given, _) = puzzle.givens().filled().next().expect("a given");
    let blank = Puzzle::new(THREE, Grid::new(6), Signs::new(6)).expect("a blank puzzle");
    let impossible: Puzzle = IMPOSSIBLE.parse().expect("a puzzle in the text format");

    // A puzzle of a size that only the other game has.
    let odd = json!({ "rules": THREE, "size": 8, "givens": Grid::new(8), "signs": Signs::new(8) });

    // Boards with notes that are none. Their puzzle has no solution, but the
    // board is what the engine looks at first.
    let with_notes = |notes: Value| {
        let board = json!({ "cells": impossible.givens(), "notes": notes });
        json!({ "puzzle": impossible, "board": board })
    };
    let none = |size| json!(vec![vec![HandSet::EMPTY; size]; size]);
    let mut unknown = none(6);
    unknown[0][1] = json!([0, 3]);

    let generate = [
        (
            "error-invalid-request-three-hands-size",
            json!({ "rules": THREE, "size": 8, "seed": "1" }),
        ),
        // Difficulties that the game has and that are not offered: an expert
        // one on a small board, between two that are, and a medium one
        // without signs.
        (
            "error-unsupported-three-hands-expert",
            json!({ "rules": THREE, "size": 6, "seed": "1", "difficulty": "expert", "style": "mixed" }),
        ),
        (
            "error-unsupported-three-hands-medium-without-signs",
            json!({ "rules": THREE, "size": 9, "seed": "1", "difficulty": "medium", "style": "classic" }),
        ),
    ];
    let hint = [
        (
            "error-invalid-request-three-hands-board-size",
            hint_params(&puzzle, &Board::new(Grid::new(9))),
        ),
        ("error-invalid-request-three-hands-board-without-a-given", {
            let mut cells = puzzle.givens().clone();
            cells.set(given, None);
            hint_params(&puzzle, &Board::new(cells))
        }),
        (
            "error-invalid-request-three-hands-notes-of-another-size",
            with_notes(none(3)),
        ),
        (
            "error-invalid-request-three-hands-note-with-an-unknown-hand",
            with_notes(unknown),
        ),
        (
            "error-no-solution-three-hands",
            hint_params(&impossible, &Board::new(impossible.givens().clone())),
        ),
        (
            "error-not-unique-three-hands",
            hint_params(&blank, &Board::new(Grid::new(6))),
        ),
    ];
    let solve = [
        (
            "error-invalid-request-three-hands-solve",
            json!({ "puzzle": odd }),
        ),
        (
            "error-no-solution-three-hands-solve",
            solve_params(&impossible),
        ),
        ("error-not-unique-three-hands-solve", solve_params(&blank)),
    ];
    let mut calls = named("generate", generate);
    calls.extend(named("hint", hint));
    calls.extend(named("solve", solve));
    calls
}

/// The certificates inside a value of a step: why a cell cannot hold a hand,
/// for every cell and hand that the value says so of.
fn certificates(value: &Value) -> Vec<&Value> {
    let mut found = Vec::new();
    objects(value, &mut |map| {
        if let (Some(why), true) = (map.get("why"), map.contains_key("cell")) {
            found.push(why);
        }
    });
    found
}

/// The number of signs that a certificate looks through.
fn reach(why: &Value) -> usize {
    match why["kind"].as_str() {
        Some("linked") => 1 + reach(&why["why"]),
        Some("pair-quota" | "pair-capped") => 1,
        _ => 0,
    }
}

/// The entries of a list, or none where there is no list.
fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

/// Holds the calls of the three-hand game to what they are there for.
pub(crate) fn show_every_shape(entries: &[&Value]) {
    let results = |method: &'static str| {
        let calls = entries
            .iter()
            .filter(move |entry| entry["method"] == method);
        calls.filter_map(|entry| entry.get("result").map(|result| (*entry, result)))
    };

    // Every kind of hint, a step of every technique and every kind of reason,
    // on boards of every size.
    let hints = || results("hint");
    let texts = |pointer: &str| -> BTreeSet<&str> {
        hints()
            .filter_map(|(_, hint)| hint.pointer(pointer)?.as_str())
            .collect()
    };
    assert_eq!(texts("/kind"), set(["mistakes", "solved", "step", "stuck"]));
    let ladder = Technique::THREE_HAND_LADDER;
    assert_eq!(texts("/step/technique"), set(ladder.map(Technique::name)));
    let reasons = [
        "sign",
        "last-hand",
        "last-place",
        "line-count",
        "hand-fit",
        "line-fit",
        "what-if",
    ];
    assert_eq!(texts("/step/reason/kind"), set(reasons));
    let sizes = |method| -> BTreeSet<u64> {
        results(method)
            .filter_map(|(entry, _)| entry["params"]["puzzle"]["size"].as_u64())
            .collect()
    };
    assert_eq!(sizes("hint"), BTreeSet::from([6, 9, 12]));

    // A step that fills cells, one that rules hands out and one that does
    // both, for a step of a whole line as well.
    let does = |technique: &[Technique]| -> BTreeSet<Vec<&str>> {
        let names = set(technique.iter().map(|technique| technique.name()));
        let steps = hints().map(|(_, hint)| &hint["step"]);
        let steps = steps.filter(|step| {
            step["technique"]
                .as_str()
                .is_some_and(|t| names.contains(t))
        });
        steps
            .map(|step| {
                let kinds = list(&step["actions"]).filter_map(|action| action["kind"].as_str());
                set(kinds).into_iter().collect()
            })
            .collect()
    };
    let (place, eliminate) = ("place", "eliminate");
    let all = BTreeSet::from([vec![eliminate], vec![eliminate, place], vec![place]]);
    assert_eq!(does(&ladder), all);
    assert_eq!(does(&[Technique::LineCount]), all);
    assert_eq!(does(&[Technique::LongLineFit]), all);

    // Outside of the what-ifs, every reason why a cell cannot hold a hand,
    // and a way of one, of two and of three or more signs to it.
    let mut kinds = BTreeSet::new();
    let mut ways = BTreeSet::new();
    for (_, hint) in hints() {
        let reason = &hint["step"]["reason"];
        if reason["kind"] == "what-if" {
            continue;
        }
        for why in certificates(reason) {
            kinds.extend(why["kind"].as_str());
            if why["kind"] == "linked" {
                ways.insert(reach(why).min(3));
            }
        }
    }
    let exclusions = [
        "noted",
        "quota",
        "triple",
        "differ",
        "pair-quota",
        "pair-capped",
        "linked",
    ];
    assert_eq!(kinds, set(exclusions));
    assert_eq!(ways, BTreeSet::from([1, 2, 3]));
    // A note is cited on a board that has it.
    for (entry, hint) in hints() {
        let cites = certificates(hint).iter().any(|why| why["kind"] == "noted");
        assert!(!cites || entry["params"]["board"]["notes"].is_array());
    }

    // The states of the units of a line, and one, two and three ways to put a
    // hand into it.
    assert_eq!(
        states(hints().map(|(_, hint)| hint)),
        set(["dead", "kept", "refuted"])
    );
    let fits: BTreeSet<usize> = hints()
        .filter_map(|(_, hint)| hint["step"]["reason"]["fits"].as_array().map(Vec::len))
        .collect();
    assert_eq!(fits, BTreeSet::from([1, 2, 3]));
    // Every number of ways that is too many for a line-fit.
    let ways: BTreeSet<u64> = hints()
        .filter(|(_, hint)| hint["step"]["technique"] == Technique::LongLineFit.name())
        .filter_map(|(_, hint)| hint["step"]["reason"]["total"].as_u64())
        .collect();
    assert_eq!(ways, BTreeSet::from([4, 5, 6]));

    // Every end of a what-if, also right after the assumption, and a move of
    // every technique that a what-if follows: with and without a look through
    // a sign.
    assert_eq!(
        found(entries, "contradiction", "kind"),
        set(["conflict", "no-hand", "no-place", "rule"])
    );
    assert_eq!(
        found(entries, "violation", "kind"),
        set(["quota", "sign", "triple"])
    );
    let what_ifs = || {
        let reasons = hints().map(|(_, hint)| &hint["step"]["reason"]);
        reasons.filter(|reason| reason["kind"] == "what-if")
    };
    let at_once = what_ifs().filter(|reason| list(&reason["chain"]).next().is_none());
    let at_once: BTreeSet<&str> = at_once
        .filter_map(|reason| reason["contradiction"]["kind"].as_str())
        .collect();
    assert_eq!(at_once, set(["no-hand", "no-place"]));
    let mut moves = BTreeSet::new();
    for link in what_ifs().flat_map(|reason| list(&reason["chain"])) {
        let kind = link["reason"]["kind"].as_str().expect("a kind");
        let farthest = certificates(&link["reason"]).into_iter().map(reach).max();
        moves.insert((kind, farthest.unwrap_or(0)));
    }
    let followed = [
        ("last-hand", 0),
        ("last-hand", 1),
        ("last-place", 0),
        ("last-place", 1),
        ("sign", 0),
    ];
    assert_eq!(moves, BTreeSet::from(followed));

    // A puzzle for everything that the engine offers in this game as long as
    // the difficulty is left open, and one with a difficulty for every size
    // and style. The difficulties come up at one size or another.
    let table = capabilities().iter().filter(|entry| entry.rules == THREE);
    let lines: BTreeSet<(u64, &str)> = table
        .clone()
        .map(|entry| (u64::from(entry.size), entry.style.name()))
        .collect();
    let puzzles = |asked: bool| -> BTreeSet<(u64, &str)> {
        results("generate")
            .filter(|(entry, _)| entry["params"].get("difficulty").is_some() == asked)
            .filter_map(|(_, result)| {
                Some((
                    result["puzzle"]["size"].as_u64()?,
                    result["style"].as_str()?,
                ))
            })
            .collect()
    };
    assert_eq!(puzzles(false), lines);
    assert_eq!(puzzles(true), lines);
    let targets: BTreeSet<&str> = results("generate")
        .filter_map(|(entry, _)| entry["params"]["difficulty"].as_str())
        .collect();
    let offered = table.flat_map(|entry| entry.difficulties);
    assert_eq!(targets, set(offered.map(|difficulty| difficulty.name())));
    assert!(results("generate").any(|(_, result)| result["stats"]["attempts"] != 1));

    assert_eq!(sizes("solve"), BTreeSet::from([6, 9, 12]));

    // An error of every code that a caller can provoke with this game.
    assert_eq!(
        codes(entries, "generate"),
        names(&[ErrorCode::InvalidRequest, ErrorCode::Unsupported])
    );
    for method in ["hint", "solve"] {
        assert_eq!(
            codes(entries, method),
            names(&[
                ErrorCode::InvalidRequest,
                ErrorCode::NoSolution,
                ErrorCode::NotUnique,
            ]),
            "{method}"
        );
    }
}

/// What the units of the hints say of their states.
fn states<'a>(hints: impl Iterator<Item = &'a Value>) -> BTreeSet<&'a str> {
    let mut states = BTreeSet::new();
    for hint in hints {
        for unit in list(&hint["step"]["reason"]["units"]) {
            states.extend(list(&unit["states"]).filter_map(|state| state["status"].as_str()));
        }
    }
    states
}
