//! What would move in the puzzles of the three-hand game if a technique stood
//! on another rung of the ladder.

use guchopa_solver::logic::{Difficulty, Technique};

use super::shown;
use crate::markdown::{Align, Table, board, percent, wrapped};
use crate::profile::Taken;
use crate::rungs::Rung;
use crate::samples::{Generated, Moved, Samples};

/// The numbers of signs that have a column of their own.
const SIGNS: [usize; 3] = [2, 3, 4];

/// Makes the three tables.
pub fn part(samples: &Samples<'_>) -> String {
    let moved = samples.moved();
    let all: Vec<(&Generated, &Moved)> = samples.generated().iter().zip(&moved).collect();
    let of = |difficulty: Difficulty| {
        let all = all.iter().copied();
        let asked = all.filter(|(made, _)| made.request.difficulty == Some(difficulty));
        asked.collect::<Vec<_>>()
    };
    let (easy, hard) = (of(Difficulty::Easy), of(Difficulty::Hard));
    let text = wrapped(
        "The solver has one ladder. The next three tables count, in the same puzzles, what would \
         move if a technique stood on another rung of it. They do not tell what a generator with \
         the other ladder would make, because its removal would go as far as that ladder allows.",
    );
    let largest = samples.scope.sizes.iter().max().copied().unwrap_or(0);
    [
        text,
        last_places(&easy, usize::from(largest / 3)),
        chained(&hard),
        line_counts(&hard),
    ]
    .join("\n")
}

/// The first columns of a table with some more.
fn table(numbers: impl IntoIterator<Item = String>) -> Table {
    let names = ["Size", "Style"].map(|name| (String::from(name), Align::Left));
    let steps = [(String::from("Steps"), Align::Right)];
    let numbers = numbers.into_iter().map(|name| (name, Align::Right));
    Table::new(names.into_iter().chain(steps).chain(numbers))
}

/// The steps of one kind in the puzzles of a request.
struct Counted<'a> {
    made: &'a Generated,
    steps: Vec<Taken>,
}

impl<'a> Counted<'a> {
    /// The steps that are of the kind.
    fn of(made: &'a Generated, is_one: impl Fn(&Taken) -> bool) -> Counted<'a> {
        let steps = made.profiles().flat_map(|profile| &profile.steps).copied();
        Counted {
            made,
            steps: steps.filter(is_one).collect(),
        }
    }

    /// The start of a row, with their number.
    fn row(&self) -> Vec<String> {
        let request = &self.made.request;
        vec![
            board(request.size),
            request.style.to_string(),
            self.steps.len().to_string(),
        ]
    }

    /// The share of those among them that have a property.
    fn share(&self, property: impl Fn(&Taken) -> bool) -> String {
        let having = self.steps.iter().filter(|&step| property(step)).count();
        percent(having as u64, self.steps.len() as u64)
    }
}

/// The number of the puzzles that are solved with another place of a
/// technique.
fn solved(moved: &Moved, rung: Rung) -> u64 {
    let mut places = moved.solved.iter();
    let found = places.find(|(place, _)| *place == rung);
    found.expect("the place is looked at").1
}

/// The `last-place` steps of the easy puzzles by the cells that they fill.
fn last_places(easy: &[(&Generated, &Moved)], most: usize) -> String {
    let filled = (1..=most).map(|cells| cells.to_string());
    let shares = ["Puzzles", "Not easy"].map(String::from);
    let mut table = table(filled.chain(shares));
    let is_last_place = |step: &Taken| step.technique == Technique::LastPlace;
    for &(made, moved) in easy {
        let steps = Counted::of(made, is_last_place);
        let mut cells = steps.row();
        cells.extend((1..=most).map(|cells| steps.share(|step| step.fills == cells)));
        let several = |step: &Taken| is_last_place(step) && step.fills > 1;
        let puzzles = made.having(|profile| profile.steps_with(several) > 0);
        cells.push(percent(puzzles, made.count()));
        let still_easy = solved(moved, Rung::SinglePlaces);
        cells.push(percent(moved.puzzles - still_easy, moved.puzzles));
        table.row(cells);
    }
    let text = wrapped(&format!(
        "A `{}` puts a hand into every cell of a line that is left for it, which can be one cell \
         or several at once. The first table is about these steps in the easy puzzles, by the \
         number of cells that they fill. *Puzzles* is the share of the easy puzzles with a step \
         for several cells. *Not easy* is the share of the easy puzzles that would not be easy \
         without such steps: the other steps of the easy tier, followed as far as they go, leave \
         cells empty.",
        Technique::LastPlace,
    ));
    format!("{text}\n{}", shown(&table))
}

/// The `chained-` steps of the hard puzzles by the signs that they look
/// through.
fn chained(hard: &[(&Generated, &Moved)]) -> String {
    let signs = SIGNS.map(|signs| format!("{signs} signs"));
    let more = [
        "More",
        "Medium with 2",
        "Medium with 3",
        "Medium with any number",
    ];
    let mut table = table(signs.into_iter().chain(more.map(String::from)));
    for &(made, moved) in hard {
        let forms = [Technique::ChainedLastHand, Technique::ChainedLastPlace];
        let steps = Counted::of(made, |step| forms.contains(&step.technique));
        let mut cells = steps.row();
        cells.extend(SIGNS.map(|signs| steps.share(|step| step.reach == signs)));
        cells.push(steps.share(|step| step.reach > SIGNS[SIGNS.len() - 1]));
        cells.extend(
            [2, 3, usize::MAX].map(|most| percent(solved(moved, Rung::Reach(most)), moved.puzzles)),
        );
        table.row(cells);
    }
    let text = wrapped(&format!(
        "The techniques of the medium tier look through one sign. The second table is about the steps \
         of `{}` and `{}` in the hard puzzles, which look through more: the shares of the steps \
         by the largest number of signs that one of their exclusions looks through. The last \
         three columns are the shares of the hard puzzles that would be medium if the techniques \
         of that tier looked through up to two signs, up to three, or any number.",
        Technique::ChainedLastHand,
        Technique::ChainedLastPlace,
    ));
    format!("{text}\n{}", shown(&table))
}

/// The `line-count` steps of the hard puzzles by what they do.
fn line_counts(hard: &[(&Generated, &Moved)]) -> String {
    let names = ["Only fill", "Do both", "Only rule out", "Puzzles", "Medium"];
    let mut table = table(names.map(String::from));
    let is_count = |step: &Taken| step.technique == Technique::LineCount;
    for &(made, moved) in hard {
        let steps = Counted::of(made, is_count);
        let mut cells = steps.row();
        cells.extend([
            steps.share(|step| step.rules_out == 0),
            steps.share(|step| step.fills > 0 && step.rules_out > 0),
            steps.share(|step| step.fills == 0),
        ]);
        let only_fills = |step: &Taken| is_count(step) && step.rules_out == 0;
        let puzzles = made.having(|profile| profile.steps_with(only_fills) > 0);
        cells.push(percent(puzzles, made.count()));
        let medium = solved(moved, Rung::FillingCount);
        cells.push(percent(medium, moved.puzzles));
        table.row(cells);
    }
    let text = wrapped(&format!(
        "A `{}` can fill cells, rule hands out in cells that stay empty, or do both. The third table \
         is about its steps in the hard puzzles. *Puzzles* is the share of the hard puzzles \
         with a step that only fills cells. *Medium* is the share of the hard puzzles that would \
         be medium if such a step were: with it, the steps up to the medium tier fill the whole \
         board.",
        Technique::LineCount,
    ));
    format!("{text}\n{}", shown(&table))
}
