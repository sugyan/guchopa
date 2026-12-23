//! The times, which depend on the machine, and the whole rule of the
//! capability table, which asks for one.

use std::hint::black_box;
use std::time::{Duration, Instant};

use guchopa_core::Hands;
use guchopa_generator::{GameRng, generate_seeded, sample_solution};
use guchopa_solver::logic::{Difficulty, LogicSolver};

use super::yields::name_of;
use super::{first_seed, request_cells, yes_or_no};
use crate::making::{attempt, minimal, rating};
use crate::markdown::{Align, NOTHING, Table, board, enumerated, percent, wrapped};
use crate::rule::{Limit, SHARE, is_held_back, is_to_be_listed, limit};
use crate::samples::{Attempts, Samples};

/// How often every call is timed. The fastest time counts, so that other
/// work on the machine disturbs the numbers less.
const REPEATS: u32 = 2;

/// Some times, added up.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Times {
    count: u32,
    sum: Duration,
    longest: Duration,
}

impl Times {
    /// Times `call` for each of `seeds`.
    fn over(seeds: impl Iterator<Item = u64>, call: impl Fn(u64)) -> Times {
        let mut times = Times::default();
        for seed in seeds {
            times.add(fastest(|| call(seed)));
        }
        times
    }

    /// Adds a time.
    fn add(&mut self, time: Duration) {
        self.count += 1;
        self.sum += time;
        self.longest = self.longest.max(time);
    }

    /// The mean in milliseconds.
    fn mean(&self) -> f64 {
        millis(self.sum) / f64::from(self.count.max(1))
    }
}

/// The time of the fastest of [`REPEATS`] calls.
fn fastest(call: impl Fn()) -> Duration {
    let times = (0..REPEATS).map(|_| {
        let start = Instant::now();
        call();
        start.elapsed()
    });
    times.min().unwrap_or_default()
}

/// A duration in milliseconds.
fn millis(time: Duration) -> f64 {
    1e3 * time.as_secs_f64()
}

/// A number of milliseconds as it is printed.
fn printed(millis: f64) -> String {
    format!("{millis:.2}")
}

/// Makes the part of the report. Nothing else of the report runs while the
/// times are taken, and they are taken on one thread.
pub fn part(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let rules = scope.rules;
    let limit = limit(rules);
    // The samples that the tables need are made before anything is timed.
    // With them a board of every size is drawn, so the tables that a
    // process makes once, when it draws the first board of a size, are
    // there and count for no puzzle.
    let all = samples.attempts();
    let start = Instant::now();
    let seeds = |size: u8| {
        let amount = scope.amounts.timed.at(size);
        (0..amount).map(|offset| scope.first_seed.wrapping_add(offset))
    };

    let mut table = Table::new([
        ("Size", Align::Left),
        ("Style", Align::Left),
        ("Difficulty", Align::Left),
        ("Attempt", Align::Right),
        ("Longest", Align::Right),
        ("Reached", Align::Right),
        ("Per puzzle", Align::Right),
        ("The rule", Align::Left),
        ("Listed", Align::Left),
        ("`generate`", Align::Right),
        ("Longest", Align::Right),
    ]);
    let mut verdicts = Vec::new();
    for attempts in all {
        let request = attempts.request;
        let times = Times::over(seeds(request.size), |seed| {
            let puzzle = attempt(seed, rules, request.size, request.style, attempts.cap);
            black_box(rating(&LogicSolver::default(), &puzzle));
        });
        let per_puzzle = per_puzzle(times.mean(), attempts);
        let held_back = is_held_back(rules, attempts.cap);
        let rule = is_to_be_listed(limit, attempts.reached(), attempts.all(), per_puzzle);
        let mut row = request_cells(&request);
        row.extend([printed(times.mean()), printed(millis(times.longest))]);
        row.push(percent(attempts.reached(), attempts.all()));
        row.push(if per_puzzle.is_finite() {
            printed(per_puzzle)
        } else {
            String::from(NOTHING)
        });
        row.push(if held_back {
            String::from("held back")
        } else {
            rule.map_or_else(|| String::from("open"), yes_or_no)
        });
        row.push(yes_or_no(request.is_offered()));
        row.extend(if request.is_offered() {
            let times = Times::over(seeds(request.size), |seed| {
                black_box(generate_seeded(seed, black_box(&request)).is_ok());
            });
            [printed(times.mean()), printed(millis(times.longest))]
        } else {
            [NOTHING; 2].map(String::from)
        });
        table.row(row);
        if !held_back && rule.is_none_or(|rule| rule != request.is_offered()) {
            let time = printed(per_puzzle);
            verdicts.push((rule, format!("{} ({time} ms)", name_of(&request))));
        }
    }

    let boards: Vec<String> = scope
        .sizes
        .iter()
        .map(|&size| {
            let times = Times::over(seeds(size), |seed| {
                let mut rng = GameRng::new(seed);
                // A refused size would give the time of an error.
                let drawn = sample_solution(&mut rng, rules, black_box(size));
                black_box(drawn.expect("the sizes are checked before anything is measured"));
            });
            format!("{:.3} ms at {}", times.mean(), board(size))
        })
        .collect();
    let solver = solver_table(samples, &seeds);

    let build = if cfg!(debug_assertions) {
        " **This is a build without optimisation, and its times say nothing.**"
    } else {
        ""
    };
    let text = wrapped(&format!(
        "**This section depends on the machine that it was made on**, unlike the rest of the \
         report. All times are in milliseconds, taken on one thread as the faster of \
         {REPEATS} calls, over {}. {}{build}",
        scope.amounts.timed.describe(&scope.sizes, "seeds"),
        first_seed(scope),
    ));
    let rule = wrapped(&rule_in_words(limit, rules.hands));
    let agreement = wrapped(&agreement(&verdicts));
    let drawing = wrapped(&format!(
        "Drawing the full board, which every attempt starts with, takes {} on average.",
        enumerated(&boards)
    ));
    eprintln!("times: {:.1} s", start.elapsed().as_secs_f64());
    format!(
        "### Times\n\n{text}\n{rule}\n{table}\n{agreement}\n{drawing}\n{}",
        solver
    )
}

/// The rule of the capability table and the columns of its table.
fn rule_in_words(limit: Limit, hands: Hands) -> String {
    let Limit { time, margin, .. } = limit;
    let within = match limit.share_within {
        None => format!(
            "the rule is *open* between {} and {} ms, and the table decides there",
            margin.0, margin.1
        ),
        Some(percent) => format!(
            "the limit has a margin: between {} and {} ms a share of at least {percent} % is \
             needed, and only above that is a difficulty left out for its time",
            margin.0, margin.1
        ),
    };
    let without = match hands {
        Hands::Two => "a call without a difficulty is one attempt under the cap master.",
        Hands::Three => {
            "a call without a difficulty is one attempt under the last difficulty of its line. \
             The game holds its master puzzles back, whatever the rule would say about them."
        }
    };
    format!(
        "The rule of the capability table: a difficulty is listed when at least {SHARE} % of the \
         attempts reach it and a puzzle takes at most {time} ms on average, which is the mean \
         time of an attempt divided by the share. Because the times depend on the machine, \
         {within}. The share is that of the section on the yield. The last two columns are the \
         mean and the longest time of a whole call of `generate` for what the table lists; \
         {without}"
    )
}

/// The mean time of a puzzle of a difficulty: that of an attempt divided by
/// the share of the attempts that reach it, which is without bound when
/// none does.
fn per_puzzle(attempt: f64, attempts: &Attempts) -> f64 {
    match attempts.reached() {
        0 => f64::INFINITY,
        reached => attempt * attempts.all() as f64 / reached as f64,
    }
}

/// Whether the rule and the capability table agree, in words. `verdicts`
/// are the lines on which they do not or on which the rule is open.
fn agreement(verdicts: &[(Option<bool>, String)]) -> String {
    let named = |open: bool| -> Vec<&str> {
        let lines = verdicts.iter().filter(|(rule, _)| rule.is_none() == open);
        lines.map(|(_, name)| name.as_str()).collect()
    };
    let (open, against) = (named(true), named(false));
    let mut text = if against.is_empty() {
        String::from("The rule contradicts the capability table on no line.")
    } else {
        format!(
            "**The rule contradicts the capability table** on {}.",
            enumerated(&against)
        )
    };
    if !open.is_empty() {
        text += &format!(" It is open on {}.", enumerated(&open));
    }
    text
}

/// The times of the logic solver on minimal puzzles of all styles
/// together, by their ratings.
fn solver_table<S: Iterator<Item = u64>>(
    samples: &Samples<'_>,
    seeds: &impl Fn(u8) -> S,
) -> String {
    let mut table = Table::new([
        ("Size", Align::Left),
        ("Rating", Align::Left),
        ("Puzzles", Align::Right),
        ("Rate", Align::Right),
        ("Longest", Align::Right),
        ("Solvable", Align::Right),
        ("Longest", Align::Right),
    ]);
    let solver = LogicSolver::default();
    for &size in &samples.scope.sizes {
        let mut times = [(Times::default(), Times::default()); 6];
        for &style in &samples.scope.styles {
            for seed in seeds(size) {
                let puzzle = minimal(seed, samples.scope.rules, size, style);
                let rated = rating(&solver, &puzzle).map_or(5, |rating| rating as usize);
                let (rate, solvable) = &mut times[rated];
                rate.add(fastest(|| {
                    black_box(rating(&solver, black_box(&puzzle)));
                }));
                solvable.add(fastest(|| {
                    black_box(solver.solvable(black_box(&puzzle)).is_ok());
                }));
            }
        }
        let ratings = Difficulty::ALL.map(Difficulty::name).into_iter();
        for (rating, (rate, solvable)) in ratings.chain(["unrated"]).zip(times) {
            if rate.count == 0 {
                continue;
            }
            let micros = |millis: f64| format!("{:.1}", 1e3 * millis);
            table.row(vec![
                board(size),
                String::from(rating),
                rate.count.to_string(),
                micros(rate.mean()),
                micros(millis(rate.longest)),
                micros(solvable.mean()),
                micros(millis(solvable.longest)),
            ]);
        }
    }
    let text = wrapped(
        "The logic solver alone, in microseconds, on the minimal puzzles of the same seeds in \
         all styles together, by their ratings: the mean and the longest time to rate a puzzle \
         with all its steps and their reasons (`solve_with_difficulty`), and to say no more \
         than whether the techniques solve it (`solvable`).",
    );
    format!("{text}\n{table}")
}

#[cfg(test)]
mod tests {
    use guchopa_generator::{GeneratorParams, Style};

    use super::*;
    use crate::making::TWO;

    #[test]
    fn a_puzzle_takes_the_time_of_an_attempt_divided_by_the_share() {
        let attempts = |reached| Attempts {
            request: GeneratorParams::new(TWO, 6),
            cap: Difficulty::Hard,
            rated: [10 - reached, 0, reached, 0, 0],
            longest: vec![10],
        };
        assert_eq!(per_puzzle(3.0, &attempts(2)), 15.0);
        assert_eq!(per_puzzle(3.0, &attempts(10)), 3.0);
        assert_eq!(per_puzzle(3.0, &attempts(0)), f64::INFINITY);
    }

    #[test]
    fn the_times_are_added_up() {
        let mut times = Times::default();
        assert_eq!(times.mean(), 0.0);
        times.add(Duration::from_millis(3));
        times.add(Duration::from_millis(1));
        assert_eq!(times.mean(), 2.0);
        assert_eq!(times.longest, Duration::from_millis(3));
        assert_eq!(printed(2.0), "2.00");
    }

    #[test]
    fn the_lines_against_the_table_are_told_apart_from_the_open_ones() {
        let name = |style: Style| style.to_string();
        assert_eq!(
            agreement(&[]),
            "The rule contradicts the capability table on no line."
        );
        let text = agreement(&[
            (None, name(Style::Mixed)),
            (Some(true), name(Style::Classic)),
        ]);
        assert_eq!(
            text,
            "**The rule contradicts the capability table** on classic. It is open on mixed."
        );
    }
}
