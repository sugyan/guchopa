//! Rules, board types and text format of the guchopa logic puzzles.
//!
//! Every other crate of the workspace builds on the types defined here.

#![warn(missing_docs)]

mod board;
mod geom;
mod grid;
mod hand;
mod puzzle;
mod rules;
mod sign;

pub use board::{Board, BoardError};
pub use geom::{Cell, Dir, Edge, Line};
pub use grid::{Grid, Signs};
pub use hand::{Hand, HandSet, HandSetIter, Hands};
pub use puzzle::{Puzzle, PuzzleError};
pub use rules::{MAX_SIZE, Rules, RulesError};
pub use sign::Sign;
