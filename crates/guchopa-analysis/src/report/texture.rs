//! What a puzzle of each difficulty is like: its clues, its steps and the
//! places to look on the way.

use super::{first_seed, request_cells, shown};
use crate::markdown::{Align, NOTHING, Table, mean, wrapped};
use crate::profile::Profile;
use crate::samples::{Generated, Samples};

/// Makes the part of the report.
pub fn part(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let mut table = table(["Size", "Style", "Difficulty"]);
    for made in samples.generated() {
        let mut row = request_cells(&made.request);
        row.extend(cells(made));
        table.row(row);
    }
    let text = wrapped(&format!(
        "The puzzles of `generate`: how many hands and signs they give, on average and with the \
         smallest and the largest number, how many steps the solver makes, and how many of them \
         are of the tier of the rating. The last four columns are about the boards on the path \
         of the solver with two or more empty cells. The *width* of a board is the number of \
         cells that at least one deduction fills, up to the tier of the rating and without the \
         what-if, so it is zero where only a what-if goes on. The columns show the average width \
         of the givens and of all boards, the smallest width on the way as an average over the \
         puzzles, and the number of boards in a puzzle with a single place to look, on which \
         every deduction fills the same cells. The sample has {} for every line, and the lines \
         for *any* difficulty are about puzzles that were made without one. {}",
        scope.amounts.puzzles.describe(&scope.sizes, "puzzles"),
        first_seed(scope),
    ));
    format!("### Texture\n\n{text}\n{}", shown(&table))
}

/// The table without a row. `names` are the columns in front of the
/// numbers.
pub fn table<const N: usize>(names: [&str; N]) -> Table {
    let names = names.map(|name| (name, Align::Left));
    let numbers = [
        "Givens",
        "Signs",
        "Steps",
        "Of the tier",
        "Width: givens",
        "All boards",
        "Smallest",
        "Single places",
    ];
    Table::new(
        names
            .into_iter()
            .chain(numbers.map(|name| (name, Align::Right))),
    )
}

/// The numbers of a row.
fn cells(made: &Generated) -> Vec<String> {
    let range = |number: &dyn Fn(&Profile) -> u64| {
        let all = made.puzzles.iter().map(|(_, profile)| number(profile));
        let (Some(least), Some(most)) = (all.clone().min(), all.clone().max()) else {
            return String::from(NOTHING);
        };
        format!("{} ({least}–{most})", mean(all.sum(), made.count()))
    };
    let average = |number: &dyn Fn(&Profile) -> u64| mean(made.sum(number), made.count());
    let boards = made.sum(|profile| profile.path.boards);
    vec![
        range(&|profile| profile.givens),
        range(&|profile| profile.signs),
        average(&Profile::all_steps),
        average(&Profile::steps_of_the_tier),
        average(&|profile| profile.path.first),
        mean(made.sum(|profile| profile.path.widths), boards),
        average(&|profile| profile.path.least),
        average(&|profile| profile.path.single),
    ]
}
