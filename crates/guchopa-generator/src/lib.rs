//! Seeded generator of guchopa logic puzzles.

mod rng;
#[cfg(test)]
mod testing;

pub use rng::{Draw, GameRng};
