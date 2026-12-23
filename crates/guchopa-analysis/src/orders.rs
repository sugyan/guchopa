//! Random orders of play.

use guchopa_core::Puzzle;
use guchopa_generator::{Draw, GameRng};
use guchopa_solver::logic::Difficulty;

use crate::making::capped;
use crate::profile::{apply, empty_cells, instances, places, width};

/// What some random orders of play on one puzzle met.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Orders {
    /// The number of cells that the givens open.
    pub opened: u64,
    /// The orders that were played.
    pub played: u64,
    /// The orders that met at least one bottleneck.
    pub narrow: u64,
    /// The bottlenecks on all orders together.
    pub bottlenecks: u64,
    /// The orders that ended on a board with empty cells and without an
    /// instance.
    pub stuck: u64,
}

impl Orders {
    /// Plays `puzzle` `played` times. On every board the next deduction is
    /// drawn from all instances of the techniques of a line up to
    /// `max_tier`, each with the same chance, and all its moves are made. A
    /// *bottleneck* is a board with two or more empty cells on which every
    /// instance fills the same cells.
    ///
    /// The random numbers are those of the seed at the other end of the
    /// range, `u64::MAX - seed`, so that they are not the ones that made
    /// the puzzle of `seed`, and they depend on nothing but the seed.
    pub fn play(puzzle: &Puzzle, max_tier: Difficulty, played: u64, seed: u64) -> Orders {
        let solver = capped(max_tier);
        let mut rng = GameRng::new(u64::MAX - seed);
        let mut orders = Orders {
            opened: width(&places(&instances(&solver, puzzle, puzzle.givens()))),
            played,
            ..Orders::default()
        };
        for _ in 0..played {
            let mut placed = puzzle.givens().clone();
            let mut bottlenecks = 0;
            loop {
                let empty = empty_cells(&placed);
                if empty == 0 {
                    break;
                }
                let instances = instances(&solver, puzzle, &placed);
                if instances.is_empty() {
                    orders.stuck += 1;
                    break;
                }
                bottlenecks += u64::from(empty >= 2 && places(&instances).len() == 1);
                let count = u32::try_from(instances.len()).expect("a board has few instances");
                apply(&mut placed, &instances[rng.below(count) as usize]);
            }
            orders.narrow += u64::from(bottlenecks > 0);
            orders.bottlenecks += bottlenecks;
        }
        orders
    }
}

#[cfg(test)]
mod tests {
    use guchopa_generator::Style;

    use super::*;
    use crate::making::{TWO, attempt, generated_without_comfort};

    #[test]
    fn the_orders_of_a_seed_are_the_same_every_time() {
        let puzzle = attempt(3, TWO, 6, Style::Mixed, Difficulty::Easy);
        let orders = Orders::play(&puzzle, Difficulty::Easy, 8, 3);
        assert_eq!(orders, Orders::play(&puzzle, Difficulty::Easy, 8, 3));
        assert_eq!(orders.played, 8);
        assert_eq!(orders.stuck, 0);
        assert!(orders.narrow <= orders.played);
        assert!(orders.narrow <= orders.bottlenecks);
        assert!(orders.opened >= 3);
    }

    #[test]
    fn comfort_takes_bottlenecks_away() {
        let (mut with, mut without) = (0, 0);
        for seed in 0..10 {
            let puzzle = attempt(seed, TWO, 6, Style::SignHeavy, Difficulty::Easy);
            with += Orders::play(&puzzle, Difficulty::Easy, 4, seed).bottlenecks;
            let made = generated_without_comfort(seed, 6, Style::SignHeavy, Difficulty::Easy)
                .expect("every attempt is easy");
            without += Orders::play(&made.puzzle, Difficulty::Easy, 4, seed).bottlenecks;
        }
        assert!(2 * with < without, "{with} with, {without} without");
    }

    #[test]
    fn an_order_ends_where_no_technique_goes_on() {
        // The puzzle needs more than the techniques of the lowest tier.
        let puzzle = attempt(1, TWO, 6, Style::Mixed, Difficulty::Master);
        assert_ne!(capped(Difficulty::Easy).solvable(&puzzle), Ok(true));
        let orders = Orders::play(&puzzle, Difficulty::Easy, 5, 1);
        assert_eq!(orders.stuck, 5);
    }
}
