//! How often an attempt of the generator reaches each difficulty, next to
//! the capability table.

use guchopa_generator::GeneratorParams;
use guchopa_solver::logic::Difficulty;

use super::{first_seed, request_cells, yes_or_no};
use crate::markdown::{Align, NOTHING, Table, board, enumerated, mean, percent, wrapped};
use crate::rule::{SHARE, is_enough};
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
    for attempts in samples.attempts() {
        let mut row = request_cells(&attempts.request);
        row.push(percent(attempts.reached(), attempts.all()));
        row.extend(attempts.rated.map(|count| count.to_string()));
        row.push(yes_or_no(is_enough(attempts.reached(), attempts.all())));
        row.push(yes_or_no(attempts.request.is_offered()));
        let mut made = samples.generated().iter();
        let made = made.find(|made| made.request == attempts.request);
        row.extend(made.map_or_else(|| [NOTHING; 2].map(String::from), attempts_of));
        table.row(row);
    }

    let text = wrapped(&format!(
        "An attempt of the generator draws a full board and takes clues away under the \
         difficulty that was asked for as the cap; it reaches the difficulty when the solver \
         rates the puzzle with it, and otherwise the puzzle is easier. Every line shows how the \
         first attempts of {} are rated, and the share of them that reaches the difficulty. The \
         rule of the capability table asks for a share of at least {SHARE} %; its other part, \
         the time per puzzle, depends on the machine and has its own table. *Listed* tells \
         whether the capability table has the difficulty. For a listed one, the last two columns \
         show how many attempts `generate` makes for a puzzle, on average and at most, over {}. \
         {}",
        scope.amounts.attempts.describe(&scope.sizes, "seeds"),
        scope.amounts.puzzles.describe(&scope.sizes, "seeds"),
        first_seed(scope),
    ));
    let mut part = format!("### Yield of every difficulty\n\n{text}\n{table}");
    part.push('\n');
    part += &wrapped(&agreement(samples.attempts()));
    if let Some(failures) = failures(samples.generated()) {
        part.push('\n');
        part += &wrapped(&failures);
    }
    part
}

/// The mean and the largest number of attempts of `generate`.
fn attempts_of(made: &Generated) -> [String; 2] {
    let attempts = || made.puzzles.iter().map(|&(attempts, _)| attempts);
    let most = attempts().max();
    [
        mean(attempts().sum(), made.count()),
        most.map_or_else(|| String::from(NOTHING), |most| most.to_string()),
    ]
}

/// Where the shares and the capability table do not say the same, in words.
fn agreement(all: &[Attempts]) -> String {
    let is_enough = |attempts: &Attempts| is_enough(attempts.reached(), attempts.all());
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
        has_line(attempts) && !attempts.request.is_offered() && is_enough(attempts)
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
    use guchopa_generator::Style;

    use super::*;
    use crate::making::TWO;

    /// A hundred attempts, of which `reached` have the difficulty.
    fn attempts(size: u8, style: Style, cap: Difficulty, reached: u64) -> Attempts {
        let mut rated = [0; 5];
        rated[Difficulty::Easy as usize] = 100 - reached;
        rated[cap as usize] += reached;
        Attempts {
            request: GeneratorParams {
                rules: TWO,
                size,
                style,
                difficulty: Some(cap),
            },
            cap,
            rated,
        }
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
    fn a_size_that_is_not_offered_is_no_difference() {
        let text = agreement(&[attempts(10, Style::Mixed, Difficulty::Hard, 50)]);
        assert!(text.contains("No difficulty"), "{text}");
        assert!(text.contains("does not have at all"), "{text}");
    }
}
