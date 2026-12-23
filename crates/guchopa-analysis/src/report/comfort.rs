//! What the comfort condition does to the easy and the medium puzzles.

use guchopa_core::Hands;
use guchopa_solver::logic::Difficulty;

use super::{first_seed, request_cells, shown};
use crate::markdown::{Align, NOTHING, Table, board, mean, percent, wrapped};
use crate::profile::Profile;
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
    let mut met = vec!["Puzzles", "Orders", "Boards per order"];
    // With three hands the share of the boards says how rare they are.
    let of_the_boards = scope.rules.hands == Hands::Three;
    if of_the_boards {
        met.push("Of the boards");
    }
    let mut orders = Table::new(numbers(&met));
    let mut stuck = 0;
    for comfort in samples.comfort() {
        let kinds = match &comfort.with {
            Some(with) => vec![(&comfort.without, "without"), (with, "with")],
            None => vec![(&comfort.without, NOTHING)],
        };
        for (played, with) in kinds {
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
            let bottlenecks = sum(&|one| one.orders.bottlenecks);
            other.push(mean(bottlenecks, all_orders));
            if of_the_boards {
                other.push(percent(bottlenecks, sum(&|one| one.orders.boards)));
            }
            orders.row(other);
            stuck += sum(&|one| one.orders.stuck);
        }
    }

    let (none_asked, does, boards) = match scope.rules.hands {
        Hands::Two => (
            "",
            "fills",
            " and the number of such boards on an average order",
        ),
        Hands::Three => (
            " The generator asks for nothing of this kind when it makes a hard puzzle, so the \
             lines for hard puzzles have a dash and are about the puzzles that it makes.",
            "does something to",
            " the number of such boards on an average order, and their share of all boards with \
             two or more empty cells",
        ),
    };
    let text = wrapped(&format!(
        "The generator sees to it that a puzzle is comfortable when it is asked for an easy or a \
         medium one: the givens open at least three cells, and on two ways through the puzzle, \
         the one that always takes the first deduction of the solver's order and the one that \
         always takes the last, no board leaves a single place to look. The lines *without* are \
         about the same requests with a removal that does not ask for it.{none_asked} The first \
         table shows what the condition costs and what it does to the start: the share of the \
         first attempts that reach the difficulty, the average numbers of given hands and of \
         signs, and the number of cells that the givens open, on average and at least. The \
         sample has {} for every line. {}",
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
         deduction {does} the same cells: the share of the puzzles on which at least one of the \
         orders met such a board, the share of all orders that did,{boards}. {stuck}",
        scope.amounts.orders,
    ));
    format!(
        "### Comfort\n\n{text}\n{}\n{more}\n{}\n{}",
        shown(&cost),
        shown(&orders),
        without_a_request(samples)
    )
}

/// The easy and the medium puzzles that nobody asked for: those among the
/// puzzles that were made without a difficulty, which the generator does
/// not hold to the condition.
fn without_a_request(samples: &Samples<'_>) -> String {
    let mut table = Table::new([
        ("Size", Align::Left),
        ("Style", Align::Left),
        ("Rating", Align::Left),
        ("Puzzles", Align::Right),
        ("Not comfortable", Align::Right),
        ("Fewer than three cells", Align::Right),
    ]);
    for made in samples.generated() {
        if made.request.difficulty.is_some() {
            continue;
        }
        for rating in [Difficulty::Easy, Difficulty::Medium] {
            let puzzles = made.having(|profile| profile.rating == Some(rating));
            let lacking = |lacks: &dyn Fn(&Profile) -> bool| {
                let lacking =
                    made.having(|profile| profile.rating == Some(rating) && lacks(profile));
                percent(lacking, puzzles)
            };
            table.row(vec![
                board(made.request.size),
                made.request.style.to_string(),
                rating.to_string(),
                puzzles.to_string(),
                lacking(&|profile| !profile.comfortable),
                lacking(&|profile| profile.path.first < 3),
            ]);
        }
    }
    let scope = samples.scope;
    let cap = match scope.rules.hands {
        Hands::Two => "the cap master, which does not ask for comfort,",
        Hands::Three => {
            "the last difficulty of its line in the capability table, which does not ask for \
             comfort where it is above medium,"
        }
    };
    let text = wrapped(&format!(
        "A puzzle that is made without a difficulty is made under {cap} and its rating can be \
         easy or medium all the same. The third table \
         shows how many of {} for every size and style have these ratings, and how many of them \
         are not comfortable for the techniques up to their rating: the share of those that \
         fail the condition in any of its parts, and of those whose givens open fewer than \
         three cells.",
        scope.amounts.puzzles.describe(&scope.sizes, "puzzles"),
    ));
    format!("{text}\n{}", shown(&table))
}
