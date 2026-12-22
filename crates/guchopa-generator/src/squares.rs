//! Frequency squares, from which the boards of the three-hand game are
//! drawn at 9x9.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;
use std::sync::OnceLock;

use guchopa_core::{Cell, Grid, Hands, Rules, Solution};
use rand_core::Rng;

use crate::chain::holds_three;
use crate::rng::{Draw, below_wide};

/// The rules of the game whose boards are among the squares.
const THREE: Rules = Rules {
    hands: Hands::Three,
};

/// The largest number of rows of a square.
const LARGEST: usize = 9;

/// The squares of 6x6 and those of 9x9. They are counted when they are
/// asked for first and kept until the process ends.
static SQUARES: [OnceLock<FrequencySquares>; 2] = [const { OnceLock::new() }; 2];

/// The *frequency squares* of one size: the squares that hold rock, paper
/// and scissors equally often in every row and in every column.
///
/// A full board of the three-hand game is a frequency square in which no
/// line holds three equal hands in a row. Without that rule, which is about
/// neighbours, the squares can be counted: how a square can go on depends
/// only on how often every column holds every hand so far, and not on which
/// column that is. So a *case*, which is what the columns hold in ascending
/// order, stands for many beginnings of a square. There are 5,022 cases at
/// 9x9 after one row or more, and the squares that go on from a case are
/// counted from those that go on from the cases after it.
///
/// # Every square has the same chance
///
/// [`draw`](FrequencySquares::draw) fills the rows from the top. When `s`
/// squares begin with the rows so far and `t` of them have a certain row
/// next, it takes this row with the probability `t / s`. In the product of
/// these fractions over the rows of a square, every `t` is the `s` of the
/// next row and cancels, the first `s` is the number of all squares and the
/// last `t` is one. So every square comes up with the probability
/// `1 / count`, and so does every board among them.
///
/// `draw` gives `None` for a square that is no board. Whoever draws until a
/// board comes gets every board with the same probability, because every
/// attempt gives each of them with the same probability, and a square is
/// either returned as it is or thrown away as a whole. This is how
/// [`sample_solution`](crate::sample_solution) draws the boards of 9x9.
///
/// This is a proof and not a measurement, for random numbers that are
/// independent and uniform. It rests on four things: that the squares are
/// counted right, that a row is taken with the probability that the counts
/// give, that a number below a bound is drawn without a bias, and that no
/// part of a square that was thrown away is used again.
///
/// # The rows of a case
///
/// The columns that hold the same are a *group*, and the groups are in
/// ascending order of how many rocks their columns hold, then of how many
/// papers. Rows that give every hand to the same number of columns of every
/// group lead to the same case, so they form one *choice*, which is
/// described by these numbers. The choices of a case are in lexicographic
/// order of the number of rocks and the number of papers for the first
/// group, then of those for the second group, and so on.
///
/// The squares that go on from a case with a choice are the rows of the
/// choice times the squares that go on from the case after it. A choice is
/// taken with the probability that these numbers give. Then the columns are
/// shuffled within each group and take the hands of the choice, which gives
/// every row of the choice the same chance.
///
/// Before the first row all columns are alike, so there is one choice.
///
/// # The random numbers
///
/// `draw` takes the numbers of a row before those of the next, and none
/// after the first row with which a line holds three equal hands:
///
/// 1. For every row but the first, a number below the number of squares
///    that go on from the case. The numbers from zero on belong to the
///    choices in their order, to each as many as squares go on with it, and
///    the choice to which the number belongs is taken.
///
///    A number below a bound of less than 2^32 is a call of
///    [`Draw::below`]. A larger bound `b` takes two: `below(h)`, where `h`
///    is `b / 2^31` rounded up, gives the upper part and `below(2^31)` the
///    lower part of a number below `h * 2^31`, and both are drawn again
///    until the number is below `b`.
/// 2. For every group in its order, [`Draw::shuffle`] on its columns, which
///    are in ascending order before. The columns then take the hands of the
///    choice from the first on: the rocks, the papers and the scissors.
///
/// These draws and the order of the choices are part of what a seed means
/// wherever a board of 9x9 is drawn.
///
/// ```
/// use guchopa_generator::{FrequencySquares, GameRng};
///
/// let squares = FrequencySquares::get(9).expect("squares of this size are counted");
/// assert_eq!(squares.count(), 1_033_025_737_762_847_539_200);
/// // About one square in 71 is a board.
/// let mut rng = GameRng::new(1);
/// let boards = (0..1_000).filter_map(|_| squares.draw(&mut rng));
/// assert!((5..30).contains(&boards.count()));
/// ```
pub struct FrequencySquares {
    size: u8,
    count: u128,
    /// The hands of the one choice for the first row, as in `hands`.
    first: u32,
    /// For every case after one row or more: where its choices are in the
    /// two lists that follow. A case is what the columns hold, six bits for
    /// each and the first column in the highest.
    cases: BTreeMap<u64, Range<u32>>,
    /// For every choice: how many squares go on from the case with this
    /// choice or with one before it.
    up_to: Vec<u64>,
    /// For every choice: the hands of the columns in their order, two bits
    /// for each and the first column in the lowest.
    hands: Vec<u32>,
}

/// What a column holds: how many rocks, papers and scissors, two bits for
/// each and the rocks in the highest. After a given number of rows this is
/// in the order of the rocks and then of the papers.
type Held = u8;

/// One hand more in a column.
const fn one(hand: usize) -> Held {
    1 << (4 - 2 * hand)
}

/// The case in which the columns hold `columns`, given in ascending order.
fn case(columns: impl Iterator<Item = Held>) -> u64 {
    columns.fold(0, |case, held| case << 6 | u64::from(held))
}

/// The hand of the column number `place` in the hands of a choice.
fn hand(hands: u32, place: usize) -> usize {
    (hands >> (2 * place) & 3) as usize
}

impl FrequencySquares {
    /// The squares of size `size`, or `None` when the size is neither 6
    /// nor 9.
    ///
    /// The squares are counted on the first call for a size, and the counts
    /// are shared for the rest of the process. At 9x9 they take about
    /// 4.6 MB. The squares of 12x12, the largest boards of the three-hand
    /// game, are not counted: nearly every one of them would be thrown
    /// away.
    pub fn get(size: u8) -> Option<&'static FrequencySquares> {
        let slot = match size {
            6 => 0,
            9 => 1,
            _ => return None,
        };
        Some(SQUARES[slot].get_or_init(|| FrequencySquares::new(size)))
    }

    /// Counts the squares of size `size`, a multiple of three up to
    /// [`LARGEST`].
    fn new(size: u8) -> FrequencySquares {
        let empty = vec![0; usize::from(size)];
        // All columns are alike, so there is one choice.
        let (first, rows) = choices(&empty, size / 3)[0];
        let mut squares = FrequencySquares {
            size,
            count: 0,
            first,
            cases: BTreeMap::new(),
            up_to: Vec::new(),
            hands: Vec::new(),
        };
        // After one row the numbers fit into 64 bits, and before it the
        // number does not.
        squares.count = u128::from(rows) * u128::from(squares.add(&after(&empty, first)));
        squares.up_to.shrink_to_fit();
        squares.hands.shrink_to_fit();
        squares
    }

    /// Adds the case in which the columns hold `columns` and every case
    /// that can come after it, unless they are known; returns how many
    /// squares go on from the case.
    fn add(&mut self, columns: &[Held]) -> u64 {
        let quota = self.size / 3;
        if columns[0] == quota * (one(0) + one(1) + one(2)) {
            // The first column is full. That is the largest number that a
            // column can hold, so the others are full as well.
            return 1;
        }
        let case = case(columns.iter().copied());
        if let Some(known) = self.cases.get(&case) {
            return self.total(known);
        }
        let mut total = 0;
        let counted: Vec<(u64, u32)> = choices(columns, quota)
            .into_iter()
            .map(|(hands, rows)| {
                total += rows * self.add(&after(columns, hands));
                (total, hands)
            })
            .collect();
        let place = |choices: usize| u32::try_from(choices).expect("fewer than 2^32 choices");
        let start = place(self.hands.len());
        for (up_to, hands) in counted {
            self.up_to.push(up_to);
            self.hands.push(hands);
        }
        self.cases.insert(case, start..place(self.hands.len()));
        total
    }

    /// How many squares go on from the case with the choices `choices`.
    fn total(&self, choices: &Range<u32>) -> u64 {
        self.up_to[choices.end as usize - 1]
    }

    /// The number of rows, which is also the number of columns.
    pub fn size(&self) -> u8 {
        self.size
    }

    /// How many squares there are: 35,599,500 of 6x6 and
    /// 1,033,025,737,762,847,539,200 of 9x9.
    ///
    /// Every square of 6x6 is a board, because a line holds every hand only
    /// twice.
    pub fn count(&self) -> u128 {
        self.count
    }

    /// Draws a square, each with the same probability, and returns it if it
    /// is a full board of the three-hand game; `None` stands for a square
    /// in which some line holds three equal hands in a row.
    ///
    /// The square is given up at the first row with which this is certain.
    /// The rows below would take random numbers and change nothing.
    pub fn draw<R: Rng + ?Sized>(&self, rng: &mut R) -> Option<Solution> {
        let n = usize::from(self.size);
        let mut held = [0; LARGEST];
        let mut order: [usize; LARGEST] = std::array::from_fn(|col| col);
        let order = &mut order[..n];
        // For every row and every hand, the columns that hold it.
        let mut rows = [[0_u16; 3]; LARGEST];
        for row in 0..n {
            order.sort_unstable_by_key(|&col| (held[col], col));
            let hands = if row == 0 {
                self.first
            } else {
                self.choose(rng, case(order.iter().map(|&col| held[col])))
            };
            for group in order.chunk_by_mut(|&col, &next| held[col] == held[next]) {
                rng.shuffle(group);
            }
            for (place, &col) in order.iter().enumerate() {
                let hand = hand(hands, place);
                held[col] += one(hand);
                rows[row][hand] |= 1 << col;
            }
            let three_in_col = |hand: usize| match rows[..=row] {
                [.., first, second, third] => first[hand] & second[hand] & third[hand] != 0,
                _ => false,
            };
            if (0..3).any(|hand| holds_three(rows[row][hand]) || three_in_col(hand)) {
                return None;
            }
        }

        let mut grid = Grid::new(self.size);
        for cell in Cell::all(self.size) {
            let holding = rows[usize::from(cell.row)];
            let mut hands = Hands::Three.into_iter();
            let hand = hands.find(|hand| holding[hand.index()] >> cell.col & 1 == 1);
            grid.set(cell, hand);
        }
        Some(Solution::new(THREE, &grid).expect("every line holds every hand equally often"))
    }

    /// Draws a choice of `case`, each with a probability in proportion to
    /// the squares that go on with it, and returns its hands.
    fn choose<R: Rng + ?Sized>(&self, rng: &mut R, case: u64) -> u32 {
        let choices = &self.cases[&case];
        let number = below_wide(rng, self.total(choices));
        let (start, end) = (choices.start as usize, choices.end as usize);
        let before = self.up_to[start..end].partition_point(|&up_to| up_to <= number);
        self.hands[start + before]
    }
}

/// Writes the size and the number of squares, not the counts.
impl fmt::Debug for FrequencySquares {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FrequencySquares")
            .field("size", &self.size)
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}

/// The choices for the next row when the columns hold `columns`, given in
/// ascending order, and no column may hold a hand more than `quota` times:
/// the hands of the columns, two bits for each and the first column in the
/// lowest, and how many rows belong to the choice.
fn choices(columns: &[Held], quota: u8) -> Vec<(u32, u64)> {
    /// Goes through the groups from the column number `place` on. The
    /// columns before it take `hands`, for which there are `rows` ways, and
    /// `left` of every hand are left.
    fn extend(
        (columns, quota): (&[Held], u8),
        place: usize,
        left: [usize; 3],
        (hands, rows): (u32, u64),
        found: &mut Vec<(u32, u64)>,
    ) {
        let Some(&held) = columns.get(place) else {
            found.push((hands, rows));
            return;
        };
        let alike = columns[place..].iter().take_while(|&&other| other == held);
        let group = alike.count();
        let most: [usize; 3] = std::array::from_fn(|hand| {
            let full = held / one(hand) % 4 == quota;
            if full { 0 } else { left[hand].min(group) }
        });
        for rocks in 0..=most[0] {
            for papers in 0..=most[1].min(group - rocks) {
                let scissors = group - rocks - papers;
                if scissors > most[2] {
                    continue;
                }
                let taken = [rocks, papers, scissors];
                let mut hands = hands;
                let each = (0..3).flat_map(|hand| std::iter::repeat_n(hand, taken[hand as usize]));
                for (place, hand) in (place..).zip(each) {
                    hands |= hand << (2 * place);
                }
                let rows = rows * binomial(group, rocks) * binomial(group - rocks, papers);
                let left = std::array::from_fn(|hand| left[hand] - taken[hand]);
                extend((columns, quota), place + group, left, (hands, rows), found);
            }
        }
    }
    let mut found = Vec::new();
    let left = [usize::from(quota); 3];
    extend((columns, quota), 0, left, (0, 1), &mut found);
    found
}

/// What the columns hold, in ascending order, after they took the hands of
/// a choice.
fn after(columns: &[Held], hands: u32) -> Vec<Held> {
    let mut columns: Vec<Held> = columns
        .iter()
        .enumerate()
        .map(|(place, held)| held + one(hand(hands, place)))
        .collect();
    columns.sort_unstable();
    columns
}

/// In how many ways `k` of `n` things can be chosen.
fn binomial(n: usize, k: usize) -> u64 {
    (0..k as u64).fold(1, |ways, i| ways * (n as u64 - i) / (i + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::GameRng;
    use crate::testing::{Scripted, rows, word};

    /// The columns of a case, in ascending order.
    fn columns(case: u64, size: u8) -> Vec<Held> {
        let column = |place: u8| (case >> (6 * place) & 63) as Held;
        (0..size).rev().map(column).collect()
    }

    /// How often a column holds each hand.
    fn holds(held: Held) -> [u8; 3] {
        [held >> 4, held >> 2 & 3, held & 3]
    }

    /// The number of rows that hold every hand `quota` times and put none
    /// into a column that holds it `quota` times already: the ways to fill
    /// the columns one by one, kept by how many rocks and papers were used.
    fn rows_that_fit(columns: &[Held], quota: u8) -> u64 {
        let mut ways = BTreeMap::from([([0; 3], 1)]);
        for &held in columns {
            let mut next = BTreeMap::new();
            for (used, ways) in ways {
                for hand in 0..3 {
                    if used[hand] < quota && holds(held)[hand] < quota {
                        let mut used: [u8; 3] = used;
                        used[hand] += 1;
                        *next.entry(used).or_insert(0) += ways;
                    }
                }
            }
            ways = next;
        }
        ways.values().sum()
    }

    /// Goes through the whole table of a size and checks that the squares
    /// are counted right.
    ///
    /// The number of squares that go on from a case has to be the sum, over
    /// the rows that fit, of those that go on from the case after the row.
    /// If that holds for every case, all numbers are right, those of the
    /// last row first. The test finds the rows of a choice, the case after
    /// it and the number of the rows that fit in a way of its own.
    fn the_table_is_right(size: u8) {
        let squares = FrequencySquares::get(size).unwrap();
        let quota = size / 3;
        let factorial = |things: usize| (1..=things as u64).product::<u64>();
        // The number of squares that go on when the columns hold `columns`.
        let going_on = |mut columns: Vec<Held>| {
            columns.sort_unstable();
            if columns.iter().all(|&held| holds(held) == [quota; 3]) {
                1
            } else {
                squares.total(&squares.cases[&case(columns.into_iter())])
            }
        };

        let mut listed = 0;
        for (&case, choices) in &squares.cases {
            let columns = columns(case, size);
            assert!(columns.is_sorted());
            let filled: u8 = holds(columns[0]).iter().sum();
            for &held in &columns {
                assert_eq!(holds(held).iter().sum::<u8>(), filled);
            }
            // The choices of the cases are next to each other.
            assert!(choices.end as usize <= squares.hands.len());
            listed += choices.len();

            let (mut before, mut fitting) = (0, 0);
            let mut last = None;
            for choice in choices.start as usize..choices.end as usize {
                let hands: Vec<usize> = (0..columns.len())
                    .map(|place| hand(squares.hands[choice], place))
                    .collect();
                // The number of rocks and of papers for every group, and
                // the number of rows with the same numbers.
                let mut numbers = Vec::new();
                let mut rows = 1;
                let mut place = 0;
                for group in columns.chunk_by(|a, b| a == b) {
                    let taken = &hands[place..place + group.len()];
                    assert!(taken.is_sorted(), "rocks, papers, scissors");
                    let [rocks, papers, scissors] =
                        [0, 1, 2].map(|hand| taken.iter().filter(|&&other| other == hand).count());
                    rows *= factorial(group.len())
                        / (factorial(rocks) * factorial(papers) * factorial(scissors));
                    numbers.push((rocks, papers));
                    place += group.len();
                }
                // In ascending order, so that no choice comes twice.
                assert!(last < Some(numbers.clone()));
                last = Some(numbers);
                for hand in 0..3 {
                    let taken = hands.iter().filter(|&&other| other == hand);
                    assert_eq!(taken.count(), usize::from(quota));
                }
                let mut after = columns.clone();
                for (held, &hand) in after.iter_mut().zip(&hands) {
                    assert!(holds(*held)[hand] < quota);
                    *held += [16, 4, 1][hand];
                }
                assert_eq!(squares.up_to[choice] - before, rows * going_on(after));
                before = squares.up_to[choice];
                fitting += rows;
            }
            assert_eq!(fitting, rows_that_fit(&columns, quota));
        }
        assert_eq!(listed, squares.hands.len());
        assert_eq!(listed, squares.up_to.len());

        // Every first row leads to the same case.
        let third = |held: Held| std::iter::repeat_n(held, usize::from(quota));
        let first = [1, 4, 16].into_iter().flat_map(third).collect();
        let rows = rows_that_fit(&vec![0; usize::from(size)], quota);
        assert_eq!(
            squares.count(),
            u128::from(rows) * u128::from(going_on(first))
        );
    }

    #[test]
    fn the_squares_of_size_6_are_counted_right() {
        the_table_is_right(6);
        // Every square of this size is a board, and `guchopa-solver` counts
        // as many boards by another method.
        assert_eq!(FrequencySquares::get(6).unwrap().count(), 35_599_500);
    }

    #[test]
    fn the_squares_of_size_9_are_counted_right() {
        the_table_is_right(9);
        let count = FrequencySquares::get(9).unwrap().count();
        assert_eq!(count, 1_033_025_737_762_847_539_200);
    }

    #[test]
    fn the_tables_have_a_known_size() {
        for (size, cases, choices) in [(6, 62, 403), (9, 5_022, 373_955)] {
            let squares = FrequencySquares::get(size).unwrap();
            assert_eq!((squares.size(), squares.cases.len()), (size, cases));
            assert_eq!(squares.hands.len(), choices);
            assert_eq!(squares.up_to.len(), choices);
        }
    }

    #[test]
    fn the_squares_of_a_size_are_counted_once_and_always_alike() {
        for size in [6, 9] {
            let [first, second] = [(); 2].map(|()| FrequencySquares::get(size).unwrap());
            assert!(std::ptr::eq(first, second));
        }
        let squares = FrequencySquares::get(6).unwrap();
        let again = FrequencySquares::new(6);
        assert_eq!((again.count, again.first), (squares.count, squares.first));
        assert_eq!(again.cases, squares.cases);
        assert_eq!(again.up_to, squares.up_to);
        assert_eq!(again.hands, squares.hands);
    }

    #[test]
    fn other_sizes_are_not_counted() {
        for size in (0..=u8::MAX).filter(|size| ![6, 9].contains(size)) {
            assert!(FrequencySquares::get(size).is_none(), "{size}");
        }
    }

    #[test]
    fn the_debug_form_does_not_list_the_counts() {
        assert_eq!(
            format!("{:?}", FrequencySquares::get(6).unwrap()),
            "FrequencySquares { size: 6, count: 35599500, .. }"
        );
    }

    #[test]
    fn a_number_picks_the_choice_that_it_belongs_to() {
        // After the first row, 395,550 squares of 6x6 go on. The first
        // choice repeats the row, and 318 boards have two equal first rows,
        // as the tests of `sample.rs` count them. The next choice keeps
        // the scissors where they are and mixes the rocks and the papers.
        let squares = FrequencySquares::get(6).unwrap();
        let after_one = case([1, 1, 4, 4, 16, 16].into_iter());
        let picked = |number: u32| -> String {
            let mut rng = Scripted::new([word(number, 395_550)]);
            let hands = squares.choose(&mut rng, after_one);
            assert_eq!(rng.taken(), 1);
            (0..6)
                .map(|place| ['R', 'P', 'S'][hand(hands, place)])
                .collect()
        };
        assert_eq!([0, 317].map(picked), ["SSPPRR", "SSPPRR"]);
        assert_eq!(picked(318), "SSRPRP");
        assert_eq!(picked(395_549), "RRPPSS");
    }

    #[test]
    fn the_random_numbers_are_taken_as_documented() {
        // `word(value, bound)` makes `below` return the value, and the
        // number 1 makes it return zero for every bound.
        let keep = |columns: u32| word(columns - 1, columns);
        let mut rng = Scripted::new([
            // The first row: six columns that change no places.
            keep(6),
            keep(5),
            keep(4),
            keep(3),
            keep(2),
            // Scissors, paper and rock are the groups now, in this order.
            // The number belongs to the second choice, SS RP RP. The
            // columns 2 and 3 of the papers change places.
            word(318, 395_550),
            keep(2),
            1,
            keep(2),
            // The columns hold RR, RP, PP, RP, SS and SS, and the groups
            // are 4 5, 2, 1 3 and 0. The first choice is PP S RR S.
            1,
            keep(2),
            keep(2),
            // The groups are 4 5, 2, 0 and 1 3, and the first choice is
            // RP R S PS.
            1,
            keep(2),
            keep(2),
            // Every column is a group. Two squares are left: the columns 4,
            // 2 and 3 take P R S or R S P.
            word(1, 2),
            // The last row is what is left, one square. The groups are the
            // columns 1 3, 0 4 and 2 5, which lack the same hand, and the
            // order within them makes no difference.
            1,
            1,
            1,
            1,
        ]);
        let board = FrequencySquares::get(6).unwrap().draw(&mut rng).unwrap();
        assert_eq!(
            rows(&board),
            ["RRPPSS", "RPPRSS", "SRSRPP", "SPRSRP", "PSSPRR", "PSRSPR"]
        );
        assert_eq!(rng.taken(), 20);
    }

    #[test]
    fn a_square_is_given_up_at_the_first_row_that_is_no_line() {
        // Columns that change no places give RRRPPPSSS.
        let mut rng = Scripted::new([9, 8, 7, 6, 5, 4, 3, 2].map(|n| word(n - 1, n)));
        assert_eq!(FrequencySquares::get(9).unwrap().draw(&mut rng), None);
        assert_eq!(rng.taken(), 8);
    }

    #[test]
    fn every_square_of_size_6_is_a_board() {
        let squares = FrequencySquares::get(6).unwrap();
        let mut rng = GameRng::new(6);
        for _ in 0..1_000 {
            assert!(squares.draw(&mut rng).is_some());
        }
    }
}
