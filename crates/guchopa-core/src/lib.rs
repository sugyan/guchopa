//! Rules, board types and text format of the guchopa logic puzzles.
//!
//! Every other crate of the workspace builds on the types defined here.

#![warn(missing_docs)]

mod hand;
mod rules;

pub use hand::{Hand, HandSet, HandSetIter, Hands};
pub use rules::{MAX_SIZE, Rules, RulesError};
