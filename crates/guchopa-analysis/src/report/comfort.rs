//! What the comfort condition does to the easy and the medium puzzles.

use super::{first_seed, request_cells, shown};
use crate::markdown::{Align, NOTHING, Table, mean, percent, wrapped};
use crate::samples::{Played, Samples};

/// Makes the part of the report.
pub fn part(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let names = [
        ("Size", Align::Left),
        ("Style", Align::Left),
        ("Difficulty", Align::Left),
        ("Comfort", Align::Left),
    ];
    let numbers = |numbers: &[&'static str]| -> Vec<(&'static str, Align)> {
        let numbers = numbers.iter().map(|&name| (name, Align::Right));
        names.into_iter().chain(numbers).collect()
    };
    let mut cost = Table::new(numbers(&["Reached", "Givens", "Signs", "Opened", "Least"]));
    let mut orders = Table::new(numbers(&["Puzzles", "Orders", "Boards per order"]));
    let mut stuck = 0;
    for comfort in samples.comfort() {
        for (played, with) in [(&comfort.without, "without"), (&comfort.with, "with")] {
            let puzzles = played.len() as u64;
            let sum = |number: &dyn Fn(&Played) -> u64| played.iter().map(number).sum::<u64>();
            let mut row = request_cells(&comfort.request);
            row.push(String::from(with));
            let mut other = row.clone();

            row.push(percent(sum(&|one| u64::from(one.first_attempt)), puzzles));
            row.push(mean(sum(&|one| one.givens), puzzles));
            row.push(mean(sum(&|one| one.signs), puzzles));
            row.push(mean(sum(&|one| one.orders.opened), puzzles));
            let least = played.iter().map(|one| one.orders.opened).min();
            row.push(least.map_or_else(|| String::from(NOTHING), |least| least.to_string()));
            cost.row(row);

            let all_orders = sum(&|one| one.orders.played);
            let narrow = sum(&|one| u64::from(one.orders.narrow > 0));
            other.push(percent(narrow, puzzles));
            other.push(percent(sum(&|one| one.orders.narrow), all_orders));
            other.push(mean(sum(&|one| one.orders.bottlenecks), all_orders));
            orders.row(other);
            stuck += sum(&|one| one.orders.stuck);
        }
    }

    let text = wrapped(&format!(
        "The generator asks its easy and its medium puzzles to be comfortable: the givens open \
         at least three cells, and on two ways through the puzzle, the one that always takes \
         the first deduction of the solver's order and the one that always takes the last, no \
         board leaves a single place to look. The lines *without* are about the same requests \
         with a removal that does not ask for it. The first table shows what the condition \
         costs and what it does to the start: the share of the first attempts that reach the \
         difficulty, the average numbers of given hands and of signs, and the number of cells \
         that the givens open, on average and at least. The sample has {} for every line. {}",
        scope.amounts.played.describe(&scope.sizes, "puzzles"),
        first_seed(scope),
    ));
    let stuck = match stuck {
        0 => String::from("No order came to a board on which no deduction was left."),
        1 => String::from("One order ended on a board on which no deduction was left."),
        _ => format!("{stuck} orders ended on a board on which no deduction was left."),
    };
    let more = wrapped(&format!(
        "The condition speaks of two orders of play and promises nothing for the others. The \
         second table shows what is left for a player who takes the deductions as they come: \
         each of these puzzles was played {} times, and every time the next deduction was drawn \
         from all that the board had, up to the techniques of the difficulty. It counts the \
         boards with two or more empty cells and a single place to look, which means that every \
         deduction fills the same cells: the share of the puzzles on which at least one of the \
         orders met such a board, the share of all orders that did, and the number of such \
         boards on an average order. {stuck}",
        scope.amounts.orders,
    ));
    format!(
        "### Comfort\n\n{text}\n{}\n{more}\n{}",
        shown(&cost),
        shown(&orders)
    )
}
