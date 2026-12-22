//! Helpers shared by the unit tests of this crate.

use std::convert::Infallible;

use guchopa_core::{Cell, Grid, Hand, Rules, Solution};
use rand_core::{Rng, TryRng};

/// The rows of a board as text, such as `RRPP`.
pub(crate) fn rows(solution: &Solution) -> Vec<String> {
    (0..solution.size())
        .map(|row| {
            (0..solution.size())
                .map(|col| solution.get(Cell::new(row, col)).letter())
                .collect()
        })
        .collect()
}

/// The full board with the given rows, each written like `RRPP`.
pub(crate) fn board(rules: Rules, rows: &[&str]) -> Solution {
    let size = u8::try_from(rows.len()).expect("a board has at most 16 rows");
    let mut grid = Grid::new(size);
    for (row, text) in (0..size).zip(rows) {
        for (col, letter) in (0..size).zip(text.chars()) {
            grid.set(Cell::new(row, col), Hand::from_letter(letter));
        }
    }
    Solution::new(rules, &grid).expect("the rows are a valid board")
}

/// A generator that returns the numbers of a list, one per call, and counts
/// the calls. It panics when the list is used up.
pub(crate) struct Scripted {
    words: Vec<u32>,
    taken: usize,
}

impl Scripted {
    /// A generator that returns `words` in their order.
    pub(crate) fn new<const N: usize>(words: [u32; N]) -> Scripted {
        Scripted {
            words: words.to_vec(),
            taken: 0,
        }
    }

    /// How many numbers were taken so far.
    pub(crate) fn taken(&self) -> u32 {
        u32::try_from(self.taken).expect("a short script")
    }
}

impl TryRng for Scripted {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        let word = self.words[self.taken];
        self.taken += 1;
        Ok(word)
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        let low = self.try_next_u32()?;
        let high = self.try_next_u32()?;
        Ok(u64::from(high) << 32 | u64::from(low))
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
        for chunk in dst.chunks_mut(4) {
            let word = self.try_next_u32()?.to_le_bytes();
            chunk.copy_from_slice(&word[..chunk.len()]);
        }
        Ok(())
    }
}

/// A generator that passes on the numbers of another one and counts the
/// 32-bit numbers that are taken.
pub(crate) struct Counting<R> {
    inner: R,
    taken: u32,
}

impl<R: Rng> Counting<R> {
    /// A generator that returns the numbers of `inner`.
    pub(crate) fn new(inner: R) -> Counting<R> {
        Counting { inner, taken: 0 }
    }

    /// How many 32-bit numbers were taken so far.
    pub(crate) fn taken(&self) -> u32 {
        self.taken
    }
}

impl<R: Rng> TryRng for Counting<R> {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        self.taken += 1;
        Ok(self.inner.next_u32())
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        panic!("the generator draws 32-bit numbers only")
    }

    fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Infallible> {
        panic!("the generator draws 32-bit numbers only")
    }
}

/// A generator that returns the first `period` 32-bit numbers of another
/// one again and again.
pub(crate) struct Looping {
    words: Vec<u32>,
    next: usize,
}

impl Looping {
    /// A generator that repeats the first `period` numbers of `inner`.
    pub(crate) fn new<R: Rng>(mut inner: R, period: u32) -> Looping {
        Looping {
            words: (0..period).map(|_| inner.next_u32()).collect(),
            next: 0,
        }
    }
}

impl TryRng for Looping {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        let word = self.words[self.next];
        self.next = (self.next + 1) % self.words.len();
        Ok(word)
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        panic!("the generator draws 32-bit numbers only")
    }

    fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Infallible> {
        panic!("the generator draws 32-bit numbers only")
    }
}
