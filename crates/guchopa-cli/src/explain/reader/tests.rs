//! The words for the steps along whole puzzles, read again.

use guchopa_core::Rules;
use guchopa_generator::{Draw, GameRng, Style, reduce, sample_solution};
use guchopa_solver::logic::{Hint, LogicSolver};
use guchopa_solver::{ExactSolver, Uniqueness};

use super::*;
use crate::explain::hint_text;
use crate::explain::testing::shown;

/// Reads the hints of puzzle after puzzle.
#[derive(Default)]
struct Walk {
    reader: Reader,
    puzzles: usize,
    steps: usize,
}

impl Walk {
    /// Reads the words for `step` on `board`.
    fn read(
        &mut self,
        puzzle: &Puzzle,
        board: &Board,
        solution: Option<&Solution>,
        step: Step,
    ) -> Reading {
        self.steps += 1;
        let hint = Hint::Step(step);
        let text = hint_text(puzzle, board, &hint);
        let Hint::Step(step) = hint else {
            unreachable!("the hint was made of a step")
        };
        let read = self.reader.read(puzzle, board, solution, &step, &text);
        read.unwrap_or_else(|error| panic!("{error}"))
    }

    /// Reads the words for every step that a technique of a line or a cell
    /// has on `board`.
    fn read_instances(&mut self, puzzle: &Puzzle, board: &Board, solution: Option<&Solution>) {
        let marks = shown(board);
        let steps = LogicSolver::default().instances_with_marks(puzzle, board.cells(), &marks);
        for step in steps.expect("the solver knows the game") {
            self.read(puzzle, board, solution, step);
        }
    }

    /// Goes through the puzzle with the steps of the solver, doing what their
    /// words say, and reads every other step on the way as well.
    fn follow(&mut self, puzzle: &Puzzle, solution: &Solution) {
        self.puzzles += 1;
        let result = LogicSolver::default().solve_with_difficulty(puzzle);
        let mut board = Board::new(puzzle.givens().clone());
        for step in result.expect("the solver knows the game").steps {
            self.read_instances(puzzle, &board, Some(solution));
            let Reading { actions, notes } = self.read(puzzle, &board, Some(solution), step);
            for action in actions {
                if let Action::Place { cell, hand } = action {
                    board.set(cell, Some(hand));
                }
            }
            for (cell, note) in notes {
                board.set_note(cell, note);
            }
        }
    }

    /// Reads the hint for a board of a player, who has filled some cells
    /// rightly and has notes of any kind, also wrong ones.
    fn ask(&mut self, rng: &mut GameRng, puzzle: &Puzzle, solution: &Solution) {
        let mut board = Board::new(puzzle.givens().clone());
        for cell in Cell::all(puzzle.size()) {
            if rng.below(4) == 0 {
                board.set(cell, Some(solution.get(cell)));
            }
            if rng.below(3) == 0 {
                let note = HandSet::from_bits(rng.below(8) as u8);
                board.set_note(cell, note.expect("three hands have three bits"));
            }
        }
        match LogicSolver::default().hint(puzzle, &board).unwrap() {
            Hint::Step(step) => drop(self.read(puzzle, &board, Some(solution), step)),
            hint => assert!(matches!(hint, Hint::Solved | Hint::Stuck), "{hint:?}"),
        }
    }

    /// Goes through a puzzle with one solution, and reads the steps on any
    /// other board.
    fn visit(&mut self, puzzle: &Puzzle) {
        match ExactSolver::new().uniqueness(puzzle) {
            Uniqueness::Unique(solution) => {
                self.follow(puzzle, &solution);
                for seed in 0..3 {
                    self.ask(&mut GameRng::new(seed), puzzle, &solution);
                }
            }
            _ => self.read_instances(puzzle, &Board::new(puzzle.givens().clone()), None),
        }
    }
}

/// The puzzles of the three-hand game that `text` draws, with or without the
/// line that names the game, between lines of any kind.
fn drawings(text: &str) -> Vec<Puzzle> {
    let is_frame = |line: &str| line.starts_with("+-") && line.ends_with("-+");
    let mut puzzles = Vec::new();
    let mut lines = text
        .lines()
        .map(|line| line.trim().trim_end_matches(['"', ',', ';']));
    while let Some(line) = lines.next() {
        if !is_frame(line) {
            continue;
        }
        let mut drawn = format!("hands=3\n{line}\n");
        for line in lines.by_ref() {
            drawn += line;
            drawn += "\n";
            if is_frame(line) {
                break;
            }
        }
        puzzles.push(
            drawn
                .parse()
                .unwrap_or_else(|error| panic!("{error}: {drawn}")),
        );
    }
    puzzles
}

/// A puzzle with many `x` signs. Its first step is a `hand-fit` whose list has a
/// choice with paper on both sides of one of them.
const WITH_X_SIGNS: &str = "
    +-------------------+
    | .x. .x.x. . . . . |
    | x =     x x x x   |
    | .x. . .x.x.x.x.xS |
    | x     x         x |
    | .xS . .x. S .x. . |
    | x           x     |
    | . . . . SxPx.x.x. |
    |   x x x x         |
    | . . P P R S=S .x. |
    | x x   x           |
    | .x.x. RxS . .x.x. |
    |   x     =   x x   |
    | .x.x.x. S .x.x.x. |
    |   x           x x |
    | Px.x.x.x.x. . . R |
    |   x x x       x x |
    | .x. PxSxRx. . . . |
    +-------------------+";

#[test]
fn the_steps_of_the_puzzles_of_the_solver_are_told_truly() {
    let texts = [
        include_str!("../../../../guchopa-solver/tests/logic/three/examples.txt"),
        include_str!("../../../../guchopa-solver/tests/logic/three/hints.txt"),
        include_str!("../../../../guchopa-solver/tests/logic/three/ratings.rs"),
        WITH_X_SIGNS,
    ];
    let mut walk = Walk::default();
    for puzzle in texts.into_iter().flat_map(drawings) {
        walk.visit(&puzzle);
    }
    // Enough was read for the test to mean something.
    assert!(walk.puzzles >= 40, "{}", walk.puzzles);
    assert!(walk.steps >= 20_000, "{}", walk.steps);
    assert!(
        walk.reader.claims >= 10 * walk.steps,
        "{}",
        walk.reader.claims
    );
    let forms = &walk.reader.forms;
    assert!(forms.contains_key(" would break the x sign between {places}"));
}

/// Every copy of `text` with one of its words exchanged or one of its
/// sentences or lines left out.
fn wrong_copies(text: &str) -> Vec<String> {
    let mut copies = Vec::new();
    let mut exchange = |at: usize, old: &str, new: &str| {
        let (before, after) = text.split_at(at);
        let after = after.strip_prefix(old).expect("the word stands there");
        copies.push(format!("{before}{new}{after}"));
    };
    let sets: [&[&str]; 24] = [
        &["rock", "paper", "scissors"],
        &["R", "P", "S"],
        &["row", "column"],
        &["Row", "Column"],
        &[" = ", " x ", " > ", " < ", " v ", " ^ "],
        &["next to", "between"],
        &["as many as", "more than"],
        &["beats", "loses to"],
        &[" is ", " are ", " cannot be "],
        &["left", "right", "top", "bottom"],
        &["at least", "at most"],
        &["none there", "1 there", "2 there"],
        &["With no ", "With "],
        &["the other one", "the other 2"],
        &["takes", "leaves out"],
        &["cannot be", "can only be"],
        &["one way", "2 ways", "3 ways", "4 ways", "5 ways", "6 ways"],
        &[":", " at the same time:"],
        &["takes", "take"],
        &["different", "equal"],
        &["That forces", "Which in turn forces"],
        &["This way", "Neither of the two ways", "None of the 3 ways"],
        &["Both ways", "All 3 ways"],
        &["Rock", "Paper", "Scissors"],
    ];
    for set in sets {
        for old in set {
            for (at, _) in text.match_indices(old) {
                for new in set.iter().filter(|new| *new != old) {
                    exchange(at, old, new);
                }
            }
        }
    }
    for (at, digit) in text.match_indices(|c: char| c.is_ascii_digit()) {
        let number: u32 = digit.parse().expect("a digit");
        for other in [number.wrapping_sub(1), number + 1] {
            if other < 10 {
                exchange(at, digit, &other.to_string());
            }
        }
    }
    for (line, whole) in text.lines().enumerate() {
        let sentences: Vec<&str> = whole.split_inclusive(". ").collect();
        for out in 0..sentences.len() {
            let mut left = sentences.clone();
            left.remove(out);
            let mut lines: Vec<String> = text.lines().map(String::from).collect();
            lines[line] = left.concat().trim_end().to_owned();
            copies.push(lines.join("\n"));
        }
        let mut lines: Vec<&str> = text.lines().collect();
        lines.remove(line);
        copies.push(lines.join("\n"));
    }
    copies
}

#[test]
fn a_text_with_one_wrong_word_is_refused() {
    let examples = include_str!("../../../../guchopa-solver/tests/logic/three/examples.txt");
    let solver = LogicSolver::default();
    let (mut refused, mut also_true) = (0, 0);
    for puzzle in [examples, WITH_X_SIGNS].into_iter().flat_map(drawings) {
        let board = Board::new(puzzle.givens().clone());
        let mut steps = solver.instances(&puzzle, board.cells()).unwrap();
        steps.extend(solver.next_step(&puzzle, board.cells()).unwrap());
        for step in steps {
            let text = hint_text(&puzzle, &board, &Hint::Step(step.clone()));
            for copy in wrong_copies(&text) {
                let read = Reader::default().read(&puzzle, &board, None, &step, &copy);
                if read.is_ok() && names_another_cell(&text, &copy) {
                    also_true += 1;
                    continue;
                }
                assert!(read.is_err(), "{copy}\n\nis read as true, like\n\n{text}");
                refused += 1;
            }
        }
    }
    assert!(refused > 5000, "{refused}");
    assert!(also_true < refused / 1000, "{also_true}");
}

#[test]
fn a_list_of_ways_is_told_by_the_technique_of_its_length() {
    let examples = include_str!("../../../../guchopa-solver/tests/logic/three/examples.txt");
    let solver = LogicSolver::default();
    let mut seen = [0; 6];
    for puzzle in drawings(examples) {
        let board = Board::new(puzzle.givens().clone());
        for mut step in solver.instances(&puzzle, board.cells()).unwrap() {
            let Reason::LineFit { total, .. } = step.reason else {
                continue;
            };
            seen[usize::from(total) - 1] += 1;
            let (right, wrong) = if total <= 3 {
                (Technique::LineFit, Technique::LongLineFit)
            } else {
                (Technique::LongLineFit, Technique::LineFit)
            };
            for technique in [right, wrong] {
                step.technique = technique;
                let text = hint_text(&puzzle, &board, &Hint::Step(step.clone()));
                let read = Reader::default().read(&puzzle, &board, None, &step, &text);
                assert_eq!(read.is_ok(), technique == right, "{text}");
            }
        }
    }
    assert!(seen.iter().all(|&count| count > 0), "{seen:?}");
}

/// Whether `copy` differs from `text` only in the cell of one exclusion. Where a
/// way to fill a group of cells is out in two of them, the text tells of one, and
/// the same words can be true of the other.
fn names_another_cell(text: &str, copy: &str) -> bool {
    let differ = text
        .split(". ")
        .zip(copy.split(". "))
        .filter(|(one, other)| one != other);
    let differ: Vec<(&str, &str)> = differ.collect();
    let [(one, other)] = differ[..] else {
        return false;
    };
    let ends = |text: &str| {
        text.split_once(" cannot be ")
            .map(|(_, end)| end.to_owned())
    };
    ends(one).is_some() && ends(one) == ends(other)
}

/// The rules of the three-hand game.
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// A full board of size `n`, which the generator draws for every size of the
/// game.
fn full_board(rng: &mut GameRng, n: u8) -> Solution {
    sample_solution(rng, THREE, n).expect("the size is drawn")
}

/// A puzzle with the one solution `solution` in which some signs only say
/// that two hands differ: every clue of the board, with a third of the win
/// signs blurred to an `x`, taken back one by one in a random order for as
/// long as one solution is left.
fn blurred_puzzle(rng: &mut GameRng, solution: &Solution) -> Puzzle {
    let n = solution.size();
    let mut puzzle = Puzzle::from_solution(solution);
    for edge in Edge::all(n) {
        if puzzle.signs().get(edge) != Some(Sign::Same) && rng.below(3) == 0 {
            puzzle.set_sign(edge, Some(Sign::Differ)).unwrap();
        }
    }
    let mut clues: Vec<usize> = (0..Cell::count(n) + Edge::count(n)).collect();
    rng.shuffle(&mut clues);
    for clue in clues {
        let before = puzzle.clone();
        match clue.checked_sub(Cell::count(n)) {
            None => drop(puzzle.remove_given(Cell::from_index(clue, n))),
            Some(edge) => drop(puzzle.remove_sign(Edge::from_index(edge, n))),
        }
        if ExactSolver::new().count(&puzzle, 2) != 1 {
            puzzle = before;
        }
    }
    puzzle
}

/// Forms that no puzzle of the default run needs, or only a few: each has
/// to occur among many.
const RARE: [&str; 23] = [
    "in {line}, {cells} both hold {hand}, \
     and a third {hand} next to them would make three in a row",
    "in {line}, {cells} both hold {hand}, \
     and a third {hand} between them would make three in a row",
    "in {line}, {span} would then hold {hand} three times in a row, \
     because the cell in {places} holds it already",
    "the {mark} sign to {cell} asks for different hands, \
     and that cell already holds {hand}",
    "the {mark} sign from there to {cell} asks for different hands, \
     and that cell already holds {hand}",
    "the note of that cell leaves {hand} out",
    "their notes leave {hand} out",
    "leaves out a cell that can only be {hand}",
    "No other choice goes with what is left in {group}",
    " would break the x sign between {places}",
    " would break the x sign between them",
    "{mark} signs join the cells in {places}",
    "Now {cell} would have to be {hand} and {hand} at once:",
    "Now no hand is left for {cell}. ",
    "That leaves no cell for {hand}, so the {noun} cannot be completed",
    "That leaves only {cells} for {hand}, but the {noun} needs it in {count}",
    "Now {line} holds {hand} three times in a row, in {span}",
    "Now {line} holds {hand} in {count cells}, but it may hold it in {count} only",
    "Now the {mark} sign in {line} joins two different hands, in {places}",
    "Now the {mark} sign in {line} joins two equal hands, in {places}",
    "Now the {mark} sign in {line} is broken, in {places}: the cell in {places} \
     should win, but its {hand} does not beat the {hand} in {places}",
    "{cells} takes {hand} as well, but the chain does not need it",
    "{cells} take {hand} as well, but the chain does not need them",
];

#[test]
#[ignore = "goes through more than a million steps"]
fn the_steps_of_many_puzzles_are_told_truly() {
    let mut walk = Walk::default();
    for (n, seeds) in [(6, 600), (9, 150)] {
        for seed in 0..seeds {
            let mut rng = GameRng::new(seed);
            let solution = full_board(&mut rng, n);
            let mut puzzles: Vec<Puzzle> = Style::ALL
                .map(|style| reduce(&mut rng, &solution, style))
                .to_vec();
            puzzles.push(blurred_puzzle(&mut rng, &solution));
            for puzzle in puzzles {
                walk.follow(&puzzle, &solution);
                for _ in 0..4 {
                    walk.ask(&mut rng, &puzzle, &solution);
                }
            }
        }
    }
    println!(
        "{} puzzles, {} steps, {} claims",
        walk.puzzles, walk.steps, walk.reader.claims
    );
    for form in RARE {
        let read = walk.reader.forms.get(form).copied().unwrap_or(0);
        assert!(read >= 10, "{form}: {read}");
    }
}
