//! Holds the documents in `docs/` to the engine: the examples are read out
//! of the Markdown files, so a document that is wrong fails here.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use guchopa_core::{Board, Cell, Grid, Hand, Hands, Puzzle, Rules, violations};
use guchopa_generator::{
    GENERATOR_VERSION, GeneratorParams, Style, capabilities, generate_seeded, supported_sizes,
};
use guchopa_solver::logic::{
    Action, Contradiction, Difficulty, Hint, LogicConfig, LogicSolver, Marks, Reason, Step,
    Technique, chain_length, deductions,
};
use guchopa_solver::{ExactSolver, Uniqueness};

/// The rules of the two-hand game.
const TWO: Rules = Rules { hands: Hands::Two };

/// The rules of the three-hand game.
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// The root of the repository.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The text of a file of the repository.
fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The text of a document in `docs/`.
fn document(name: &str) -> String {
    text(&root().join("docs").join(name))
}

/// The lines of a document with the word whether they are inside a fenced
/// block. The fences themselves are left out.
fn lines(document: &str) -> impl Iterator<Item = (bool, &str)> {
    let mut inside = false;
    document.lines().filter_map(move |line| {
        if line.starts_with("```") {
            inside = !inside;
            return None;
        }
        Some((inside, line))
    })
}

/// The lines of every block of a document that is fenced as `text`.
fn blocks(document: &str) -> Vec<Vec<&str>> {
    let mut blocks = document.split("\n```text\n");
    blocks.next();
    blocks
        .map(|rest| {
            let (block, _) = rest.split_once("\n```\n").expect("a fence ends the block");
            block.lines().collect()
        })
        .collect()
}

/// The puzzle that the lines of a board draw.
fn board(lines: &[&str]) -> Puzzle {
    let drawn = lines.join("\n");
    drawn
        .parse()
        .unwrap_or_else(|error| panic!("{error}:\n{drawn}"))
}

/// The puzzle with one more hand on its board.
fn with(puzzle: &Puzzle, cell: Cell, hand: Hand) -> Puzzle {
    let mut givens = puzzle.givens().clone();
    givens.set(cell, Some(hand));
    Puzzle::new(puzzle.rules(), givens, puzzle.signs().clone()).expect("the hand is in the game")
}

/// Fills the empty cells from the `from`th cell on in every way that breaks
/// no rule on the way, until `limit` full boards are found, and returns how
/// many there are. It knows nothing about the game but [`violations`].
fn fillings(puzzle: &Puzzle, cells: &mut Grid, from: usize, limit: usize) -> usize {
    let next = Cell::all(puzzle.size())
        .enumerate()
        .skip(from)
        .find(|(_, cell)| cells.get(*cell).is_none());
    let Some((index, cell)) = next else {
        return 1;
    };
    let mut found = 0;
    for hand in puzzle.rules().hands {
        if found == limit {
            break;
        }
        cells.set(cell, Some(hand));
        // A rule that is broken among the filled cells stays broken.
        if violations(puzzle, cells).is_empty() {
            found += fillings(puzzle, cells, index + 1, limit - found);
        }
    }
    cells.set(cell, None);
    found
}

/// The number of solutions of a board, counted to two by trying every hand
/// in every empty cell. The exact solver has to agree.
fn solutions(puzzle: &Puzzle) -> usize {
    let found = fillings(puzzle, &mut puzzle.givens().clone(), 0, 2);
    assert_eq!(found, ExactSolver::new().count(puzzle, 2), "{puzzle}");
    found
}

/// The cells and hands of some actions, as the command-line tool lists
/// them.
fn cells(actions: &[Action]) -> String {
    let cells = actions.iter().map(|action| {
        let (cell, hand) = (action.cell(), action.hand());
        let relation = match action {
            Action::Place { .. } => "=",
            Action::Eliminate { .. } => "!=",
        };
        let (row, col) = (cell.row + 1, cell.col + 1);
        format!("r{row}c{col}{relation}{}", hand.letter())
    });
    cells.collect::<Vec<String>>().join(" ")
}

/// A step as `docs/techniques.md` writes it below a board.
fn step_line(step: &Step) -> String {
    let mut line = format!("{}: {}", step.technique, cells(&step.actions));
    if let Reason::WhatIf {
        chain,
        contradiction,
        ..
    } = &step.reason
    {
        line += &format!(" (chain of {})", chain_length(chain, contradiction));
    }
    line
}

/// The chain of a what-if as `docs/techniques.md` writes it, or nothing for
/// another step.
fn chain_lines(step: &Step) -> Vec<String> {
    let Reason::WhatIf {
        cell,
        assumed,
        chain,
        contradiction,
    } = &step.reason
    else {
        return Vec::new();
    };
    let place = |cell, hand| cells(&[Action::Place { cell, hand }]);
    let mut lines = vec![format!("suppose {}", place(*cell, *assumed))];
    for deduction in deductions(chain) {
        // The name of a reason of one line is that of its technique.
        let technique = Technique::LADDER.into_iter().find(|technique| {
            let kind = format!("{:?}", deduction[0].reason);
            kind.starts_with(&format!("{technique:?} "))
        });
        let actions: Vec<Action> = deduction.iter().map(|link| link.action).collect();
        lines.push(format!(
            "round {}, {}: {}",
            deduction[0].round,
            technique.expect("a chain is made of techniques of a line"),
            cells(&actions)
        ));
    }
    lines.push(match contradiction {
        Contradiction::Conflict { cell } => {
            let [rock, paper] = [Hand::Rock, Hand::Paper].map(|hand| place(*cell, hand));
            format!("contradiction: {rock} and {paper} at once")
        }
        Contradiction::Rule { violation } => format!("contradiction: {violation}"),
        Contradiction::NoHand { .. } | Contradiction::NoPlace { .. } => {
            panic!("a contradiction of the three-hand game")
        }
    });
    lines
}

/// The sections of a page whose headings of the second level start with
/// `start`, each as the rest of its heading and the text below it.
fn sections<'a>(page: &'a str, start: &str) -> Vec<(&'a str, &'a str)> {
    let sections = page.split("\n## ").skip(1);
    sections
        .filter_map(|section| section.strip_prefix(start))
        .map(|section| section.split_once('\n').expect("a heading ends"))
        .collect()
}

/// Checks that a step follows from its board: a hand that it places is the
/// only one that a solution of the board has there, and one that it rules
/// out is in none.
fn check_soundness(puzzle: &Puzzle, step: &Step) {
    let exact = ExactSolver::new();
    for action in &step.actions {
        for hand in puzzle.rules().hands {
            let is_out = match action {
                Action::Place { .. } => hand != action.hand(),
                Action::Eliminate { .. } => hand == action.hand(),
            };
            if is_out {
                let tried = with(puzzle, action.cell(), hand);
                assert_eq!(exact.count(&tried, 1), 0, "{action:?}: {puzzle}");
            }
        }
    }
}

#[test]
fn every_example_of_the_techniques_is_the_step_of_the_solver() {
    let document = document("techniques.md");
    let solver = LogicSolver::default();
    let exact = ExactSolver::new();
    let mut described = Vec::new();
    // The headings of the second level are the tiers, and those of the
    // third level number and name the techniques.
    for tier in document.split("\n## ").skip(1) {
        let (tier, parts) = tier.split_once('\n').expect("a heading ends");
        for part in parts.split("\n### ").skip(1) {
            let (heading, body) = part.split_once('\n').expect("a heading ends");
            let named: Vec<Technique> = heading
                .split("(`")
                .skip(1)
                .map(|name| {
                    let (name, _) = name.split_once("`)").expect("the name ends");
                    Technique::LADDER
                        .into_iter()
                        .find(|technique| technique.to_string() == name)
                        .unwrap_or_else(|| panic!("{name} is no technique"))
                })
                .collect();
            for technique in &named {
                described.push(*technique);
                let number = described.len();
                assert!(heading.contains(&format!("{number}. ")), "{heading}");
                let name = technique.difficulty().to_string();
                assert!(tier.to_lowercase().contains(&name), "{heading}: {tier}");
            }

            // Every block is a board with its step or the chain of the
            // step above it.
            let mut shown = Vec::new();
            let mut chains: Vec<String> = Vec::new();
            for block in blocks(body) {
                if block[0].starts_with("suppose ") {
                    assert_eq!(block, chains, "{heading}");
                    chains.clear();
                    continue;
                }
                assert!(chains.is_empty(), "{heading}: a chain is not told");
                let (line, drawn) = block.split_last().expect("a block has lines");
                let puzzle = board(drawn);
                let step = solver
                    .next_step(&puzzle, puzzle.givens())
                    .expect("a puzzle of the two-hand game")
                    .unwrap_or_else(|| panic!("{heading}: the solver has no step"));
                assert_eq!(*line, step_line(&step), "{heading}");
                // The board is one that can come up in a game: it can be
                // completed. Those of the what-ifs, and no others, have a
                // single solution, which a hint asks for.
                let solutions = exact.count(&puzzle, 2);
                assert!(solutions > 0, "{heading}");
                let is_what_if = matches!(step.reason, Reason::WhatIf { .. });
                assert_eq!(solutions == 1, is_what_if, "{heading}");
                chains = chain_lines(&step);
                shown.push(step.technique);
            }
            assert!(chains.is_empty(), "{heading}: a chain is not told");
            shown.dedup();
            assert_eq!(shown, named, "{heading}");
        }
    }
    assert_eq!(described, Technique::LADDER);
}

#[test]
fn a_hint_can_show_a_longer_chain_than_the_difficulty_lets_expect() {
    let document = document("techniques.md");
    assert!(document.contains("A hint of the game can show a longer chain than the difficulty"));
    let params = GeneratorParams {
        difficulty: Some(Difficulty::Expert),
        ..GeneratorParams::new(TWO, 6)
    };
    let made = generate_seeded(119, &params).expect("the request is offered");
    assert_eq!(made.difficulty, Difficulty::Expert);

    // One right entry that the solver would not have made yet, and then
    // nothing but its hints.
    let solver = LogicSolver::default();
    let mut board = Board::new(made.puzzle.givens().clone());
    let cell = Cell { row: 4, col: 1 };
    board.set(cell, Some(made.solution.get(cell)));
    let mut techniques = Vec::new();
    while let Ok(Hint::Step(step)) = solver.hint(&made.puzzle, &board) {
        for action in &step.actions {
            board.set(action.cell(), Some(action.hand()));
        }
        techniques.push(step.technique);
    }
    assert!(board.cells().is_full());
    assert!(
        techniques.contains(&Technique::WhatIfLong),
        "{techniques:?}"
    );
}

/// Checks the boards on which `docs/rules.md` solves a puzzle from start to
/// end: the first one is the easy puzzle of a seed with mixed clues, every
/// other one has the same signs and more cells of the only solution, and the
/// last one has them all.
fn check_solved_puzzle(boards: &[Puzzle], rules: Rules, size: u8, seed: u64) {
    assert!(boards.len() > 2);
    let params = GeneratorParams {
        difficulty: Some(Difficulty::Easy),
        ..GeneratorParams::new(rules, size)
    };
    assert_eq!(params.style, Style::Mixed);
    let generated = generate_seeded(seed, &params).expect("the request is offered");
    assert_eq!(boards[0], generated.puzzle);
    assert_eq!(generated.difficulty, Difficulty::Easy);

    assert_eq!(solutions(&boards[0]), 1);
    let solution = match ExactSolver::new().uniqueness(&boards[0]) {
        Uniqueness::Unique(solution) => solution,
        other => panic!("{other:?}"),
    };
    for pair in boards.windows(2) {
        let (before, after) = (&pair[0], &pair[1]);
        assert_eq!(before.signs(), after.signs());
        assert!(before.givens().count() < after.givens().count());
        for (cell, hand) in before.givens().filled() {
            assert_eq!(after.givens().get(cell), Some(hand), "{after}");
        }
        assert!(solution.satisfies(after), "{after}");
    }
    assert!(boards.last().expect("there are boards").givens().is_full());
}

/// The heading in `docs/rules.md` above the board with the notes.
const NOTES: &str = "\n### When a step fills no cell\n";

#[test]
fn the_puzzles_of_the_rules_are_solved_as_the_page_tells() {
    let document = document("rules.md");
    let words = document.split_whitespace().collect::<Vec<&str>>().join(" ");
    let boards = |text: &str| -> Vec<Puzzle> {
        let blocks = blocks(text);
        blocks.iter().map(|block| board(block)).collect()
    };
    let game = |name: &str| {
        let found = sections(&document, name);
        assert_eq!(found.len(), 1, "{name}");
        found[0].1
    };

    let two = boards(game("The game with two hands"));
    check_solved_puzzle(&two, TWO, 4, 13);
    assert!(words.contains("the easy 4x4 puzzle with two hands, mixed clues and the seed 13."));

    let (solved, noted) = game("The game with three hands")
        .split_once(NOTES)
        .expect("the section is there");
    let three = boards(solved);
    check_solved_puzzle(&three, THREE, 6, 28);
    assert!(words.contains("is the easy 6x6 puzzle with mixed clues and the seed 28."));

    // Every board of the page belongs to one of the two puzzles, but for
    // the one that shows what a note is for.
    let [board] = &boards(noted)[..] else {
        panic!("one board shows the notes");
    };
    assert_eq!(two.len() + three.len() + 1, blocks(&document).len());
    assert!(solutions(board) > 0);
    let solver = LogicSolver::default();
    let mut marks = Marks::new(board.size());
    for told in ["line-count: r1c2!=R", "line-count: r1c2=P"] {
        let step = solver.next_step_with_marks(board, board.givens(), &marks);
        let step = step.expect("the solver knows the game");
        let step = step.expect("the solver has a step");
        assert_eq!(step_line(&step), told);
        check_soundness(board, &step);
        marks.record(&step);
    }
}

#[test]
fn an_easy_puzzle_of_any_difficulty_is_not_the_easy_puzzle_of_its_seed() {
    let document = document("rules.md");
    assert!(document.contains("*Any* is a choice of its own."));
    let any = GeneratorParams::new(TWO, 6);
    let easy = GeneratorParams {
        difficulty: Some(Difficulty::Easy),
        ..any
    };
    let [any, easy] = [any, easy].map(|params| {
        let made = generate_seeded(2, &params);
        made.expect("the request is offered")
    });
    assert_eq!(any.difficulty, Difficulty::Easy);
    assert_eq!(easy.difficulty, Difficulty::Easy);
    assert_ne!(any.puzzle, easy.puzzle);
}

#[test]
fn the_rules_list_what_the_generator_offers() {
    let document = document("rules.md");
    let mut listed = Vec::new();
    for (rules, game) in [(TWO, "Two hands"), (THREE, "Three hands")] {
        for size in supported_sizes(rules) {
            let start = format!("| {game} | {size}x{size} | ");
            let row = document.lines().find_map(|line| line.strip_prefix(&start));
            let row = row.unwrap_or_else(|| panic!("no line for the size {size}"));
            let row = row.strip_suffix(" |").expect("the row ends");
            for (style, difficulties) in Style::ALL.into_iter().zip(row.split(" | ")) {
                listed.push((rules, *size, style, String::from(difficulties)));
            }
        }
    }
    let offered: Vec<_> = capabilities()
        .iter()
        .map(|entry| {
            let names = entry.difficulties.iter().map(Difficulty::to_string);
            let names: Vec<String> = names.collect();
            (entry.rules, entry.size, entry.style, names.join(", "))
        })
        .collect();
    assert_eq!(listed, offered);
    let rows = document.lines().filter(|line| line.contains(" hands | "));
    assert_eq!(rows.count() * Style::ALL.len(), offered.len());

    // The names of the styles that the command-line tool takes.
    for style in Style::ALL {
        assert!(document.contains(&format!("(`{style}`)")), "{style}");
    }
    let version = format!("This page was written for version {GENERATOR_VERSION}.");
    assert!(document.contains(&version), "{version}");
}

#[test]
fn a_puzzle_with_three_hands_of_any_difficulty_is_one_that_the_rules_list() {
    let words = document("rules.md");
    let words = words.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(words.contains(
        "With three hands it is always one of those that stand in the table for its board and its \
         clues."
    ));
    for entry in capabilities().iter().filter(|entry| entry.rules == THREE) {
        // A board of 9x9 takes this test a while without optimisation.
        let seeds = if entry.size < 9 { 0..12 } else { 0..2 };
        for seed in seeds {
            let params = GeneratorParams {
                style: entry.style,
                ..GeneratorParams::new(THREE, entry.size)
            };
            let made = generate_seeded(seed, &params).expect("the request is offered");
            assert!(entry.difficulties.contains(&made.difficulty), "{params:?}");
        }
    }
}

/// The puzzles of the first seeds of 6x6 with mixed clues, asked for with
/// `difficulty`, that are rated easy or medium, each with its rating.
fn easy_and_medium(rules: Rules, difficulty: Option<Difficulty>) -> Vec<(Puzzle, Difficulty)> {
    let params = GeneratorParams {
        difficulty,
        ..GeneratorParams::new(rules, 6)
    };
    let made = (0..60).map(|seed| generate_seeded(seed, &params).expect("the request is offered"));
    made.map(|made| (made.puzzle, made.difficulty))
        .filter(|(_, rating)| *rating <= Difficulty::Medium)
        .collect()
}

#[test]
fn the_comfort_that_the_rules_promise_needs_a_request_for_it() {
    let comfortable = |(puzzle, rating): &(Puzzle, Difficulty)| {
        let solver = LogicSolver::new(LogicConfig {
            max_tier: *rating,
            ..LogicConfig::default()
        });
        solver.comfortable(puzzle) == Ok(true)
    };
    let words = document("rules.md");
    let words = words.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(words.contains(
        "When you ask for an easy or a medium puzzle, you get a comfortable one.** This is so in \
         both games."
    ));
    assert!(words.contains(
        "On a board of 6x6 with mixed clues, most of the easy and medium puzzles that come up \
         this way are not comfortable, in either game."
    ));

    for rules in [TWO, THREE] {
        for asked in [Difficulty::Easy, Difficulty::Medium] {
            let puzzles = easy_and_medium(rules, Some(asked));
            assert_eq!(puzzles.len(), 60);
            assert!(puzzles.iter().all(comfortable), "{rules:?}: {asked}");
        }

        // The puzzles of the same ratings that nobody asked for by them.
        let puzzles = easy_and_medium(rules, None);
        let not = puzzles.iter().filter(|one| !comfortable(one)).count();
        assert!(2 * not > puzzles.len(), "{not} of {}", puzzles.len());
    }
}

/// The numbers in a text that were measured, as far as they can be told
/// from others: every percentage, every number with a decimal point and
/// every whole number from 100 on. A percentage keeps its sign, and the
/// commas between groups of digits are left out.
fn measured_numbers(text: &str) -> Vec<String> {
    let mut words = text.split_whitespace().peekable();
    let mut numbers = Vec::new();
    while let Some(word) = words.next() {
        let word = word.trim_matches(|c: char| !c.is_ascii_digit());
        let digits = word.replace(',', "");
        let Ok(number) = digits.parse::<f64>() else {
            continue;
        };
        if words.peek().is_some_and(|next| next.starts_with('%')) {
            numbers.push(format!("{digits} %"));
        } else if digits.contains('.') || number >= 100.0 {
            numbers.push(digits);
        }
    }
    numbers
}

/// The record of the calibration, taken apart. The two games come in the
/// order of [`GAMES`].
struct Record {
    /// The text that is written by hand and belongs to one game: the
    /// sections whose headings name it.
    written: [String; 2],
    /// The generated tables of each game, which stand between its markers.
    generated: [String; 2],
    /// The text about both games: what comes before the first section, and
    /// the sections that name no game.
    shared: String,
}

/// The two games as the record names them: in the headings of its sections,
/// and in the markers around the generated part and the command behind it.
const GAMES: [(&str, &str); 2] = [
    ("The two-hand game: ", "report"),
    ("The three-hand game: ", "report --hands 3"),
];

fn record() -> Record {
    let mut text = document("logic-solver-analysis.md");
    let generated = GAMES.map(|(_, report)| {
        let [begin, end] =
            ["begin", "end"].map(|side| format!("\n<!-- guchopa-analysis {report}: {side} -->\n"));
        let (before, rest) = text.split_once(&begin).expect("the generated part starts");
        let (generated, after) = rest.split_once(&end).expect("the generated part ends");
        let generated = String::from(generated);
        text = format!("{before}\n{after}");
        generated
    });
    let mut written = [String::new(), String::new()];
    let mut shared = String::new();
    let mut games = Vec::new();
    for section in text.split("\n## ") {
        let game = GAMES.iter().position(|(name, _)| section.starts_with(name));
        let part = match game {
            Some(game) => &mut written[game],
            None => &mut shared,
        };
        *part += section;
        part.push('\n');
        games.extend(game);
    }
    // First everything about the one game and then everything about the
    // other.
    assert!(games.is_sorted() && games.contains(&0) && games.contains(&1));
    Record {
        written,
        generated,
        shared,
    }
}

/// Checks that every measured number of a text is in one of the tables,
/// apart from the `others`, each of which has to be there. Returns how many
/// numbers the text has. What stands in a fenced block is no text.
fn check_numbers(text: &str, tables: &[&str], others: &[&str]) -> usize {
    let prose: Vec<&str> = lines(text)
        .filter_map(|(fenced, line)| (!fenced).then_some(line))
        .collect();
    let numbers = measured_numbers(&prose.join("\n"));
    let known: Vec<String> = tables
        .iter()
        .flat_map(|part| measured_numbers(part))
        .collect();
    let unknown: Vec<&String> = numbers
        .iter()
        .filter(|&number| !known.contains(number))
        .filter(|&number| !others.contains(&number.as_str()))
        .collect();
    assert!(unknown.is_empty(), "in no table: {unknown:?}");
    for other in others {
        let used = numbers.iter().any(|number| number == other);
        assert!(used, "{other} is not in the text any more");
    }
    numbers.len()
}

/// The part of a page from one line on and up to another one.
fn between<'a>(page: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = page.split_once(start).expect("the part starts");
    let (part, _) = rest.split_once(end).expect("the part ends");
    part
}

#[test]
fn the_numbers_in_a_text_are_found() {
    assert_eq!(
        measured_numbers("At 6x6, 5 of 1,457 (54.3 %) and 1.8\n% of 99; 0.88, 300."),
        ["1457", "54.3 %", "1.8 %", "0.88", "300"]
    );
}

/// A number of the text can stand in a table by chance or belong to another
/// line of it. What this finds is a number that a new report has moved, and
/// a slip of the pen.
#[test]
fn the_numbers_in_the_text_of_the_record_are_in_its_tables() {
    let record = record();
    let [two, three] = record.generated.each_ref().map(String::as_str);

    // The attempts that the rule asks for, and the shares with their
    // standard errors.
    let others = ["1500", "10 %", "0.4", "35 %", "1.5"];
    assert!(check_numbers(&record.written[0], &[two], &others) > 80);
    // The text on three hands compares some of its numbers with those of the
    // other game.
    let of_two_hands = ["11.4 %", "14.7 %", "3.17", "5.54"];
    check_numbers(&of_two_hands.join("\n"), &[two], &[]);
    let mut others = vec!["50 %", "0.7", "0.9", "1.6", "2.2"];
    others.extend(of_two_hands);
    assert!(check_numbers(&record.written[1], &[three], &others) > 150);
    check_numbers(&record.shared, &[two, three], &[]);

    // The README of the generator quotes the tables on comfort, where the
    // others are differences of two means, and those on the yield.
    let readme = text(&root().join("crates/guchopa-generator/README.md"));
    let comfort = between(&readme, "\n### Comfort\n", "\n`reduce` is ");
    assert!(check_numbers(comfort, &[two], &["0.36", "0.52", "1.94"]) > 40);
    let lists = between(&readme, "\n### The lists of three hands\n", "\n## ");
    assert!(check_numbers(lists, &[three], &[]) > 25);

    // The README of the solver quotes the ratings of the minimal puzzles and
    // the lengths of the what-ifs. The others are the lines that a test of
    // the solver counts.
    let readme = text(&root().join("crates/guchopa-solver/README.md"));
    let two_hands = between(&readme, "\n## Logic solver\n", "\n### What-if\n");
    assert!(check_numbers(two_hands, &[two], &[]) > 15);
    let three_hands = between(&readme, "\n### Three hands\n", "\n#### ");
    let others = ["104712", "1308", "494718"];
    assert!(check_numbers(three_hands, &[three], &others) > 20);
}

/// The tables of the record are far too slow to be made here. What can be
/// checked is that they are those of this version of the generator, which
/// a change that moves a puzzle or a rating raises, and of this ladder.
#[test]
fn the_record_of_the_calibration_is_that_of_this_engine() {
    let version = format!("with version {GENERATOR_VERSION} of the generator");
    for (generated, (_, report)) in record().generated.iter().zip(GAMES) {
        let words = generated.split_whitespace().collect::<Vec<&str>>();
        assert!(words.join(" ").contains(&version), "{version}");

        // The whole report of the game, the times included.
        let command = format!("\ncargo run --release -p guchopa-analysis -- {report} --times");
        assert!(generated.contains(&command), "{command}");

        let output = Command::new(env!("CARGO_BIN_EXE_guchopa-analysis"))
            .args(report.split(' '))
            .arg("ladder")
            .output()
            .expect("the program starts");
        let report = String::from_utf8(output.stdout).expect("the report is text");
        let ladder = report.find("### The ladder").expect("the part is there");
        assert!(generated.contains(report[ladder..].trim_end()), "{report}");
    }
}

/// The address of a heading on a page, as the web pages of repositories
/// make it: small letters, a hyphen for every space, and no other sign.
/// [`anchors`] tells what happens to equal headings.
fn anchor(heading: &str) -> String {
    let kept = heading.chars().filter_map(|c| match c {
        ' ' | '-' => Some('-'),
        '_' => Some('_'),
        c if c.is_alphanumeric() => Some(c),
        _ => None,
    });
    kept.collect::<String>().to_lowercase()
}

/// The addresses of all headings of a page. Where several headings are
/// equal, the first one has the plain address, and a number from 1 on
/// follows that of each further one.
fn anchors(page: &str) -> Vec<String> {
    let mut plain = Vec::new();
    let mut anchors = Vec::new();
    for (_, line) in lines(page).filter(|(fenced, _)| !fenced) {
        let title = line.trim_start_matches('#');
        if title.len() == line.len() {
            continue;
        }
        let anchor = anchor(title.trim());
        anchors.push(
            match plain.iter().filter(|&other| *other == anchor).count() {
                0 => anchor.clone(),
                earlier => format!("{anchor}-{earlier}"),
            },
        );
        plain.push(anchor);
    }
    anchors
}

#[test]
fn equal_headings_of_a_page_have_addresses_of_their_own() {
    let page =
        "# A page\n## What-ifs\n```\n## What-ifs\n```\n### What-ifs\n## `x`, or not\n## What-ifs";
    assert_eq!(
        anchors(page),
        ["a-page", "what-ifs", "what-ifs-1", "x-or-not", "what-ifs-2"]
    );
}

#[test]
fn every_relative_link_of_the_documents_leads_somewhere() {
    let root = root();
    let mut documents = vec![root.join("README.md")];
    for directory in ["docs", "crates", "packages"] {
        let entries = fs::read_dir(root.join(directory)).expect("the directory is there");
        for entry in entries {
            let path = entry.expect("the entry can be read").path();
            let page = if path.is_dir() {
                path.join("README.md")
            } else {
                path
            };
            if page.extension().is_some_and(|extension| extension == "md") && page.is_file() {
                documents.push(page);
            }
        }
    }
    documents.sort();
    assert!(documents.len() > 10, "{documents:?}");

    let mut followed = 0;
    for page in &documents {
        let content = text(page);
        let prose: Vec<&str> = lines(&content)
            .filter_map(|(fenced, line)| (!fenced).then_some(line))
            .collect();
        for target in prose.join("\n").split("](").skip(1) {
            let (target, _) = target.split_once(')').expect("the link ends");
            if target.contains("://") {
                continue;
            }
            let (path, heading) = target.split_once('#').unwrap_or((target, ""));
            let path = if path.is_empty() {
                page.clone()
            } else {
                page.parent().expect("a file has a directory").join(path)
            };
            assert!(path.exists(), "{}: {target}", page.display());
            if !heading.is_empty() {
                let anchors = anchors(&text(&path));
                assert!(
                    anchors.iter().any(|anchor| anchor == heading),
                    "{}: {target}",
                    page.display()
                );
            }
            followed += 1;
        }
    }
    assert!(followed > 20, "{followed} links");
}
