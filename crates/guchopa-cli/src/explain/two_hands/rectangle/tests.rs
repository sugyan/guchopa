//! The words for every kind of side of a `rectangle` and for what follows.

use guchopa_core::{Board, Hand, Hands, Line, Puzzle, Rules};
use guchopa_generator::{GameRng, Style, reduce, sample_solution};
use guchopa_solver::logic::{Difficulty, Hint, Link, LogicConfig, LogicSolver, Reason, Technique};

use crate::explain::testing::{first_step, told};
use crate::explain::words::noun;
use crate::explain::{hint_text, step_line};

#[test]
fn a_count_with_a_pair_an_equal_pair_and_a_sign_are_told() {
    let words = told(
        "
        +---------+
        | . . . R |
        |         |
        | R . . . |
        |   =     |
        | . . .x. |
        |         |
        | .=. . . |
        +---------+",
    );
    assert_eq!(
        words,
        [
            "rectangle (expert)",
            "In column 1, the empty cells in rows 3 and 4 hold the same hand. With two empty \
             cells of column 2 they are the corners of a rectangle, and its other three sides \
             show this:",
            "  - In row 3, the cells in columns 1 and 2 hold different hands: an x sign joins \
             the empty cells in columns 3 and 4, which take one rock and one paper. The row \
             needs one more of each for its other two empty cells.",
            "  - In column 2, the cells in rows 3 and 4 hold different hands: an = sign joins \
             the empty cells in rows 2 and 3, and with their hand in row 4 as well, rows 2 to 4 \
             would hold it three times in a row.",
            "  - In row 4, the cells in columns 2 and 1 hold the same hand: an = sign joins them.",
            "The hand changes along two of the three sides, and the second change undoes the \
             first, so the two cells of column 1 hold the same hand.",
            "That leaves one way to complete column 1, from top to bottom: R R P P. Every other \
             way to fill the column gives the two cells different hands or breaks a rule: the \
             column needs 1 more rock and 2 more paper, and no three equal hands may stand in a \
             row.",
            "So in column 1, row 1 is rock and rows 3 and 4 are paper.",
        ]
    );
}

#[test]
fn a_side_with_a_list_shows_the_ways_of_its_line() {
    let words = told(
        "
        +---------+
        | . R . . |
        |     x   |
        | P R .x. |
        |         |
        | R P .x. |
        |   =   = |
        | . P . . |
        +---------+",
    );
    assert_eq!(
        words,
        [
            "rectangle (expert)",
            "In row 1, the empty cells in columns 3 and 4 hold the same hand. With two empty \
             cells of row 2 they are the corners of a rectangle, and its other three sides show \
             this:",
            "  - In column 3, the cells in rows 1 and 2 hold different hands: an x sign joins \
             them.",
            "  - In row 2, the cells in columns 3 and 4 hold different hands: an x sign joins \
             them.",
            "  - In column 4, the cells in rows 2 and 1 hold the same hand: column 4 can be \
             completed in 2 ways, from top to bottom: R R P P and P P R R. These are all the \
             ways to fill the column without breaking a rule: the column needs 2 more rock and 2 \
             more paper, an = sign joins the cells in rows 3 and 4, and no three equal hands may \
             stand in a row. The two cells hold the same hand in all of them.",
            "The hand changes along two of the three sides, and the second change undoes the \
             first, so the two cells of row 1 hold the same hand.",
            "That leaves one way to complete row 1, from left to right: R R P P. Every other \
             way to fill the row gives the two cells different hands or breaks a rule: the row \
             needs 1 more rock and 2 more paper, and no three equal hands may stand in a row.",
            "So in row 1, column 1 is rock and columns 3 and 4 are paper.",
        ]
    );
}

#[test]
fn the_last_two_empty_cells_of_a_line_are_told() {
    let words = told(
        "
        +---------+
        | . R P . |
        |     x   |
        | P=P R R |
        | x       |
        | R . . . |
        |   x     |
        | . .=. . |
        +---------+",
    );
    assert_eq!(
        words,
        [
            "rectangle (expert)",
            "In row 3, the empty cells in columns 2 and 3 hold the same hand. With two empty \
             cells of row 4 they are the corners of a rectangle, and its other three sides show \
             this:",
            "  - In column 2, the cells in rows 3 and 4 hold different hands: an x sign joins \
             them.",
            "  - In row 4, the cells in columns 2 and 3 hold the same hand: an = sign joins them.",
            "  - In column 3, the cells in rows 4 and 3 hold different hands: they are the last \
             two empty cells of the column, which needs one more rock and one more paper.",
            "The hand changes along two of the three sides, and the second change undoes the \
             first, so the two cells of row 3 hold the same hand.",
            "That leaves one way to complete row 3, from left to right: R P P R. Every other \
             way to fill the row gives the two cells different hands or breaks a rule: the row \
             needs 1 more rock and 2 more paper, and no three equal hands may stand in a row.",
            "So in row 3, columns 2 and 3 are paper and column 4 is rock.",
        ]
    );
}

#[test]
fn several_ways_can_be_left_for_the_line() {
    let words = told(
        "
        +---------+
        | .x. . . |
        |         |
        | . . P . |
        |   =   = |
        | . . .=. |
        |         |
        | . . . . |
        +---------+",
    );
    assert_eq!(
        words,
        [
            "rectangle (expert)",
            "In row 2, the empty cells in columns 2 and 4 hold different hands. With two empty \
             cells of row 3 they are the corners of a rectangle, and its other three sides show \
             this:",
            "  - In column 2, the cells in rows 2 and 3 hold the same hand: an = sign joins them.",
            "  - In row 3, the cells in columns 2 and 4 hold different hands: an = sign joins \
             the empty cells in columns 3 and 4, and with their hand in column 2 as well, \
             columns 2 to 4 would hold it three times in a row.",
            "  - In column 4, the cells in rows 3 and 2 hold the same hand: an = sign joins them.",
            "The hand changes along one of the three sides only, so the two cells of row 2 hold \
             different hands.",
            "That leaves 2 ways to complete row 2, from left to right: R R P P and R P P R. \
             Every other way to fill the row gives the two cells the same hand or breaks a rule: \
             the row needs 2 more rock and 1 more paper, and no three equal hands may stand in a \
             row. A cell that holds the same hand in all of them is certain.",
            "So row 2, column 1 is rock.",
        ]
    );
}

#[test]
fn a_cell_on_which_all_ways_of_the_line_agree_is_told() {
    // Column 2 has two more ways, P R R P P R P R and P R P R R P R P. They
    // have a rock in row 2 as well, and the text says nothing against that.
    let words = told(
        "
        +-----------------+
        | . P . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |   =             |
        | . . . . . . . . |
        |     =           |
        | . .x. . . . . . |
        |                 |
        | . .=. . . . . . |
        |                 |
        | . . . . . . . . |
        +-----------------+",
    );
    assert_eq!(
        words,
        [
            "rectangle (expert)",
            "In column 2, the empty cells in rows 6 and 7 hold the same hand. With two empty \
             cells of column 3 they are the corners of a rectangle, and its other three sides \
             show this:",
            "  - In row 6, the cells in columns 2 and 3 hold different hands: an x sign joins \
             them.",
            "  - In column 3, the cells in rows 6 and 7 hold different hands: an = sign joins the \
             empty cells in rows 5 and 6, and with their hand in row 7 as well, rows 5 to 7 would \
             hold it three times in a row.",
            "  - In row 7, the cells in columns 3 and 2 hold the same hand: an = sign joins them.",
            "The hand changes along two of the three sides, and the second change undoes the \
             first, so the two cells of column 2 hold the same hand.",
            "That leaves 2 ways to complete column 2, from top to bottom: P R R P P R R P and P R \
             P R R P P R. Every other way to fill the column gives the two cells different hands \
             or breaks a rule: the column needs 4 more rock and 3 more paper, an = sign joins the \
             cells in rows 4 and 5, and no three equal hands may stand in a row. A cell that \
             holds the same hand in all of them is certain.",
            "So row 2, column 2 is rock.",
        ]
    );
}

#[test]
fn a_count_with_several_pairs_is_told() {
    let words = told(
        "
        +-------------+
        | . . . . . . |
        |             |
        | . . . . R . |
        |             |
        | .x. .x. . . |
        |           x |
        | . . . . .=. |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+",
    );
    assert_eq!(
        words,
        [
            "rectangle (expert)",
            "In column 5, the empty cells in rows 3 and 4 hold the same hand. With two empty \
             cells of column 6 they are the corners of a rectangle, and its other three sides \
             show this:",
            "  - In row 3, the cells in columns 5 and 6 hold different hands: x signs join the \
             empty cells in columns 1 and 2, and columns 3 and 4, and each pair takes one rock \
             and one paper. The row needs one more of each for its other two empty cells.",
            "  - In column 6, the cells in rows 3 and 4 hold different hands: an x sign joins \
             them.",
            "  - In row 4, the cells in columns 6 and 5 hold the same hand: an = sign joins them.",
            "The hand changes along two of the three sides, and the second change undoes the \
             first, so the two cells of column 5 hold the same hand.",
            "That leaves 2 ways to complete column 5, from top to bottom: R R P P R P and P R P \
             P R R. Every other way to fill the column gives the two cells different hands or \
             breaks a rule: the column needs 2 more rock and 3 more paper, and no three equal \
             hands may stand in a row. A cell that holds the same hand in all of them is certain.",
            "So in column 5, rows 3 and 4 are paper and row 5 is rock.",
        ]
    );
}

#[test]
fn a_hand_can_stay_the_same_all_the_way() {
    let words = told(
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
        words,
        [
            "rectangle (expert)",
            "In column 3, the empty cells in rows 2 and 3 hold the same hand. With two empty \
             cells of column 2 they are the corners of a rectangle, and its other three sides \
             show this:",
            "  - In row 2, the cells in columns 3 and 2 hold the same hand: an = sign joins them.",
            "  - In column 2, the cells in rows 2 and 3 hold the same hand: an = sign joins them.",
            "  - In row 3, the cells in columns 2 and 3 hold the same hand: an = sign joins them.",
            "The hand stays the same along all three sides, so the two cells of column 3 hold \
             the same hand.",
            "That leaves one way to complete column 3, from top to bottom: R P P R. Every other \
             way to fill the column gives the two cells different hands or breaks a rule: the \
             column needs 1 more rock and 2 more paper, and no three equal hands may stand in a \
             row.",
            "So in column 3, row 1 is rock and rows 2 and 3 are paper.",
        ]
    );
}

#[test]
fn a_hand_can_change_along_every_side() {
    let words = told(
        "
        +-----------------+
        | P R=R P R=R P P |
        |   =             |
        | P R R P R P P R |
        |               = |
        | R P P R P P R R |
        |     =           |
        | P R P R P R=R P |
        |                 |
        | R PxR P R . P . |
        |                 |
        | . . . R P . . . |
        |           =     |
        | .=. . P . . . . |
        |                 |
        | R P P R . . R P |
        +-----------------+",
    );
    assert_eq!(
        words,
        [
            "rectangle (expert)",
            "In row 7, the empty cells in columns 5 and 6 hold different hands. With two empty \
             cells of row 8 they are the corners of a rectangle, and its other three sides show \
             this:",
            "  - In column 5, the cells in rows 7 and 8 hold different hands: they are the last \
             two empty cells of the column, which needs one more rock and one more paper.",
            "  - In row 8, the cells in columns 5 and 6 hold different hands: they are the last \
             two empty cells of the row, which needs one more rock and one more paper.",
            "  - In column 6, the cells in rows 8 and 7 hold different hands: an = sign joins \
             the empty cells in rows 6 and 7, and with their hand in row 8 as well, rows 6 to 8 \
             would hold it three times in a row.",
            "The hand changes along all three sides, and the second change undoes the first, so \
             the two cells of row 7 hold different hands.",
            "That leaves 3 ways to complete row 7, from left to right: R R P P R P R P, R R P P \
             R P P R and P P R P R P R R. Every other way to fill the row gives the two cells \
             the same hand or breaks a rule: the row needs 4 more rock and 3 more paper, an = \
             sign joins the cells in columns 1 and 2, and no three equal hands may stand in a \
             row. A cell that holds the same hand in all of them is certain.",
            "So in row 7, column 5 is rock and column 6 is paper.",
        ]
    );
}

#[test]
fn a_rectangle_fits_on_one_line_of_a_list() {
    let step = first_step(
        "
        +---------+
        | . . . R |
        |         |
        | R . . . |
        |   =     |
        | . . .x. |
        |         |
        | .=. . . |
        +---------+",
    );
    assert_eq!(
        step_line(Hands::Two, 9, &step),
        "  9  rectangle         r1c1=R r3c1=P r4c1=P"
    );
}

/// What the text has to say of the hands that `line` still needs on `board`:
/// a part of a sentence.
fn needed(puzzle: &Puzzle, board: &Board, line: Line) -> String {
    let needed = |hand: Hand| {
        let cells = line.cells(puzzle.size());
        let held = cells.filter(|&cell| board.get(cell) == Some(hand)).count();
        match usize::from(puzzle.rules().quota(puzzle.size())) - held {
            0 => format!("no more {hand}"),
            count => format!("{count} more {hand}"),
        }
    };
    format!(
        "the {} needs {} and {}",
        noun(line),
        needed(Hand::Rock),
        needed(Hand::Paper)
    )
}

/// Checks the numbers in the words for the rectangle of `reason` on `board`,
/// which are `text`. Returns the number of lists that its sides show.
fn check_counts(puzzle: &Puzzle, board: &Board, reason: &Reason, text: &str) -> usize {
    let Reason::Rectangle { line, sides, .. } = reason else {
        panic!("the step is a rectangle: {reason:?}");
    };
    let told: Vec<&str> = text.lines().collect();
    // The heading, the claim, the three sides, what follows from them, the ways
    // that are left and what is filled.
    assert_eq!(told.len(), 8, "{text}");
    let check = |line: Line, told: &str| {
        let line = needed(puzzle, board, line);
        assert!(told.contains(&line), "{line}\n{text}\n{puzzle}");
    };
    check(*line, told[6]);
    let mut lists = 0;
    for (side, told) in sides.iter().zip(&told[2..5]) {
        if let Link::List { line, .. } = side.why {
            check(line, told);
            lists += 1;
        }
    }
    lists
}

#[test]
fn a_text_counts_what_its_lines_need() {
    // The words take the empty cells of a line from the lists of the step. On
    // the way through puzzles, up to the first what-if, the numbers are those
    // of the board.
    let solver = LogicSolver::new(LogicConfig {
        max_tier: Difficulty::Expert,
        ..LogicConfig::default()
    });
    let (mut steps, mut lists) = (0, 0);
    for size in [4, 6] {
        for number in 0..100 {
            let (style, seed) = match number % 2 {
                0 => (Style::Mixed, number / 2),
                _ => (Style::SignHeavy, number / 2),
            };
            let mut rng = GameRng::new(seed);
            let rules = Rules { hands: Hands::Two };
            let solution = sample_solution(&mut rng, rules, size).expect("a size of the game");
            let puzzle = reduce(&mut rng, &solution, style);
            let mut board = Board::new(puzzle.givens().clone());
            let result = solver.solve_with_difficulty(&puzzle);
            for step in result.expect("the solver knows the game").steps {
                if step.technique == Technique::Rectangle {
                    let text = hint_text(&puzzle, &board, &Hint::Step(step.clone()));
                    lists += check_counts(&puzzle, &board, &step.reason, &text);
                    steps += 1;
                }
                for action in &step.actions {
                    board.set(action.cell(), Some(action.hand()));
                }
            }
        }
    }
    assert!(
        steps > 40 && lists > 20,
        "{steps} rectangles, {lists} lists"
    );
}
