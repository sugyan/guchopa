//! Rules, board types and text format of the guchopa logic puzzles.
//!
//! Every other crate of the workspace builds on the types defined here.

#![warn(missing_docs)]

mod geom;
mod grid;
mod hand;
mod rules;
mod sign;

pub use geom::{Cell, Dir, Edge, Line};
pub use grid::{Grid, Signs};
pub use hand::{Hand, HandSet, HandSetIter, Hands};
pub use rules::{MAX_SIZE, Rules, RulesError};
pub use sign::Sign;
