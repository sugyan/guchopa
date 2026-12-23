//! The samples of puzzles behind the tables.
//!
//! Several tables look at the same puzzles, so a sample is made once, when
//! the first table asks for it. The puzzles of a sample are made and
//! measured on several threads and then gathered in the order of their
//! seeds, so a sample is the same whatever the number of threads.

use std::cell::OnceCell;
use std::time::Instant;

use guchopa_core::{Hands, Puzzle};
use guchopa_generator::{GeneratorParams, Style};
use guchopa_solver::logic::{Difficulty, LogicConfig, LogicSolver, StepCounts};

use crate::games::{ENTRIES, Followed, Start, follow, follow_with_entries};
use crate::limits::{Limit, limits};
use crate::making::{Demands, attempt, attempt_with, generated, generated_with, minimal, rating};
use crate::orders::Orders;
use crate::parallel::per_seed;
use crate::profile::{Profile, chain_lengths};
use crate::rule::is_held_back;
use crate::rungs::Rung;
use crate::scope::Scope;

/// Minimal puzzles of one size and style: the removal asked for one solution
/// and for nothing else.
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

/// The puzzles that the generator makes for one request.
#[derive(Debug, Clone)]
pub struct Generated {
    /// The request.
    pub request: GeneratorParams,
    /// The number of seeds, which is the number of puzzles unless a
    /// request ran out of attempts.
    pub seeds: u64,
    /// The puzzles, in the order of their seeds.
    pub puzzles: Vec<Measured>,
}

/// A puzzle of the generator with its measurements.
#[derive(Debug, Clone)]
pub struct Measured {
    /// The seed.
    pub seed: u64,
    /// The puzzle.
    pub puzzle: Puzzle,
    /// The number of attempts that it took.
    pub attempts: u64,
    /// What the solver does with it.
    pub profile: Profile,
}

impl Generated {
    /// The number of puzzles.
    pub fn count(&self) -> u64 {
        self.puzzles.len() as u64
    }

    /// What the solver does with each of the puzzles.
    pub fn profiles(&self) -> impl Iterator<Item = &Profile> + Clone {
        self.puzzles.iter().map(|made| &made.profile)
    }

    /// The sum of a number over the puzzles.
    pub fn sum(&self, number: impl Fn(&Profile) -> u64) -> u64 {
        self.profiles().map(number).sum()
    }

    /// The number of puzzles that have a property.
    pub fn having(&self, property: impl Fn(&Profile) -> bool) -> u64 {
        self.sum(|profile| u64::from(property(profile)))
    }
}

/// First attempts for a request of the three-hand game with one limit of the
/// solver or of the removal changed.
#[derive(Debug, Clone)]
pub struct Changed {
    /// The request, which has a difficulty.
    pub request: GeneratorParams,
    /// The limit that is not the one of the generator, or `None` when none
    /// is.
    pub limit: Option<Limit>,
    /// The number of attempts.
    pub attempts: u64,
    /// The steps of every puzzle that a solver with these limits rates with
    /// the difficulty.
    pub reached: Vec<StepCounts>,
}

/// The limits under which the attempts for hard puzzles are made: those on
/// the lists of a step, which hard techniques alone have. With 0, the
/// technique that writes the list never makes a step.
const ON_LISTS: [Option<Limit>; 9] = [
    None,
    Some(Limit::MaxFits(0)),
    Some(Limit::MaxFits(2)),
    Some(Limit::MaxFits(4)),
    Some(Limit::MaxFits(u8::MAX)),
    Some(Limit::MaxCompletions(0)),
    Some(Limit::MaxCompletions(2)),
    Some(Limit::MaxCompletions(4)),
    Some(Limit::MaxCompletions(u8::MAX)),
];

/// The limits under which the attempts for expert puzzles are made: those on
/// the number and on the length of the what-ifs.
const ON_WHAT_IFS: [Option<Limit>; 7] = [
    Some(Limit::WhatIfs(None)),
    None,
    Some(Limit::WhatIfs(Some(2))),
    Some(Limit::WhatIfs(Some(1))),
    Some(Limit::ShortChain(3)),
    Some(Limit::ShortChain(5)),
    Some(Limit::ShortChain(6)),
];

/// How many of the puzzles of a request of the three-hand game would be
/// solved with the techniques below or up to their tier if a technique stood
/// on another rung.
#[derive(Debug, Clone)]
pub struct Moved {
    /// The number of puzzles.
    pub puzzles: u64,
    /// Each other place of a technique that says something about these
    /// puzzles, with the number of the puzzles that are solved.
    pub solved: Vec<(Rung, u64)>,
}

/// The hints of the three-hand game on the puzzles of a request.
#[derive(Debug, Clone)]
pub struct Hinted {
    /// The request.
    pub request: GeneratorParams,
    /// Games with hints alone, one on every puzzle: with the hints of the
    /// solver, and with hints that start from the filled cells alone.
    pub alone: [Followed; 2],
    /// For an expert puzzle, the games in which the player makes some of the
    /// moves without a hint, one entry for each of [`ENTRIES`].
    pub with_entries: Vec<Followed>,
}

/// The easy, the medium or, for the three-hand game, the hard puzzles of one
/// size and style.
#[derive(Debug, Clone)]
pub struct Comfort {
    /// The request.
    pub request: GeneratorParams,
    /// The puzzles of a removal that does not ask for comfort. For a hard
    /// puzzle that is the one of the generator.
    pub without: Vec<Played>,
    /// The puzzles of a removal that asks for it. For an easy and for a
    /// medium puzzle that is the one of the generator.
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

    /// Minimal puzzles of every size and style.
    pub fn minimal(&self) -> &[Minimal] {
        self.minimal
            .get_or_init(|| timed("minimal puzzles", || self.make_minimal()))
    }

    /// First attempts of every size, style and difficulty.
    pub fn attempts(&self) -> &[Attempts] {
        self.attempts
            .get_or_init(|| timed("attempts under every cap", || self.make_attempts()))
    }

    /// Puzzles of every request that the generator offers, with and without
    /// a difficulty.
    pub fn generated(&self) -> &[Generated] {
        self.generated
            .get_or_init(|| timed("puzzles of every request", || self.make_generated()))
    }

    /// Easy and medium puzzles with and without comfort, and for the
    /// three-hand game hard ones as well, wherever the generator offers them.
    pub fn comfort(&self) -> &[Comfort] {
        self.comfort
            .get_or_init(|| timed("random orders of play", || self.make_comfort()))
    }

    /// First attempts for the hard puzzles of the three-hand game under every
    /// limit of [`ON_LISTS`], wherever the generator offers them.
    pub fn with_other_lists(&self) -> Vec<Changed> {
        timed("hard puzzles under other limits", || {
            self.make_changed(Difficulty::Hard, &ON_LISTS)
        })
    }

    /// First attempts for the expert puzzles of the three-hand game under
    /// every limit of [`ON_WHAT_IFS`], wherever the generator offers them.
    pub fn with_other_what_ifs(&self) -> Vec<Changed> {
        timed("expert puzzles under other limits", || {
            self.make_changed(Difficulty::Expert, &ON_WHAT_IFS)
        })
    }

    /// First attempts under the cap master in the three-hand game, wherever
    /// the generator offers its other puzzles: it holds these back.
    pub fn held_back(&self) -> Vec<Changed> {
        timed("master puzzles", || {
            self.make_changed(Difficulty::Master, &[None])
        })
    }

    /// The puzzles of the generator that would move if a technique of the
    /// three-hand game stood on another rung: one entry for each of
    /// [`generated`](Self::generated), which is empty where no technique that
    /// is looked at decides the rating.
    pub fn moved(&self) -> Vec<Moved> {
        self.generated();
        timed("techniques on other rungs", || self.make_moved())
    }

    /// Games with hints on the hard and the expert puzzles of the three-hand
    /// game, in the order of [`generated`](Self::generated).
    pub fn hinted(&self) -> Vec<Hinted> {
        self.generated();
        timed("games with hints", || self.make_hinted())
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
        let rules = self.scope.rules;
        let solvers: Vec<LogicSolver> = limits(rules)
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
                let puzzle = minimal(seed, rules, size, style);
                let rate = |solver: &LogicSolver| rating_index(rating(solver, &puzzle));
                let ratings: Vec<usize> = solvers.iter().map(rate).collect();
                let result = any_length
                    .solve_with_difficulty(&puzzle)
                    .expect("the solver knows both games");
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

    fn make_generated(&self) -> Vec<Generated> {
        let amount = self.scope.amounts.puzzles;
        let requests = self.requests().into_iter();
        let groups: Vec<(GeneratorParams, u64)> = requests
            .map(|request| (request, amount.at(request.size)))
            .collect();
        let results = per_seed(
            self.scope.threads,
            self.scope.first_seed,
            &groups,
            |request, seed| {
                let made = generated(seed, request)?;
                Some(Measured {
                    seed,
                    attempts: u64::from(made.attempts),
                    profile: Profile::of(&made.puzzle),
                    puzzle: made.puzzle,
                })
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
        let rules = self.scope.rules;
        let mut groups = Vec::new();
        for request in self.requests() {
            let is_looked_at = match request.difficulty {
                Some(Difficulty::Easy | Difficulty::Medium) => true,
                Some(Difficulty::Hard) => rules.hands == Hands::Three,
                _ => false,
            };
            if is_looked_at {
                let seeds = amounts.played.at(request.size);
                groups.extend([false, true].map(|comfort| ((request, comfort), seeds)));
            }
        }
        let results = per_seed(
            self.scope.threads,
            self.scope.first_seed,
            &groups,
            |&(request, comfort), seed| {
                let GeneratorParams { size, style, .. } = request;
                let cap = request.difficulty.expect("the request has a difficulty");
                let of_the_generator = Demands::of_the_generator(rules, cap);
                let demands = Demands {
                    comfort,
                    ..of_the_generator
                };
                let made = if demands == of_the_generator {
                    generated(seed, &request)
                } else {
                    generated_with(seed, rules, size, style, &demands)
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
            .chunks_exact(2)
            .map(|kinds| Comfort {
                request: kinds[0].0.0,
                without: results.next().expect("a result for every group"),
                with: results.next().expect("a result for every group"),
            })
            .collect()
    }

    /// First attempts for the puzzles of a difficulty under some limits. For
    /// a difficulty that the game holds back they are made wherever the
    /// generator offers another one.
    fn make_changed(&self, difficulty: Difficulty, limits: &[Option<Limit>]) -> Vec<Changed> {
        let rules = self.scope.rules;
        let amount = self.scope.amounts.puzzles;
        let mut groups = Vec::new();
        for mut request in self.requests() {
            if request.difficulty.is_none() && is_held_back(rules, difficulty) {
                request.difficulty = Some(difficulty);
            }
            if request.difficulty == Some(difficulty) {
                let seeds = amount.at(request.size);
                groups.extend(limits.iter().map(|&limit| ((request, limit), seeds)));
            }
        }
        let results = per_seed(
            self.scope.threads,
            self.scope.first_seed,
            &groups,
            |&(GeneratorParams { size, style, .. }, limit), seed| {
                let mut demands = Demands::of_the_generator(rules, difficulty);
                if let Some(limit) = limit {
                    limit.set(&mut demands);
                }
                let puzzle = attempt_with(seed, rules, size, style, &demands);
                let rater = demands.rater();
                let is_reached = rating(&rater, &puzzle) == Some(difficulty);
                is_reached.then(|| {
                    let counts = rater.count_steps(&puzzle);
                    counts.expect("the solver knows both games")
                })
            },
        );
        groups
            .iter()
            .zip(results)
            .map(|(&((request, limit), attempts), reached)| Changed {
                request,
                limit,
                attempts,
                reached: reached.into_iter().flatten().collect(),
            })
            .collect()
    }

    /// Looks at every puzzle of [`generated`](Self::generated) on the threads
    /// of the report, and returns what `work` makes of them in their order.
    fn over_puzzles<T: Send>(
        &self,
        work: impl Fn(&GeneratorParams, &Measured) -> T + Sync,
    ) -> Vec<Vec<T>> {
        let made = self.generated().iter();
        let groups: Vec<(&Generated, u64)> = made.map(|made| (made, made.count())).collect();
        per_seed(self.scope.threads, 0, &groups, |made, place| {
            let place = usize::try_from(place).expect("the puzzles are in a list");
            work(&made.request, &made.puzzles[place])
        })
    }

    fn make_moved(&self) -> Vec<Moved> {
        let results = self.over_puzzles(|request, made| {
            let rungs = Rung::about(request.difficulty).iter();
            rungs.map(|rung| rung.solves(&made.puzzle)).collect()
        });
        self.generated()
            .iter()
            .zip(results)
            .map(|(made, results): (&Generated, Vec<Vec<bool>>)| {
                let rungs = Rung::about(made.request.difficulty).iter().enumerate();
                let solved = rungs.map(|(place, &rung)| {
                    let solved = results.iter().filter(|solved| solved[place]);
                    (rung, solved.count() as u64)
                });
                Moved {
                    puzzles: made.count(),
                    solved: solved.collect(),
                }
            })
            .collect()
    }

    fn make_hinted(&self) -> Vec<Hinted> {
        let amounts = self.scope.amounts;
        let is_asked = |request: &GeneratorParams| {
            let tiers = [Difficulty::Hard, Difficulty::Expert];
            let difficulty = request.difficulty;
            difficulty.filter(|difficulty| tiers.contains(difficulty))
        };
        let results = self.over_puzzles(|request, made| {
            let difficulty = is_asked(request)?;
            let alone = [Start::Notes, Start::Cells].map(|start| follow(&made.puzzle, start));
            let place = made.seed.wrapping_sub(self.scope.first_seed);
            let played = place < amounts.played.at(request.size);
            let with_entries = (played && difficulty == Difficulty::Expert).then(|| {
                ENTRIES.map(|percent| {
                    follow_with_entries(&made.puzzle, percent, amounts.orders, made.seed)
                })
            });
            Some((alone, with_entries))
        });
        let mut hinted = Vec::new();
        for (made, results) in self.generated().iter().zip(results) {
            let Some(difficulty) = is_asked(&made.request) else {
                continue;
            };
            let mut all = Hinted {
                request: made.request,
                alone: [Followed::default(); 2],
                with_entries: Vec::new(),
            };
            if difficulty == Difficulty::Expert {
                all.with_entries = vec![Followed::default(); ENTRIES.len()];
            }
            for (alone, with_entries) in results.into_iter().flatten() {
                for (sum, games) in all.alone.iter_mut().zip(alone) {
                    sum.add(games);
                }
                let games = with_entries.into_iter().flatten();
                for (sum, games) in all.with_entries.iter_mut().zip(games) {
                    sum.add(games);
                }
            }
            hinted.push(all);
        }
        hinted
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

        // The puzzles are those of `generate`.
        let made = samples.generated();
        let requests: Vec<GeneratorParams> = made.iter().map(|made| made.request).collect();
        assert_eq!(requests, samples.requests());
        for Generated {
            request,
            seeds,
            puzzles,
        } in made
        {
            assert_eq!((*seeds, puzzles.len()), (2, 2), "{request:?}");
            for (seed, puzzle) in [3, 4].into_iter().zip(puzzles) {
                let made = generate_seeded(seed, request).expect("the request is offered");
                assert_eq!(puzzle.seed, seed);
                assert_eq!(puzzle.puzzle, made.puzzle, "{request:?}");
                assert_eq!(puzzle.attempts, u64::from(made.stats.attempts));
                assert_eq!(puzzle.profile.rating, Some(made.difficulty));
            }
        }
        let puzzles = made.iter().flat_map(|made| &made.puzzles);
        assert!(puzzles.map(|puzzle| puzzle.attempts).max() > Some(1));
    }
}
