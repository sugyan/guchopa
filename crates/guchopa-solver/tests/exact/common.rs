//! Helpers shared by the tests: a small random number generator, a solver
//! by brute force and random puzzles to compare the solvers on.

use guchopa_core::{
    Cell, Edge, Grid, Hand, Hands, Puzzle, Rules, Sign, Signs, Solution, violations,
};

/// A linear congruential generator. It is good enough to scatter clues and
/// gives the same numbers on every platform.
pub struct Lcg(u64);

impl Lcg {
    pub fn new(seed: u64) -> Lcg {
        Lcg(seed)
    }

    /// A number below `bound`, which must not be zero.
    pub fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }

    /// `true` in `percent` of a hundred calls.
    pub fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

/// The puzzle without any clue.
pub fn empty(rules: Rules, n: u8) -> Puzzle {
    Puzzle::new(rules, Grid::new(n), Signs::new(n)).unwrap()
}

/// Finds up to `limit` solutions of `puzzle` by brute force.
///
/// The search knows nothing about the game: it fills the empty cells in
/// row-major order and asks `violations` whether a rule is broken so far.
/// `first` chooses, for every cell, which of the hands in play is tried
/// first; the others follow in ascending order, starting over after the
/// highest.
pub fn brute_force_with(
    puzzle: &Puzzle,
    limit: usize,
    mut first: impl FnMut(usize) -> usize,
) -> Vec<Grid> {
    let mut cells = puzzle.givens().clone();
    let empty: Vec<Cell> = cells
        .iter()
        .filter(|(_, hand)| hand.is_none())
        .map(|(cell, _)| cell)
        .collect();
    let mut found = Vec::new();
    // The givens alone may already break a rule.
    if limit > 0 && violations(puzzle, &cells).is_empty() {
        fill(puzzle, &mut cells, &empty, &mut found, limit, &mut first);
    }
    found
}

/// Finds up to `limit` solutions of `puzzle` by brute force, with the hands
/// tried in ascending order.
pub fn brute_force(puzzle: &Puzzle, limit: usize) -> Vec<Grid> {
    brute_force_with(puzzle, limit, |_| 0)
}

fn fill(
    puzzle: &Puzzle,
    cells: &mut Grid,
    empty: &[Cell],
    found: &mut Vec<Grid>,
    limit: usize,
    first: &mut impl FnMut(usize) -> usize,
) {
    let Some((&cell, rest)) = empty.split_first() else {
        found.push(cells.clone());
        return;
    };
    let hands: Vec<Hand> = puzzle.rules().hands.iter().collect();
    let start = first(hands.len());
    for turn in 0..hands.len() {
        if found.len() == limit {
            break;
        }
        cells.set(cell, Some(hands[(start + turn) % hands.len()]));
        // A rule that is broken among the filled cells stays broken.
        if violations(puzzle, cells).is_empty() {
            fill(puzzle, cells, rest, found, limit, first);
        }
    }
    cells.set(cell, None);
}

/// A full board that keeps the rules, found by the brute force with random
/// choices.
pub fn random_solution(rng: &mut Lcg, rules: Rules, n: u8) -> Solution {
    let boards = brute_force_with(&empty(rules, n), 1, |hands| rng.below(hands));
    Solution::new(rules, &boards[0]).unwrap()
}

/// How a random puzzle is cut out of a full board.
#[derive(Debug, Clone, Copy)]
pub struct Recipe {
    /// The share of the cells that stay givens, in percent.
    pub givens: usize,
    /// The share of the edges that keep their sign, in percent.
    pub signs: usize,
    /// The share of the kept signs between different hands that are weakened
    /// to `Sign::Differ`, in percent. This only matters with three hands,
    /// where the exact sign of such an edge names the winner.
    pub weakened: usize,
    /// Whether one of the remaining clues is replaced by a false one.
    pub spoiled: bool,
}

/// A random puzzle: a random full board from which the recipe keeps some of
/// the hands and some of the exact signs.
///
/// Without a spoiled clue the puzzle has at least one solution. A spoiled
/// clue usually leaves it without any.
pub fn random_puzzle(rng: &mut Lcg, rules: Rules, n: u8, recipe: Recipe) -> Puzzle {
    let solution = random_solution(rng, rules, n);
    cut(rng, &solution, recipe)
}

/// The puzzle that the recipe cuts out of `solution`.
pub fn cut(rng: &mut Lcg, solution: &Solution, recipe: Recipe) -> Puzzle {
    let n = solution.size();
    let mut puzzle = Puzzle::from_solution(solution);
    for cell in Cell::all(n) {
        if !rng.chance(recipe.givens) {
            puzzle.remove_given(cell);
        }
    }
    for edge in Edge::all(n) {
        if !rng.chance(recipe.signs) {
            puzzle.remove_sign(edge);
        } else if solution.sign(edge) != Sign::Same && rng.chance(recipe.weakened) {
            puzzle.set_sign(edge, Some(Sign::Differ)).unwrap();
        }
    }
    if recipe.spoiled {
        spoil(rng, &mut puzzle);
    }
    puzzle
}

/// Replaces one clue of `puzzle` by another clue of the same kind, chosen at
/// random. A puzzle without clues stays as it is.
fn spoil(rng: &mut Lcg, puzzle: &mut Puzzle) {
    let hands = puzzle.rules().hands;
    let givens: Vec<(Cell, Hand)> = puzzle.givens().filled().collect();
    let signs: Vec<(Edge, Sign)> = puzzle.signs().placed().collect();
    let clues = givens.len() + signs.len();
    if clues == 0 {
        return;
    }
    let pick = rng.below(clues);
    if let Some(&(cell, hand)) = givens.get(pick) {
        let others: Vec<Hand> = hands.iter().filter(|&other| other != hand).collect();
        let other = others[rng.below(others.len())];
        puzzle.set_given(cell, Some(other)).unwrap();
    } else {
        let (edge, sign) = signs[pick - givens.len()];
        let others: Vec<Sign> = Sign::ALL
            .into_iter()
            .filter(|&other| other != sign && other.valid_for(hands))
            .collect();
        let other = others[rng.below(others.len())];
        puzzle.set_sign(edge, Some(other)).unwrap();
    }
}

/// The hands of a full board as one letter per cell, in row-major order.
pub fn letters(cells: impl IntoIterator<Item = Hand>) -> String {
    cells.into_iter().map(Hand::letter).collect()
}

/// The boards as sorted strings of letters, so that two lists of boards can
/// be compared as sets.
pub fn sorted_grids(grids: &[Grid]) -> Vec<String> {
    let mut all: Vec<String> = grids
        .iter()
        .map(|grid| letters(grid.iter().map(|(_, hand)| hand.expect("a full board"))))
        .collect();
    all.sort();
    all
}

/// The solutions as sorted strings of letters.
pub fn sorted_solutions(solutions: &[Solution]) -> Vec<String> {
    let mut all: Vec<String> = solutions
        .iter()
        .map(|solution| letters(solution.iter().map(|(_, hand)| hand)))
        .collect();
    all.sort();
    all
}

/// The full board with the given rows, one letter per cell.
pub fn solution(rules: Rules, rows: &[&str]) -> Solution {
    let n = u8::try_from(rows.len()).unwrap();
    let mut grid = Grid::new(n);
    for (cell, letter) in Cell::all(n).zip(rows.concat().chars()) {
        grid.set(cell, Hand::from_letter(letter));
    }
    Solution::new(rules, &grid).unwrap()
}

/// Every game with every board size that it allows.
pub fn all_sizes() -> impl Iterator<Item = (Rules, u8)> {
    Hands::ALL
        .into_iter()
        .map(|hands| Rules { hands })
        .flat_map(|rules| rules.sizes().iter().map(move |&n| (rules, n)))
}
