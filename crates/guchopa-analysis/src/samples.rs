//! The samples of puzzles behind the tables.
//!
//! Several tables look at the same puzzles, so a sample is made once, when
//! the first table asks for it. The puzzles of a sample are made and
//! measured on several threads and then gathered in the order of their
//! seeds, so a sample is the same whatever the number of threads.

use std::cell::OnceCell;
use std::time::Instant;

use guchopa_core::Hands;
use guchopa_generator::{GeneratorParams, Style};
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver};

use crate::making::{TWO, attempt, generated, generated_without_comfort, minimal, rating};
use crate::orders::Orders;
use crate::parallel::per_seed;
use crate::profile::{Profile, chain_lengths};
use crate::scope::Scope;

/// Minimal puzzles of the two-hand game of one size and style: the removal
/// asked for one solution and for nothing else.
#[derive(Debug, Clone)]
pub struct Minimal {
    /// The board size.
    pub size: u8,
    /// The style.
    pub style: Style,
    /// The number of puzzles.
    pub puzzles: u64,
    /// For each of the [`limits`] of the solver the number of puzzles with
    /// each rating and, last, the number without one.
    pub rated: Vec<[u64; 6]>,
    /// The number of what-if steps by the length of their chains, from
    /// zero on, of a solver that follows a chain of any length.
    pub chains: Vec<u64>,
}

/// Limits of the logic solver under which the minimal puzzles are rated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The limit that differs from its default, or `None` when none does.
    pub changed: Option<Limit>,
    /// All limits.
    pub config: LogicConfig,
}

/// One of the limits of [`LogicConfig`] with its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// `short_chain`.
    ShortChain(u8),
    /// `long_chain`.
    LongChain(u8),
    /// `max_completions`.
    MaxCompletions(u8),
}

/// The default limits of the solver, followed by those that differ from
/// them in one limit, which is lower or higher or, with the largest value
/// that it can have, no limit any more.
pub fn limits() -> Vec<Limits> {
    let default = LogicConfig::default();
    let changes = [3, 4, 5, 6]
        .map(Limit::ShortChain)
        .into_iter()
        .chain([8, 10, 12, 14, u8::MAX].map(Limit::LongChain))
        .chain([1, 2, 3, 4, u8::MAX].map(Limit::MaxCompletions));
    let changed = changes.map(|change| {
        let mut config = default;
        match change {
            Limit::ShortChain(limit) => config.short_chain = limit,
            Limit::LongChain(limit) => config.long_chain = limit,
            Limit::MaxCompletions(limit) => config.max_completions = limit,
        }
        Limits {
            changed: Some(change),
            config,
        }
    });
    let unchanged = Limits {
        changed: None,
        config: default,
    };
    std::iter::once(unchanged)
        .chain(changed.filter(|limits| limits.config != default))
        .collect()
}

/// First attempts of the generator under one cap.
#[derive(Debug, Clone)]
pub struct Attempts {
    /// The request that the attempts are made for. The generator need not
    /// offer it.
    pub request: GeneratorParams,
    /// The difficulty of the request, which is the cap of the removal.
    pub cap: Difficulty,
    /// The number of attempts with each rating.
    pub rated: [u64; 5],
    /// The number of attempts by the length of the longest chain in the
    /// puzzle, from zero. A puzzle without a what-if counts as one with a
    /// chain of the length zero.
    pub longest: Vec<u64>,
}

impl Attempts {
    /// The number of attempts.
    pub fn all(&self) -> u64 {
        self.rated.iter().sum()
    }

    /// The number of attempts that are rated with the difficulty.
    pub fn reached(&self) -> u64 {
        self.rated[self.cap as usize]
    }

    /// The number of attempts whose puzzle has a chain that is longer than
    /// `length`.
    pub fn with_longer_chain(&self, length: u8) -> u64 {
        self.longest.iter().skip(usize::from(length) + 1).sum()
    }
}

/// How many attempts the generator makes for the puzzles of one request.
#[derive(Debug, Clone)]
pub struct Tries {
    /// The request.
    pub request: GeneratorParams,
    /// The number of seeds, which is the number of puzzles unless a
    /// request ran out of attempts.
    pub seeds: u64,
    /// The number of attempts for every puzzle, in the order of the seeds.
    pub attempts: Vec<u64>,
}

impl Tries {
    /// The number of puzzles.
    pub fn puzzles(&self) -> u64 {
        self.attempts.len() as u64
    }
}

/// The puzzles that the generator makes for one request of the two-hand
/// game.
#[derive(Debug, Clone)]
pub struct Generated {
    /// The request.
    pub request: GeneratorParams,
    /// The number of seeds, which is the number of puzzles unless a
    /// request ran out of attempts.
    pub seeds: u64,
    /// The puzzles with the numbers of their attempts.
    pub puzzles: Vec<(u64, Profile)>,
}

impl Generated {
    /// The number of puzzles.
    pub fn count(&self) -> u64 {
        self.puzzles.len() as u64
    }

    /// The sum of a number over the puzzles.
    pub fn sum(&self, number: impl Fn(&Profile) -> u64) -> u64 {
        self.puzzles
            .iter()
            .map(|(_, profile)| number(profile))
            .sum()
    }

    /// The number of puzzles that have a property.
    pub fn having(&self, property: impl Fn(&Profile) -> bool) -> u64 {
        self.sum(|profile| u64::from(property(profile)))
    }
}

/// The easy or the medium puzzles of one size and style, without comfort
/// and with it.
#[derive(Debug, Clone)]
pub struct Comfort {
    /// The request.
    pub request: GeneratorParams,
    /// The puzzles of the removal that does not ask for comfort.
    pub without: Vec<Played>,
    /// The puzzles of the generator.
    pub with: Vec<Played>,
}

/// A puzzle that was played in random orders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Played {
    /// Whether the puzzle was the first attempt of its seed.
    pub first_attempt: bool,
    /// Its given hands.
    pub givens: u64,
    /// Its signs.
    pub signs: u64,
    /// What the orders met.
    pub orders: Orders,
}

/// The samples of a report.
#[derive(Debug)]
pub struct Samples<'a> {
    /// What the report covers.
    pub scope: &'a Scope,
    minimal: OnceCell<Vec<Minimal>>,
    attempts: OnceCell<Vec<Attempts>>,
    generated: OnceCell<Vec<Generated>>,
    comfort: OnceCell<Vec<Comfort>>,
}

impl Samples<'_> {
    /// The samples of a report on `scope`. None is made yet.
    pub fn new(scope: &Scope) -> Samples<'_> {
        Samples {
            scope,
            minimal: OnceCell::new(),
            attempts: OnceCell::new(),
            generated: OnceCell::new(),
            comfort: OnceCell::new(),
        }
    }

    /// Minimal puzzles of the two-hand game of every size and style.
    pub fn minimal(&self) -> &[Minimal] {
        self.minimal
            .get_or_init(|| timed("minimal puzzles", || self.make_minimal()))
    }

    /// First attempts of every size, style and difficulty.
    pub fn attempts(&self) -> &[Attempts] {
        self.attempts
            .get_or_init(|| timed("attempts under every cap", || self.make_attempts()))
    }

    /// Puzzles of every request that the generator offers of the two-hand
    /// game, with and without a difficulty.
    pub fn generated(&self) -> &[Generated] {
        self.generated
            .get_or_init(|| timed("puzzles of every request", || self.make_generated()))
    }

    /// The attempts behind the puzzles of every request that the generator
    /// offers, with and without a difficulty. The puzzles of the two-hand
    /// game are those of [`generated`](Self::generated), which other tables
    /// look at as well.
    pub fn tries(&self) -> Vec<Tries> {
        match self.scope.rules.hands {
            Hands::Two => {
                let made = self.generated().iter().map(|made| Tries {
                    request: made.request,
                    seeds: made.seeds,
                    attempts: made.puzzles.iter().map(|&(attempts, _)| attempts).collect(),
                });
                made.collect()
            }
            Hands::Three => timed("puzzles of every request", || self.make_tries()),
        }
    }

    /// Easy and medium puzzles of the two-hand game with and without
    /// comfort, wherever the generator offers them.
    pub fn comfort(&self) -> &[Comfort] {
        self.comfort
            .get_or_init(|| timed("random orders of play", || self.make_comfort()))
    }

    /// The sizes and the styles of the report, one after the other.
    pub fn boards(&self) -> Vec<(u8, Style)> {
        let Scope { sizes, styles, .. } = self.scope;
        let boards = sizes
            .iter()
            .flat_map(|&size| styles.iter().map(move |&style| (size, style)));
        boards.collect()
    }

    /// The requests that the generator offers for the sizes and the styles
    /// of the report: for each of them first the one without a difficulty
    /// and then those for the difficulties of the capability table.
    fn requests(&self) -> Vec<GeneratorParams> {
        let mut requests = Vec::new();
        for (size, style) in self.boards() {
            let any = GeneratorParams {
                style,
                ..GeneratorParams::new(self.scope.rules, size)
            };
            if any.is_offered() {
                requests.push(any);
            }
            let targets = Difficulty::ALL.map(|difficulty| GeneratorParams {
                difficulty: Some(difficulty),
                ..any
            });
            requests.extend(targets.into_iter().filter(GeneratorParams::is_offered));
        }
        requests
    }

    fn make_minimal(&self) -> Vec<Minimal> {
        let solvers: Vec<LogicSolver> = limits()
            .into_iter()
            .map(|limits| LogicSolver::new(limits.config))
            .collect();
        let any_length = LogicSolver::new(LogicConfig {
            long_chain: u8::MAX,
            ..LogicConfig::default()
        });
        let amount = self.scope.amounts.minimal;
        let groups: Vec<_> = self
            .boards()
            .into_iter()
            .map(|(size, style)| ((size, style), amount.at(size)))
            .collect();
        let results = per_seed(
            self.scope.threads,
            self.scope.first_seed,
            &groups,
            |&(size, style), seed| {
                let puzzle = minimal(seed, TWO, size, style);
                let rate = |solver: &LogicSolver| rating_index(rating(solver, &puzzle));
                let ratings: Vec<usize> = solvers.iter().map(rate).collect();
                let result = any_length
                    .solve_with_difficulty(&puzzle)
                    .expect("a puzzle of the two-hand game");
                (ratings, chain_lengths(&result.steps))
            },
        );
        groups
            .iter()
            .zip(results)
            .map(|(&((size, style), puzzles), results)| {
                let mut rated = vec![[0; 6]; solvers.len()];
                let mut chains = Vec::new();
                for (ratings, lengths) in results {
                    for (rated, rating) in rated.iter_mut().zip(ratings) {
                        rated[rating] += 1;
                    }
                    for length in lengths {
                        if chains.len() <= length {
                            chains.resize(length + 1, 0);
                        }
                        chains[length] += 1;
                    }
                }
                Minimal {
                    size,
                    style,
                    puzzles,
                    rated,
                    chains,
                }
            })
            .collect()
    }

    fn make_attempts(&self) -> Vec<Attempts> {
        let rules = self.scope.rules;
        let amount = self.scope.amounts.attempts;
        let mut groups = Vec::new();
        for (size, style) in self.boards() {
            for cap in Difficulty::ALL {
                groups.push(((size, style, cap), amount.at(size)));
            }
        }
        let rater = LogicSolver::default();
        let results = per_seed(
            self.scope.threads,
            self.scope.first_seed,
            &groups,
            |&(size, style, cap), seed| {
                let result = rater
                    .solve_with_difficulty(&attempt(seed, rules, size, style, cap))
                    .expect("the solver knows both games");
                let rating = result.difficulty;
                let rating =
                    rating.expect("the removal keeps a puzzle within reach of the techniques");
                let longest = chain_lengths(&result.steps).into_iter().max();
                (rating, longest.unwrap_or(0))
            },
        );
        groups
            .iter()
            .zip(results)
            .map(|(&((size, style, cap), _), results)| {
                let mut rated = [0; 5];
                let mut longest = vec![0; usize::from(rater.config().long_chain) + 1];
                for (rating, length) in results {
                    rated[rating as usize] += 1;
                    longest[length] += 1;
                }
                Attempts {
                    request: GeneratorParams {
                        rules,
                        size,
                        style,
                        difficulty: Some(cap),
                    },
                    cap,
                    rated,
                    longest,
                }
            })
            .collect()
    }

    /// The requests that are offered, each with the number of its seeds.
    fn counted_requests(&self) -> Vec<(GeneratorParams, u64)> {
        let amount = self.scope.amounts.puzzles;
        let requests = self.requests().into_iter();
        requests
            .map(|request| (request, amount.at(request.size)))
            .collect()
    }

    fn make_tries(&self) -> Vec<Tries> {
        let groups = self.counted_requests();
        let results = per_seed(
            self.scope.threads,
            self.scope.first_seed,
            &groups,
            |request, seed| generated(seed, request).map(|made| u64::from(made.attempts)),
        );
        groups
            .iter()
            .zip(results)
            .map(|(&(request, seeds), attempts)| Tries {
                request,
                seeds,
                attempts: attempts.into_iter().flatten().collect(),
            })
            .collect()
    }

    fn make_generated(&self) -> Vec<Generated> {
        let groups = self.counted_requests();
        let results = per_seed(
            self.scope.threads,
            self.scope.first_seed,
            &groups,
            |request, seed| {
                let made = generated(seed, request)?;
                Some((u64::from(made.attempts), Profile::of(&made.puzzle)))
            },
        );
        groups
            .iter()
            .zip(results)
            .map(|(&(request, seeds), puzzles)| Generated {
                request,
                seeds,
                puzzles: puzzles.into_iter().flatten().collect(),
            })
            .collect()
    }

    fn make_comfort(&self) -> Vec<Comfort> {
        let amounts = self.scope.amounts;
        let mut groups = Vec::new();
        for request in self.requests() {
            if let Some(cap @ (Difficulty::Easy | Difficulty::Medium)) = request.difficulty {
                for with_comfort in [false, true] {
                    let seeds = amounts.played.at(request.size);
                    groups.push(((request, cap, with_comfort), seeds));
                }
            }
        }
        let results = per_seed(
            self.scope.threads,
            self.scope.first_seed,
            &groups,
            |&(request, cap, with_comfort), seed| {
                let made = if with_comfort {
                    generated(seed, &request)
                } else {
                    generated_without_comfort(seed, request.size, request.style, cap)
                }?;
                Some(Played {
                    first_attempt: made.attempts == 1,
                    givens: made.puzzle.givens().count() as u64,
                    signs: made.puzzle.signs().count() as u64,
                    orders: Orders::play(&made.puzzle, cap, amounts.orders, seed),
                })
            },
        );
        let mut results = results.into_iter().map(|played| {
            let played = played.into_iter().flatten();
            played.collect::<Vec<Played>>()
        });
        groups
            .chunks(2)
            .map(|pair| Comfort {
                request: pair[0].0.0,
                without: results.next().expect("a result for every group"),
                with: results.next().expect("a result for every group"),
            })
            .collect()
    }
}

/// The place of a rating in a list of the five tiers and the puzzles
/// without a rating.
fn rating_index(rating: Option<Difficulty>) -> usize {
    rating.map_or(Difficulty::ALL.len(), |difficulty| difficulty as usize)
}

/// Makes a sample and tells on standard error what was made and how long
/// it took.
fn timed<T>(sample: &str, make: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let made = make();
    eprintln!("{sample}: {:.1} s", start.elapsed().as_secs_f64());
    made
}

#[cfg(test)]
mod tests {
    use guchopa_generator::generate_seeded;

    use super::*;
    use crate::making::THREE;
    use crate::scope::{Amounts, PerSize};

    #[test]
    fn the_samples_behind_the_yield_of_three_hands_are_what_the_generator_makes() {
        // Few seeds that show what a wrong sample would hide: master puzzles
        // of both styles, one of them only because its longest chain ends in
        // a cell or a line where nothing is left, and requests that take
        // more than one attempt.
        let scope = Scope {
            rules: THREE,
            sizes: vec![6],
            styles: vec![Style::Mixed, Style::SignHeavy],
            first_seed: 3,
            threads: 2,
            amounts: Amounts {
                attempts: PerSize([2; 3]),
                puzzles: PerSize([2; 3]),
                ..Amounts::QUICK
            },
        };
        let samples = Samples::new(&scope);

        // The cap of an attempt is the difficulty of its line, so nothing is
        // rated above it. A master puzzle is one with a chain beyond the
        // limit.
        let short = LogicConfig::default().short_chain;
        assert_eq!(samples.attempts().len(), 2 * Difficulty::ALL.len());
        for attempts in samples.attempts() {
            let line = format!("{} {}", attempts.request.style, attempts.cap);
            assert_eq!(attempts.all(), 2, "{line}");
            let above = &attempts.rated[attempts.cap as usize + 1..];
            assert!(above.iter().all(|&count| count == 0), "{line}: {above:?}");
            let masters = attempts.rated[Difficulty::Master as usize];
            assert_eq!(attempts.with_longer_chain(short), masters, "{line}");
            assert_eq!(masters > 0, attempts.cap == Difficulty::Master, "{line}");
        }

        // The numbers of attempts are those of `generate`.
        let tries = samples.tries();
        let requests: Vec<GeneratorParams> = tries.iter().map(|tries| tries.request).collect();
        assert_eq!(requests, samples.requests());
        for Tries {
            request,
            seeds,
            attempts,
        } in &tries
        {
            let made = [3, 4].map(|seed| {
                let made = generate_seeded(seed, request).expect("the request is offered");
                u64::from(made.stats.attempts)
            });
            assert_eq!((*seeds, &attempts[..]), (2, &made[..]), "{request:?}");
        }
        let most = tries.iter().flat_map(|tries| &tries.attempts).max();
        assert!(most > Some(&1), "{most:?}");
    }
}
