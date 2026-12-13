//! The comfort condition against its definition.
//!
//! `LogicSolver::comfortable` looks for the instance of a walk from
//! either end of the board and stops as soon as it knows enough. The
//! definition is written out plainly here: on every board of a walk the
//! complete list of the instances, the set of cells of each of them, the
//! comparison of these sets, and the first or the last instance applied.
//! The list comes from `LogicSolver::instances` and, for a part of the
//! puzzles, from `verify::instances`, which writes the instances down by
//! the definition of each technique without the code of the solver; the
//! two lists then have to be equal on every board of both walks.
//!
//! The puzzles are those of the generator in every style under the two
//! lowest caps, each of them again without one of its clues, which is
//! what the removal asks about, puzzles that are minimal for their one
//! solution alone, and full boards with a random part of their clues.

use std::collections::BTreeSet;

use guchopa_core::{Cell, Grid, Puzzle};
use guchopa_generator::{GameRng, Style, reduce_within, sample_solution};
use guchopa_solver::logic::verify::instances;
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, Step};

use crate::common::{Lcg, TWO, cut, styled_puzzle};

/// Where the instances of a board come from: the puzzle, the placed cells
/// and the configuration of the solver give the list.
type Listing = fn(&Puzzle, &Grid, &LogicConfig) -> Vec<Step>;

/// The instances as the solver lists them.
fn scanned(puzzle: &Puzzle, placed: &Grid, config: &LogicConfig) -> Vec<Step> {
    let solver = LogicSolver::new(*config);
    solver.instances(puzzle, placed).expect("two hands")
}

/// The instances as the definition of each technique gives them, which
/// have to be those of the solver.
fn defined(puzzle: &Puzzle, placed: &Grid, config: &LogicConfig) -> Vec<Step> {
    let found = instances(puzzle, placed, config);
    assert_eq!(
        scanned(puzzle, placed, config),
        found,
        "{puzzle}\n{placed:?}"
    );
    found
}

/// The default configuration with a cap on the tier.
fn capped(max_tier: Difficulty) -> LogicConfig {
    LogicConfig {
        max_tier,
        ..LogicConfig::default()
    }
}

/// The set of cells that an instance fills.
fn cells(instance: &Step) -> BTreeSet<Cell> {
    instance
        .actions
        .iter()
        .map(|action| action.cell())
        .collect()
}

/// The number of empty cells of a board.
fn empty(placed: &Grid) -> usize {
    Cell::all(placed.size()).count() - placed.count()
}

/// The number of cells that at least one of the instances fills.
fn width(found: &[Step]) -> usize {
    let union: BTreeSet<Cell> = found.iter().flat_map(cells).collect();
    union.len()
}

/// Whether a board with these instances leaves one place to look: it has
/// two or more empty cells and every instance fills the same set of
/// cells.
fn is_bottleneck(placed: &Grid, found: &[Step]) -> bool {
    empty(placed) >= 2
        && found
            .iter()
            .all(|instance| cells(instance) == cells(&found[0]))
}

/// Follows the walk that applies the instance of `pick` on every board,
/// from the givens of the puzzle on. Returns the number of boards on the
/// way when the walk fills the board, and otherwise the board that has no
/// instance or is a bottleneck.
fn walk(
    puzzle: &Puzzle,
    config: &LogicConfig,
    listing: Listing,
    pick: fn(&[Step]) -> &Step,
) -> Result<usize, Grid> {
    let mut placed = puzzle.givens().clone();
    let mut boards = 0;
    loop {
        if placed.is_full() {
            return Ok(boards);
        }
        let found = listing(puzzle, &placed, config);
        if found.is_empty() || is_bottleneck(&placed, &found) {
            return Err(placed);
        }
        boards += 1;
        for action in &pick(&found).actions {
            assert_eq!(placed.get(action.cell()), None, "{action:?}");
            placed.set(action.cell(), Some(action.hand()));
        }
    }
}

fn first(found: &[Step]) -> &Step {
    &found[0]
}

fn last(found: &[Step]) -> &Step {
    &found[found.len() - 1]
}

/// The three parts of the definition, each on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Parts {
    /// The instances of the givens fill three cells, or every empty cell.
    wide: bool,
    /// The walk of the first instance fills the board.
    first: bool,
    /// The walk of the last instance fills the board.
    last: bool,
}

impl Parts {
    fn of(puzzle: &Puzzle, config: &LogicConfig, listing: Listing) -> Parts {
        let givens = puzzle.givens();
        let open = width(&listing(puzzle, givens, config));
        Parts {
            wide: open >= empty(givens).min(3),
            first: walk(puzzle, config, listing, first).is_ok(),
            last: walk(puzzle, config, listing, last).is_ok(),
        }
    }

    fn all(self) -> bool {
        self.wide && self.first && self.last
    }

    /// The place of these parts among the eight combinations.
    fn index(self) -> usize {
        usize::from(self.wide) << 2 | usize::from(self.first) << 1 | usize::from(self.last)
    }
}

/// How often each combination of the parts was seen under the caps easy
/// and medium, by [`Parts::index`].
type Tally = [usize; 8];

/// Holds the answer of the solver to the definition for `puzzle` under
/// every cap that has other techniques of a single line.
fn compare(puzzle: &Puzzle, listing: Listing, tally: &mut Tally) {
    let caps = [
        Difficulty::Easy,
        Difficulty::Medium,
        Difficulty::Hard,
        Difficulty::Master,
    ];
    for max_tier in caps {
        let config = capped(max_tier);
        let solver = LogicSolver::new(config);
        let parts = Parts::of(puzzle, &config, listing);
        let context = format!("{max_tier}, {parts:?}:\n{puzzle}");
        assert_eq!(solver.comfortable(puzzle), Ok(parts.all()), "{context}");
        if parts.first {
            // The walk of the first instance is the path of the solver,
            // and every puzzle here has a solution, so the path ends on
            // it.
            assert_eq!(solver.solvable(puzzle), Ok(true), "{context}");
        }
        if max_tier <= Difficulty::Medium {
            tally[parts.index()] += 1;
        }
    }
}

/// The puzzles that `puzzle` becomes without one of its clues.
fn with_a_clue_less(puzzle: &Puzzle) -> Vec<Puzzle> {
    let mut found = Vec::new();
    for (cell, _) in puzzle.givens().filled() {
        let mut fewer = puzzle.clone();
        fewer.remove_given(cell);
        found.push(fewer);
    }
    for (edge, _) in puzzle.signs().placed() {
        let mut fewer = puzzle.clone();
        fewer.remove_sign(edge);
        found.push(fewer);
    }
    found
}

/// Compares the answers for the puzzles of `seeds` seeds of every style
/// at the size `n`: the lists of the solver for all of them, and the
/// lists of the definition as well for the puzzles of the first
/// `careful` seeds.
fn compare_generated(n: u8, seeds: u64, careful: u64, tally: &mut Tally) {
    for (number, style) in (0..).zip(Style::ALL) {
        for seed in 0..seeds {
            let listing: Listing = if seed < careful { defined } else { scanned };
            let seed = 1_000_000 * number + seed;
            for cap in [Difficulty::Easy, Difficulty::Medium] {
                let mut rng = GameRng::new(seed);
                let solution = sample_solution(&mut rng, TWO, n).expect("a sampled size");
                let puzzle = reduce_within(&mut rng, &solution, style, cap).expect("two hands");
                compare(&puzzle, listing, tally);
                for fewer in with_a_clue_less(&puzzle) {
                    compare(&fewer, listing, tally);
                }
            }
            let (minimal, solution) = styled_puzzle(seed, n, style);
            compare(&minimal, listing, tally);
            let mut rng = Lcg::new(seed);
            for _ in 0..3 {
                let givens = 15 + rng.below(40);
                let signs = rng.below(35);
                compare(&cut(&mut rng, &solution, givens, signs), listing, tally);
            }
        }
    }
}

/// Checks that the puzzles of a test were of every kind that the
/// definition tells apart: comfortable ones, and ones that fail in each
/// single part and in several.
fn assert_every_kind(tally: &Tally) {
    assert!(tally.iter().all(|&count| count > 0), "{tally:?}");
}

#[test]
fn the_answer_is_the_one_of_the_definition_on_generated_puzzles() {
    let mut tally = [0; 8];
    compare_generated(4, 40, 10, &mut tally);
    compare_generated(6, 8, 1, &mut tally);
    assert_every_kind(&tally);
}

#[test]
#[ignore = "slow: more and larger puzzles of the generator; run in release mode"]
fn the_answer_is_the_one_of_the_definition_on_many_generated_puzzles() {
    let mut tally = [0; 8];
    compare_generated(4, 600, 150, &mut tally);
    compare_generated(6, 200, 20, &mut tally);
    compare_generated(8, 24, 2, &mut tally);
    assert_every_kind(&tally);
}

fn puzzle(text: &str) -> Puzzle {
    text.parse().expect("the text draws a puzzle")
}

/// An instance on one line of text, with rows and columns counted from
/// 1: the technique and the cells with the hands that go into them.
fn told(instance: &Step) -> String {
    let mut text = format!("{}:", instance.technique);
    for action in &instance.actions {
        let cell = action.cell();
        let (row, col) = (usize::from(cell.row) + 1, usize::from(cell.col) + 1);
        text += &format!(" r{row}c{col}={}", action.hand().letter());
    }
    text
}

/// The instances of the board `placed` of `puzzle` for the solver of the
/// lowest tier, from the definition and from the solver, which agree.
fn easy_instances(puzzle: &Puzzle, placed: &Grid) -> Vec<String> {
    let found = defined(puzzle, placed, &capped(Difficulty::Easy));
    found.iter().map(told).collect()
}

/// The parts of the definition for `puzzle` under the lowest cap, by both
/// lists of the instances, after a check that the solver gives the answer
/// that they add up to.
fn easy_parts(puzzle: &Puzzle) -> Parts {
    let config = capped(Difficulty::Easy);
    let parts = Parts::of(puzzle, &config, defined);
    assert_eq!(Parts::of(puzzle, &config, scanned), parts);
    assert_eq!(
        LogicSolver::new(config).comfortable(puzzle),
        Ok(parts.all()),
        "{parts:?}"
    );
    parts
}

#[test]
fn a_comfortable_puzzle() {
    let puzzle = puzzle(
        "
        +---------+
        | . P . . |
        |         |
        | . P . P |
        |         |
        | . . . . |
        |         |
        | . . R . |
        +---------+",
    );
    // The two papers of the second column make a rock below them, the
    // two papers of the second row a rock between them, and both lines
    // hold all their papers: four cells from four instances.
    assert_eq!(
        easy_instances(&puzzle, puzzle.givens()),
        [
            "pair: r3c2=R",
            "sandwich: r2c3=R",
            "quota-full: r2c1=R r2c3=R",
            "quota-full: r3c2=R r4c2=R",
        ]
    );
    let parts = easy_parts(&puzzle);
    assert_eq!(
        parts,
        Parts {
            wide: true,
            first: true,
            last: true
        }
    );
    // Either walk comes through all twelve empty cells; the last one
    // takes whole lines and is shorter.
    let config = capped(Difficulty::Easy);
    assert_eq!(walk(&puzzle, &config, defined, first), Ok(11));
    assert_eq!(walk(&puzzle, &config, defined, last), Ok(7));
}

#[test]
fn a_puzzle_that_fails_on_the_width_of_its_givens_only() {
    let puzzle = puzzle(
        "
        +---------+
        | . . . . |
        |         |
        | . . .=. |
        |         |
        | . . .=. |
        |     =   |
        | . . R=. |
        +---------+",
    );
    // The single rock has a sign to its right and one above it, and no
    // other line holds a hand: two cells, where three are asked for.
    assert_eq!(
        easy_instances(&puzzle, puzzle.givens()),
        ["sign: r4c4=R", "sign: r3c3=R"]
    );
    assert_eq!(
        easy_parts(&puzzle),
        Parts {
            wide: false,
            first: true,
            last: true
        }
    );
}

#[test]
fn a_puzzle_that_fails_on_the_walk_of_the_first_instance_only() {
    let text = |first_row: &str| {
        format!(
            "
            +---------+
            | {first_row} |
            |   =     |
            | . . . . |
            |         |
            | .=. . . |
            |         |
            | . . . . |
            +---------+"
        )
    };
    let puzzle = puzzle(&text(".xP=. ."));
    // Three signs touch the paper: three cells.
    assert_eq!(
        easy_instances(&puzzle, puzzle.givens()),
        ["sign: r1c1=R", "sign: r1c3=P", "sign: r2c2=P"]
    );
    assert_eq!(
        easy_parts(&puzzle),
        Parts {
            wide: true,
            first: false,
            last: true
        }
    );

    // The first walk fills the first row from the left: the sign of the
    // first cell, the sign of the third, then the last cell beside the
    // two papers. After that the sign below the given paper is all that
    // is left to see, with twelve cells empty.
    let config = capped(Difficulty::Easy);
    let stopped = walk(&puzzle, &config, defined, first).unwrap_err();
    let row_filled = self::puzzle(&text("RxP=P R"));
    assert_eq!(&stopped, row_filled.givens());
    assert_eq!(easy_instances(&puzzle, &stopped), ["sign: r2c2=P"]);
    // The board before it had two places: the last cell of the row,
    // which the pair and the full row both give, and the cell below.
    let before = self::puzzle(&text("RxP=P ."));
    assert_eq!(
        easy_instances(&puzzle, before.givens()),
        ["pair: r1c4=R", "sign: r2c2=P", "quota-full: r1c4=R"]
    );

    // The last walk takes the sign below the paper first and gets
    // through.
    assert_eq!(walk(&puzzle, &config, defined, last), Ok(10));
}

#[test]
fn a_puzzle_that_fails_on_the_walk_of_the_last_instance_only() {
    let text = |rows: [&str; 4]| {
        format!(
            "
            +---------+
            | {} |
            |         |
            | {} |
            |       = |
            | {} |
            |         |
            | {} |
            +---------+",
            rows[0], rows[1], rows[2], rows[3]
        )
    };
    let puzzle = puzzle(&text([". . . .", "R . R .", ". . . .", ". . R ."]));
    // The second row and the third column each hold two rocks around an
    // empty cell: a sandwich in each and both lines full, four cells.
    assert_eq!(
        easy_instances(&puzzle, puzzle.givens()),
        [
            "sandwich: r2c2=P",
            "sandwich: r3c3=P",
            "quota-full: r2c2=P r2c4=P",
            "quota-full: r1c3=P r3c3=P",
        ]
    );
    assert_eq!(
        easy_parts(&puzzle),
        Parts {
            wide: true,
            first: true,
            last: false
        }
    );

    // The last walk fills the third column and then the second row.
    // Before the row, the sandwich and the full row are two places,
    // although the cell of the one is a cell of the other.
    let config = capped(Difficulty::Easy);
    let column_filled = self::puzzle(&text([". . P .", "R . R .", ". . P .", ". . R ."]));
    assert_eq!(
        easy_instances(&puzzle, column_filled.givens()),
        ["sandwich: r2c2=P", "quota-full: r2c2=P r2c4=P"]
    );
    // After the row, the sign below its last cell is the only place,
    // with nine cells empty.
    let stopped = walk(&puzzle, &config, defined, last).unwrap_err();
    let row_filled = self::puzzle(&text([". . P .", "R P R P", ". . P .", ". . R ."]));
    assert_eq!(&stopped, row_filled.givens());
    assert_eq!(easy_instances(&puzzle, &stopped), ["sign: r3c4=P"]);

    // The first walk takes the two sandwiches one by one and always has
    // a second place.
    assert_eq!(walk(&puzzle, &config, defined, first), Ok(11));
}

#[test]
fn a_harder_technique_can_be_the_second_place() {
    // The condition speaks of the techniques that the solver may use. A
    // puzzle that opens too narrowly for the lowest tier has more to look
    // at with the techniques of the next one, and is comfortable there.
    let narrow = puzzle(
        "
        +---------+
        | . . . . |
        |         |
        | . . .=. |
        |         |
        | . . .=. |
        |     =   |
        | . . R=. |
        +---------+",
    );
    let easy = LogicSolver::new(capped(Difficulty::Easy));
    let medium = LogicSolver::new(capped(Difficulty::Medium));
    assert_eq!(easy.comfortable(&narrow), Ok(false));
    assert_eq!(medium.comfortable(&narrow), Ok(true));
    let parts = Parts::of(&narrow, &capped(Difficulty::Medium), defined);
    assert!(parts.all());
}

#[test]
fn a_puzzle_beyond_the_techniques_of_a_line_is_not_comfortable() {
    // A puzzle that needs a what-if: the walk of the first instance
    // comes to a board without an instance.
    let solver = LogicSolver::default();
    let mut found = 0;
    for seed in 0..40 {
        let (puzzle, _) = styled_puzzle(seed, 6, Style::SignHeavy);
        let rating = solver.solve_with_difficulty(&puzzle).unwrap().difficulty;
        if rating.is_some_and(|tier| tier >= Difficulty::Expert) {
            found += 1;
            assert_eq!(solver.solvable(&puzzle), Ok(true));
            assert_eq!(solver.comfortable(&puzzle), Ok(false), "{puzzle}");
        }
    }
    assert!(found > 5);
}

#[test]
fn three_hands_are_refused() {
    use guchopa_core::{Hands, Rules, Signs};

    let rules = Rules {
        hands: Hands::Three,
    };
    let puzzle = Puzzle::new(rules, Grid::new(6), Signs::new(6)).unwrap();
    let solver = LogicSolver::default();
    assert!(solver.comfortable(&puzzle).is_err());
    assert!(solver.instances(&puzzle, &Grid::new(6)).is_err());
}
