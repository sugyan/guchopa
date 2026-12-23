//! How often an attempt of the generator reaches each difficulty, next to
//! the capability table.

use guchopa_core::Hands;
use guchopa_generator::{GeneratorParams, MAX_WHAT_IF_STEPS};
use guchopa_solver::logic::{Difficulty, LogicConfig, Technique};

use super::{first_seed, request_cells, yes_or_no};
use crate::markdown::{Align, NOTHING, Table, board, enumerated, mean, percent, wrapped};
use crate::rule::{SHARE, is_enough, is_held_back};
use crate::samples::{Attempts, Generated, Samples};

/// Makes the part of the report.
pub fn part(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let share = format!("{SHARE} % or more");
    let mut columns = vec![
        ("Size", Align::Left),
        ("Style", Align::Left),
        ("Difficulty", Align::Left),
        ("Reached", Align::Right),
    ];
    columns.extend(Difficulty::ALL.map(|tier| (tier.name(), Align::Right)));
    columns.extend([
        (share.as_str(), Align::Left),
        ("Listed", Align::Left),
        ("Attempts", Align::Right),
        ("Most", Align::Right),
    ]);
    let mut table = Table::new(columns);
    let all = samples.attempts();
    let generated = samples.generated();
    for attempts in all {
        let mut row = request_cells(&attempts.request);
        row.push(percent(attempts.reached(), attempts.all()));
        row.extend(attempts.rated.map(|count| count.to_string()));
        row.push(yes_or_no(is_enough(attempts.reached(), attempts.all())));
        row.push(yes_or_no(attempts.request.is_offered()));
        let made = generated
            .iter()
            .find(|made| made.request == attempts.request);
        row.extend(made.map_or_else(|| [NOTHING; 2].map(String::from), attempts_of));
        table.row(row);
    }

    let conditions = match scope.rules.hands {
        Hands::Two => String::new(),
        Hands::Three => format!(
            " Under the cap expert a puzzle needs at most {MAX_WHAT_IF_STEPS} steps of `{}`. \
             Nothing of that kind is asked under the cap master, which the generator never \
             uses in this game.",
            Technique::WhatIfShort
        ),
    };
    let text = wrapped(&format!(
        "An attempt of the generator draws a full board and takes clues away under the \
         difficulty that was asked for as the cap; it reaches the difficulty when the solver \
         rates the puzzle with it, and otherwise the puzzle is easier.{conditions} Every line \
         shows how the first attempts of {} are rated, and the share of them that reaches the \
         difficulty. The rule of the capability table asks for a share of at least {SHARE} %; its \
         other part, the time per puzzle, depends on the machine and has its own table. *Listed* \
         tells whether the capability table has the difficulty. For a listed one, the last two \
         columns show how many attempts `generate` makes for a puzzle, on average and at most, \
         over {}. {}",
        scope.amounts.attempts.describe(&scope.sizes, "seeds"),
        scope.amounts.puzzles.describe(&scope.sizes, "seeds"),
        first_seed(scope),
    ));
    let mut part = format!("### Yield of every difficulty\n\n{text}\n{table}");
    part.push('\n');
    part += &wrapped(&agreement(all));
    if let Some(failures) = failures(generated) {
        part.push('\n');
        part += &wrapped(&failures);
    }
    part += &format!("\n{}", masters(all, scope.rules.hands));
    part
}

/// The values of `short_chain` that the table on master puzzles compares.
const SHORT_CHAINS: [u8; 4] = [3, 4, 5, 6];

/// How many of the attempts under the cap `master` would be rated with it
/// under other values of `short_chain`.
///
/// The solver takes the shortest chain that a board has, whatever it is
/// called, and the removal under this cap allows every chain up to
/// `long_chain`, and any number of them. So the limit decides nothing but
/// the rating: the puzzle is a master puzzle when its longest chain is
/// longer.
fn masters(all: &[Attempts], hands: Hands) -> String {
    let limits = LogicConfig::default();
    let columns = SHORT_CHAINS.map(|limit| (format!("`short_chain` {limit}"), Align::Right));
    let mut table = Table::new(
        ["Size", "Style"]
            .map(|name| (String::from(name), Align::Left))
            .into_iter()
            .chain(columns),
    );
    for attempts in all.iter().filter(|made| made.cap == Difficulty::Master) {
        let request = &attempts.request;
        let mut row = vec![board(request.size), request.style.to_string()];
        row.extend(SHORT_CHAINS.map(|limit| {
            let master = attempts.with_longer_chain(limit);
            percent(master, attempts.all())
        }));
        table.row(row);
    }
    let (every_chain, length) = match hands {
        Hands::Two => (
            format!("every chain of at most {} deductions", limits.long_chain),
            "",
        ),
        Hands::Three => (
            format!("every chain of a length up to {}", limits.long_chain),
            " The length of a chain is the number of its deductions, and one more when it ends in \
             a cell without a hand or in a line without enough places for a hand.",
        ),
    };
    let text = wrapped(&format!(
        "The limit `short_chain` moves the border between expert and master. It is {} now, and \
         it changes nothing about the puzzles that are made under the cap master, for which \
         {every_chain} will do: it only decides which of them are rated master, namely those \
         with a longer chain.{length} The table shows the share of the same attempts under this \
         cap that other values of the limit would leave there.",
        limits.short_chain,
    ));
    format!("{text}\n{table}")
}

/// The mean and the largest number of attempts of `generate`.
fn attempts_of(made: &Generated) -> [String; 2] {
    let attempts = made.puzzles.iter().map(|puzzle| puzzle.attempts);
    let most = attempts.clone().max();
    [
        mean(attempts.sum(), made.count()),
        most.map_or_else(|| String::from(NOTHING), |most| most.to_string()),
    ]
}

/// Where the shares and the capability table do not say the same, in words.
fn agreement(all: &[Attempts]) -> String {
    let is_enough = |attempts: &Attempts| is_enough(attempts.reached(), attempts.all());
    let held_back = |attempts: &Attempts| is_held_back(attempts.request.rules, attempts.cap);
    // The table has a line for the size and the style.
    let has_line = |attempts: &Attempts| {
        let any = GeneratorParams {
            difficulty: None,
            ..attempts.request
        };
        any.is_offered()
    };
    let named = |chosen: &dyn Fn(&Attempts) -> bool| -> Vec<String> {
        let chosen = all.iter().filter(|&attempts| chosen(attempts));
        chosen
            .map(|attempts| {
                let share = percent(attempts.reached(), attempts.all());
                format!("{} ({share})", name_of(&attempts.request))
            })
            .collect()
    };
    let rare = named(&|attempts| attempts.request.is_offered() && !is_enough(attempts));
    let left_out = named(&|attempts| {
        has_line(attempts)
            && !attempts.request.is_offered()
            && !held_back(attempts)
            && is_enough(attempts)
    });

    let mut text = if rare.is_empty() {
        format!("Every listed difficulty is reached by at least {SHARE} % of the attempts.")
    } else {
        format!(
            "**Listed although fewer than {SHARE} % of the attempts reach it:** {}.",
            enumerated(&rare)
        )
    };
    text += &if left_out.is_empty() {
        format!(" No difficulty that {SHARE} % of the attempts or more reach is left out.")
    } else {
        format!(
            " Reached by at least {SHARE} % and left out all the same, for which only the time \
             can be the reason: {}.",
            enumerated(&left_out)
        )
    };
    if all.iter().any(held_back) {
        text += " This does not count the difficulty master, which the game holds back whatever \
                 its share is.";
    }
    if !all.iter().all(has_line) {
        text += " This does not count the sizes and the styles that the capability table does \
                 not have at all.";
    }
    text
}

/// A request in words, such as `6x6 mixed hard`.
pub fn name_of(request: &GeneratorParams) -> String {
    let GeneratorParams {
        size,
        style,
        difficulty,
        ..
    } = *request;
    let difficulty = difficulty.map_or("any", Difficulty::name);
    format!("{} {style} {difficulty}", board(size))
}

/// The requests that ran out of attempts, in words, if there are any.
fn failures(all: &[Generated]) -> Option<String> {
    let failed: Vec<String> = all
        .iter()
        .filter(|made| made.count() < made.seeds)
        .map(|made| {
            let (failed, seeds) = (made.seeds - made.count(), made.seeds);
            format!("{} ({failed} of {seeds})", name_of(&made.request))
        })
        .collect();
    (!failed.is_empty()).then(|| {
        format!(
            "**Requests that ran out of attempts** and are left out: {}.",
            enumerated(&failed)
        )
    })
}

#[cfg(test)]
mod tests {
    use guchopa_core::Rules;
    use guchopa_generator::Style;

    use super::*;
    use crate::making::{THREE, TWO};

    /// A hundred attempts of the two-hand game, of which `reached` have the
    /// difficulty.
    fn attempts(size: u8, style: Style, cap: Difficulty, reached: u64) -> Attempts {
        attempts_at(TWO, size, style, cap, reached)
    }

    /// The same for either game.
    fn attempts_at(
        rules: Rules,
        size: u8,
        style: Style,
        cap: Difficulty,
        reached: u64,
    ) -> Attempts {
        let mut rated = [0; 5];
        rated[Difficulty::Easy as usize] = 100 - reached;
        rated[cap as usize] += reached;
        Attempts {
            request: GeneratorParams {
                rules,
                size,
                style,
                difficulty: Some(cap),
            },
            cap,
            rated,
            longest: vec![100],
        }
    }

    #[test]
    fn the_masters_are_the_attempts_with_a_chain_beyond_the_limit() {
        let mut master = attempts(6, Style::Mixed, Difficulty::Master, 30);
        // Thirty attempts without a what-if, forty with a chain of three
        // deductions, twenty with one of five and ten with one of seven.
        master.longest = vec![30, 0, 0, 40, 0, 20, 0, 10];
        assert_eq!(
            [2, 3, 4, 5, 6, 7].map(|limit| master.with_longer_chain(limit)),
            [70, 30, 30, 10, 10, 0]
        );
        let hard = attempts(6, Style::Mixed, Difficulty::Hard, 50);
        let text = masters(&[hard, master], Hands::Two);
        let rows = text.lines().filter(|line| line.starts_with("| 6x6"));
        let cells: Vec<&str> = rows.flat_map(|row| row.split('|').map(str::trim)).collect();
        assert_eq!(
            cells,
            [
                "", "6x6", "mixed", "30.0 %", "30.0 %", "10.0 %", "10.0 %", ""
            ]
        );
    }

    #[test]
    fn the_lines_on_which_the_share_and_the_table_differ_are_named() {
        let fine = [
            attempts(6, Style::Mixed, Difficulty::Hard, 5),
            attempts(6, Style::Classic, Difficulty::Hard, 4),
        ];
        assert_eq!(
            agreement(&fine),
            "Every listed difficulty is reached by at least 5 % of the attempts. No difficulty \
             that 5 % of the attempts or more reach is left out."
        );
        let differing = [
            attempts(6, Style::Mixed, Difficulty::Hard, 4),
            attempts(6, Style::Classic, Difficulty::Hard, 5),
        ];
        assert_eq!(
            agreement(&differing),
            "**Listed although fewer than 5 % of the attempts reach it:** 6x6 mixed hard \
             (4.0 %). Reached by at least 5 % and left out all the same, for which only the \
             time can be the reason: 6x6 classic hard (5.0 %)."
        );
    }

    #[test]
    fn a_difficulty_that_a_game_holds_back_is_no_difference() {
        let master = Difficulty::Master;
        let held_back = attempts_at(THREE, 6, Style::Mixed, master, 50);
        let hard = attempts_at(THREE, 6, Style::Classic, Difficulty::Hard, 50);
        let text = agreement(&[held_back, hard]);
        assert!(text.ends_with("whatever its share is."), "{text}");
        assert!(
            text.contains("reason: 6x6 classic hard (50.0 %)."),
            "{text}"
        );
        assert!(!text.contains("mixed"), "{text}");
        // The two-hand game holds nothing back.
        let text = agreement(&[attempts(4, Style::Mixed, master, 50)]);
        assert!(
            text.contains("reason: 4x4 mixed master (50.0 %)."),
            "{text}"
        );
        assert!(!text.contains("holds back"), "{text}");
    }

    #[test]
    fn a_size_that_is_not_offered_is_no_difference() {
        let text = agreement(&[attempts(10, Style::Mixed, Difficulty::Hard, 50)]);
        assert!(text.contains("No difficulty"), "{text}");
        assert!(text.contains("does not have at all"), "{text}");
    }
}
