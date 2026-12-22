//! Full boards of the three-hand game that are drawn exactly uniformly at
//! 9x9, to compare the boards of the chain with.
//!
//! Without the rule about three equal hands in a row, a board only has to
//! hold every hand equally often in every line: it is a *frequency square*.
//! These squares can be counted and drawn exactly. What the rows below a
//! row can still be depends on how often every column holds every hand so
//! far, and not on which column that is. So there are few cases, up to 1,922
//! after some row at 9x9, and the squares below every case are counted from
//! the last row upwards. A row is then drawn with the chances that these
//! counts give, and a square in which some line holds three equal hands in a
//! row is thrown away. Every square comes up equally often, so every board
//! does as well.

use std::collections::BTreeMap;

use guchopa_generator::{Draw, GameRng};

use crate::three_hands::Cells;

/// How often a column holds rock and how often it holds paper.
type Column = (u8, u8);

/// A way to fill the next row: the hands of the columns, which are in the
/// ascending order of what they hold so far.
struct Choice {
    /// How many squares go on with this choice or with one before it.
    up_to: u128,
    hands: Vec<u8>,
}

/// The squares of one size.
pub(crate) struct Squares {
    size: usize,
    /// For every number of rows that are filled: how the squares can go on
    /// from what the columns hold, which is given in ascending order.
    choices: Vec<BTreeMap<Vec<Column>, Vec<Choice>>>,
}

impl Squares {
    /// Counts the squares of size `size`, at most 9: the numbers of a
    /// larger size do not fit.
    pub(crate) fn new(size: usize) -> Squares {
        // What the columns can hold after every number of rows.
        let mut cases = vec![BTreeMap::from([(vec![(0, 0); size], Vec::new())])];
        for filled in 0..size {
            let mut next = BTreeMap::new();
            for (columns, ways) in &mut cases[filled] {
                *ways = next_rows(columns, filled, size / 3);
                for (_, _, after) in ways {
                    next.entry(after.clone()).or_insert_with(Vec::new);
                }
            }
            cases.push(next);
        }
        // How many squares there are below each of these cases.
        let mut below = BTreeMap::from([(vec![(size as u8 / 3, size as u8 / 3); size], 1_u128)]);
        let mut choices = Vec::new();
        for cases in cases[..size].iter().rev() {
            let mut here = BTreeMap::new();
            let mut totals = BTreeMap::new();
            for (columns, ways) in cases {
                let mut total = 0_u128;
                let mut list = Vec::new();
                for (hands, count, after) in ways {
                    // From some cases no square can be completed.
                    if let Some(squares) = below.get(after) {
                        total += count * squares;
                        list.push(Choice {
                            up_to: total,
                            hands: hands.clone(),
                        });
                    }
                }
                if total > 0 {
                    totals.insert(columns.clone(), total);
                    here.insert(columns.clone(), list);
                }
            }
            choices.push(here);
            below = totals;
        }
        choices.reverse();
        Squares { size, choices }
    }

    /// How many squares there are.
    pub(crate) fn count(&self) -> u128 {
        let first = self.choices[0].values().next().expect("the empty square");
        first.last().expect("a square has a first row").up_to
    }

    /// Draws a square; gives up, and returns `None`, at the first row with
    /// which a line holds three equal hands in a row.
    fn attempt(&self, rng: &mut GameRng) -> Option<Cells> {
        let mut cells = Cells::empty(self.size);
        let mut held = vec![(0, 0); self.size];
        for (row, choices) in self.choices.iter().enumerate() {
            // The columns in the order of what they hold, and those that
            // hold the same in a random order.
            let mut order: Vec<usize> = (0..self.size).collect();
            rng.shuffle(&mut order);
            order.sort_by_key(|&col| held[col]);
            let columns: Vec<Column> = order.iter().map(|&col| held[col]).collect();
            let list = &choices[&columns];
            let number = below(rng, list.last().expect("a square goes on").up_to);
            let choice = &list[list.partition_point(|choice| choice.up_to <= number)];
            for (&col, &hand) in order.iter().zip(&choice.hands) {
                cells.set(row, col, hand);
                held[col].0 += u8::from(hand == 0);
                held[col].1 += u8::from(hand == 1);
            }
            if cells.three_equal_in_row(row)
                || (0..self.size).any(|col| cells.three_equal_above(row, col))
            {
                return None;
            }
        }
        Some(cells)
    }

    /// Draws a board, every board with the same chance, and tells how many
    /// squares it took.
    pub(crate) fn board(&self, rng: &mut GameRng) -> (Cells, u64) {
        let mut attempts = 0;
        loop {
            attempts += 1;
            if let Some(cells) = self.attempt(rng) {
                return (cells, attempts);
            }
        }
    }
}

/// The ways to fill the next row when `filled` rows are filled, the columns
/// hold `columns` and every line takes `quota` of every hand: the hands of
/// the columns, how many rows differ from this one only among columns that
/// hold the same, and what the columns hold after it, in ascending order.
fn next_rows(columns: &[Column], filled: usize, quota: usize) -> Vec<(Vec<u8>, u128, Vec<Column>)> {
    // Goes through the groups of columns that hold the same.
    fn extend(
        columns: &[Column],
        filled: usize,
        quota: usize,
        left: [usize; 3],
        (hands, count): (Vec<u8>, u128),
        found: &mut Vec<(Vec<u8>, u128, Vec<Column>)>,
    ) {
        let done = hands.len();
        if done == columns.len() {
            let mut after: Vec<Column> = columns
                .iter()
                .zip(&hands)
                .map(|(&(rock, paper), &hand)| {
                    (rock + u8::from(hand == 0), paper + u8::from(hand == 1))
                })
                .collect();
            after.sort_unstable();
            found.push((hands, count, after));
            return;
        }
        let holds = columns[done];
        let group = columns[done..]
            .iter()
            .filter(|&&other| other == holds)
            .count();
        let (rock, paper) = (usize::from(holds.0), usize::from(holds.1));
        let most =
            [rock, paper, filled - rock - paper].map(|held| if held < quota { group } else { 0 });
        for rocks in 0..=most[0].min(left[0]) {
            for papers in 0..=most[1].min(left[1]).min(group - rocks) {
                let scissors = group - rocks - papers;
                if scissors > most[2].min(left[2]) {
                    continue;
                }
                let mut hands = hands.clone();
                for (hand, times) in (0..).zip([rocks, papers, scissors]) {
                    hands.extend(std::iter::repeat_n(hand, times));
                }
                let ways = binomial(group, rocks) * binomial(group - rocks, papers);
                let left = [left[0] - rocks, left[1] - papers, left[2] - scissors];
                extend(columns, filled, quota, left, (hands, count * ways), found);
            }
        }
    }
    let mut found = Vec::new();
    extend(
        columns,
        filled,
        quota,
        [quota; 3],
        (Vec::new(), 1),
        &mut found,
    );
    found
}

/// In how many ways `k` of `n` things can be chosen.
fn binomial(n: usize, k: usize) -> u128 {
    (0..k as u128).fold(1, |ways, i| ways * (n as u128 - i) / (i + 1))
}

/// A number below `n`, each with the same chance.
fn below(rng: &mut GameRng, n: u128) -> u128 {
    let bits = u128::BITS - (n - 1).leading_zeros();
    loop {
        let digits = bits.div_ceil(16);
        let number = (0..digits).fold(0, |number, _| number << 16 | u128::from(rng.below(1 << 16)));
        let number = number >> (16 * digits - bits);
        if number < n {
            break number;
        }
    }
}
