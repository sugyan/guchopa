//! The technique `rectangle` against the exact solver: whatever a rectangle
//! fills, every solution of the board has there.
//!
//! The step of the solver is the first rectangle of a board, and only where
//! no technique of a single line applies. Here every rectangle of a board is
//! checked, on every board on the way through a puzzle: on puzzles of the
//! generator in each of its styles, also after right entries of a player, and
//! on boards that show so little of a solution that they have others as well.

use guchopa_core::{Cell, Grid, Hand, HandSet, Hands, Line, Puzzle};
use guchopa_generator::Style;
use guchopa_solver::logic::verify::{rectangles, verify_step};
use guchopa_solver::logic::{Link, LogicConfig, LogicSolver, Reason, Step, Technique};
use guchopa_solver::{ExactSolver, LineTable};

use crate::common::{Lcg, cut, full_board, styled_puzzle};

/// What a sweep over boards has seen.
#[derive(Debug, Default)]
struct Seen {
    /// The boards, those of them with a rectangle, and the rectangles.
    boards: usize,
    with_one: usize,
    rectangles: usize,
    /// The rectangles in a line with more ways than a step may list that fill
    /// nothing but cells on which all of these agree.
    agreed: usize,
    /// The steps of the solver that are rectangles.
    steps: usize,
    /// The starting boards with more than one solution.
    open: usize,
    /// The links of the sides: signs, pairs, counts and lists.
    links: [usize; 4],
}

/// The hand that is not `hand`.
fn other(hand: Hand) -> Hand {
    match hand {
        Hand::Rock => Hand::Paper,
        Hand::Paper | Hand::Scissors => Hand::Rock,
    }
}

/// The puzzle with the signs of `puzzle` and the cells of `placed`.
fn board(puzzle: &Puzzle, placed: &Grid) -> Puzzle {
    Puzzle::new(puzzle.rules(), placed.clone(), puzzle.signs().clone()).expect("hands of the game")
}

/// Whether `line` has more ways than a step may list and all of them have, in
/// every cell that `step` fills, the hand of the step.
fn is_agreed(puzzle: &Puzzle, placed: &Grid, line: Line, step: &Step) -> bool {
    let table = LineTable::get(puzzle.rules(), placed.size()).expect("two hands");
    let allowed = |hand: Option<Hand>| hand.map_or(HandSet::full(Hands::Two), HandSet::only);
    let ways = table.matching(placed.line(line).map(allowed), puzzle.signs().line(line));
    let agree = |cell: Cell, hand: Hand| {
        let pos = line.position(cell).expect("a cell of the line");
        ways.candidates(pos) == HandSet::only(hand)
    };
    let most = usize::from(LogicConfig::default().max_completions);
    let mut filled = step.actions.iter();
    ways.len() > most && filled.all(|action| agree(action.cell(), action.hand()))
}

/// Checks every rectangle on the board `placed` of `puzzle`, which has a
/// solution: with the other hand in a cell that it fills, the board has none.
fn check(puzzle: &Puzzle, placed: &Grid, seen: &mut Seen) {
    let config = LogicConfig::default();
    let exact = ExactSolver::new();
    // Many rectangles fill the same cell with the same hand.
    let mut forced: Vec<(Cell, Hand)> = Vec::new();
    let mut found = 0;
    for step in rectangles(puzzle, placed, &config) {
        found += 1;
        let context = || format!("{step:?}\non {placed:?}\nof\n{puzzle}");
        if let Err(error) = verify_step(puzzle, placed, &step, &config) {
            panic!("the reader refuses a rectangle: {error}\n{}", context());
        }
        assert!(!step.actions.is_empty(), "{}", context());
        for action in &step.actions {
            let (cell, hand) = (action.cell(), action.hand());
            assert_eq!(placed.get(cell), None, "{}", context());
            if !forced.contains(&(cell, hand)) {
                let mut refuted = placed.clone();
                refuted.set(cell, Some(other(hand)));
                let count = exact.count(&board(puzzle, &refuted), 1);
                assert_eq!(count, 0, "{}", context());
                forced.push((cell, hand));
            }
        }
        let Reason::Rectangle { line, sides, .. } = &step.reason else {
            panic!("another reason\n{}", context());
        };
        seen.agreed += usize::from(is_agreed(puzzle, placed, *line, &step));
        for side in sides {
            seen.links[match side.why {
                Link::Sign { .. } => 0,
                Link::EqualPair { .. } => 1,
                Link::Count { .. } => 2,
                Link::List { .. } => 3,
            }] += 1;
        }
    }
    seen.boards += 1;
    seen.with_one += usize::from(found > 0);
    seen.rectangles += found;
}

/// Checks every board on the way of the solver from the board of `puzzle`.
/// Its steps stay within the solutions as well.
fn walk(puzzle: &Puzzle, seen: &mut Seen) {
    let solver = LogicSolver::default();
    let mut placed = puzzle.givens().clone();
    loop {
        check(puzzle, &placed, seen);
        let Some(step) = solver.next_step(puzzle, &placed).unwrap() else {
            return;
        };
        seen.steps += usize::from(step.technique == Technique::Rectangle);
        for action in &step.actions {
            placed.set(action.cell(), Some(action.hand()));
        }
    }
}

/// Walks through puzzles of the generator: for every size of `sizes`, that
/// many of each style.
fn walk_through_puzzles(sizes: &[(u8, u64)]) -> Seen {
    let mut seen = Seen::default();
    for &(size, puzzles) in sizes {
        for (number, style) in (0..).zip(Style::ALL) {
            for seed in 0..puzzles {
                let (puzzle, _) = styled_puzzle(4_000_000 * number + seed, size, style);
                walk(&puzzle, &mut seen);
            }
        }
    }
    seen
}

/// Walks through puzzles of the generator from boards on which a player has
/// already filled one to three cells with the hands of the solution: for every
/// size of `sizes`, that many puzzles of each style, and `boards` boards of
/// each.
fn walk_after_entries(sizes: &[(u8, u64)], boards: usize) -> Seen {
    let mut rng = Lcg::new(32);
    let mut seen = Seen::default();
    for &(size, puzzles) in sizes {
        for (number, style) in (0..).zip(Style::ALL) {
            for seed in 0..puzzles {
                let (puzzle, solution) = styled_puzzle(4_000_000 * number + seed, size, style);
                for _ in 0..boards {
                    let mut placed = puzzle.givens().clone();
                    for _ in 0..1 + rng.below(3) {
                        let cell = Cell::from_index(rng.below(Cell::count(size)), size);
                        placed.set(cell, Some(solution.get(cell)));
                    }
                    walk(&board(&puzzle, &placed), &mut seen);
                }
            }
        }
    }
    seen
}

/// Walks from boards with a small part of the clues of a full board: for
/// every size of `sizes`, that many.
fn walk_from_open_boards(sizes: &[(u8, usize)]) -> Seen {
    let mut rng = Lcg::new(31);
    let mut seen = Seen::default();
    for &(size, boards) in sizes {
        for _ in 0..boards {
            let solution = full_board(&mut rng, size);
            let (givens, signs) = (rng.below(20), rng.below(40));
            let puzzle = cut(&mut rng, &solution, givens, signs);
            seen.open += usize::from(ExactSolver::new().count(&puzzle, 2) == 2);
            walk(&puzzle, &mut seen);
        }
    }
    seen
}

#[test]
fn every_rectangle_on_the_way_through_a_puzzle_agrees_with_its_solution() {
    let seen = walk_through_puzzles(&[(4, 20), (6, 10), (8, 1), (10, 1)]);
    assert!(seen.steps > 10 && seen.rectangles > 100, "{seen:?}");
    assert!(seen.links.iter().all(|&count| count > 0), "{seen:?}");
}

#[test]
fn every_rectangle_after_entries_of_a_player_agrees_with_the_solution() {
    let seen = walk_after_entries(&[(4, 5), (6, 4), (8, 3)], 2);
    assert!(seen.steps > 0 && seen.agreed > 10, "{seen:?}");
}

#[test]
fn every_rectangle_agrees_with_all_solutions_of_a_board() {
    let seen = walk_from_open_boards(&[(4, 60), (6, 30), (8, 5), (10, 1), (12, 1)]);
    assert!(seen.open > 60, "{seen:?}");
    assert!(seen.rectangles > 500, "{seen:?}");
    assert!(seen.links.iter().all(|&count| count > 50), "{seen:?}");
}

#[test]
#[ignore = "checks every rectangle on the way from some thousand boards; run it in release mode"]
fn every_rectangle_agrees_with_all_solutions_on_many_boards() {
    let sizes = [(4, 200), (6, 200), (8, 60), (10, 20), (12, 10)];
    let seen = walk_through_puzzles(&sizes);
    println!("on the way through puzzles: {seen:?}");
    assert!(seen.boards > 20_000 && seen.steps > 200, "{seen:?}");
    let sizes = [(4, 50), (6, 50), (8, 25), (10, 4), (12, 2)];
    let seen = walk_after_entries(&sizes, 4);
    println!("after entries of a player: {seen:?}");
    assert!(seen.steps > 100 && seen.agreed > 100, "{seen:?}");
    let sizes = [(4, 1_500), (6, 1_000), (8, 250), (10, 50), (12, 20)];
    let seen = walk_from_open_boards(&sizes);
    println!("on the way from open boards: {seen:?}");
    assert!(seen.open > 1_500 && seen.rectangles > 30_000, "{seen:?}");
}

/// The rectangles on the board that `text` draws, by the line of the step.
fn lines(text: &str) -> Vec<Line> {
    let puzzle: Puzzle = text.parse().expect("the text draws a board");
    let config = LogicConfig::default();
    let steps = rectangles(&puzzle, puzzle.givens(), &config);
    let line = |step: Step| match step.reason {
        Reason::Rectangle { line, .. } => line,
        reason => panic!("another reason: {reason:?}"),
    };
    steps.map(line).collect()
}

#[test]
fn a_line_without_a_way_says_nothing_about_two_cells() {
    // The last column has one way, P P R R, so its first two cells are the
    // same. With the two signs `x` beside them that settles the first row.
    let whole = "
        +---------+
        | . R . . |
        |     x   |
        | P R .x. |
        |         |
        | . . . R |
        |       = |
        | . . . R |
        +---------+";
    assert!(lines(whole).contains(&Line::Row(0)));
    // With an `x` between the two rocks the column has no way. No list of it
    // is a link then, and no other kind joins the two cells.
    let broken = "
        +---------+
        | . R . . |
        |     x   |
        | P R .x. |
        |         |
        | . . . R |
        |       x |
        | . . . R |
        +---------+";
    let found = lines(broken);
    assert!(!found.contains(&Line::Row(0)), "{found:?}");
    assert!(!found.contains(&Line::Col(3)), "{found:?}");
}
