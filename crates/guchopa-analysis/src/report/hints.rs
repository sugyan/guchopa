//! What the hints of the three-hand game are worth when they read the notes
//! and when they do not, and what they do after moves of the player.

use super::{first_seed, request_cells, shown};
use crate::games::ENTRIES;
use crate::markdown::{Align, Table, mean, percent, wrapped};
use crate::samples::Samples;

/// Makes the part of the report.
pub fn part(samples: &Samples<'_>) -> String {
    let scope = samples.scope;
    let hinted = samples.hinted();
    let table = |numbers: &[&'static str]| {
        let names = ["Size", "Style", "Difficulty"].map(|name| (name, Align::Left));
        let numbers = numbers.iter().map(|&name| (name, Align::Right));
        Table::new(names.into_iter().chain(numbers))
    };

    let mut alone = table(&[
        "Games",
        "Hints",
        "Notes: as rated",
        "Notes: above",
        "Cells: as rated",
        "Cells: above",
        "Cells: stuck",
    ]);
    let mut entries = table(&["Entries", "Games", "Hints", "Above", "Last resort", "Stuck"]);
    for hinted in &hinted {
        let [notes, cells] = &hinted.alone;
        // The text says that no game with the hints of the solver ended so.
        assert_eq!(notes.stuck, 0, "{:?}", hinted.request);
        let mut row = request_cells(&hinted.request);
        row.extend([notes.games.to_string(), mean(notes.hints, notes.games)]);
        for followed in [notes, cells] {
            row.push(percent(followed.on_the_path, followed.games));
            row.push(followed.above.to_string());
        }
        row.push(cells.stuck.to_string());
        alone.row(row);
        for (percent, followed) in ENTRIES.iter().zip(&hinted.with_entries) {
            let mut row = request_cells(&hinted.request);
            row.extend([
                format!("{percent} %"),
                followed.games.to_string(),
                mean(followed.hints, followed.games),
                followed.above.to_string(),
                followed.last_resort.to_string(),
                followed.stuck.to_string(),
            ]);
            entries.row(row);
        }
    }

    let text = wrapped(&format!(
        "A step can rule a hand out without filling a cell, and the filled cells of a board do \
         not tell whether the player knows it already. A hint reads that off the notes: the \
         eliminations of the solver's own way through the puzzle that the notes show hold from \
         the start. The first table is about games with hints alone, one on each of {} for every \
         line, in which the player writes down what a hint rules out. *Hints* is the average \
         number of hints in a game of the solver. *As rated* is the share of the games whose \
         hints are the steps of the rating one by one, and *Above* the number of games with a \
         hint that is harder than the puzzle: one of a higher tier than the rating. On a \
         master puzzle no hint can be that, however long its what-if is. The columns under *Notes* \
         are about the hints of the solver. Those under *Cells* are about hints that start from \
         the filled cells alone and only leave out a step that the notes show already. *Stuck* is \
         the number of games with these hints that ended on a board without one. None of the \
         games under *Notes* did. {}",
        scope.amounts.puzzles.describe(&scope.sizes, "puzzles"),
        first_seed(scope),
    ));
    // The player only plays puzzles that are there.
    let played = scope.amounts.played.min(scope.amounts.puzzles);
    let more = wrapped(&format!(
        "The second table is about games on the expert and the master puzzles in which the player \
         also makes moves without a hint: on the given share of the turns, an empty cell that is \
         drawn at random gets its right hand. The hints are those of the solver. There are {} \
         games on each of the first {} of every line. *Above* counts the games with a hint that is \
         harder than the puzzle, as before. *Last resort* counts those with a hint for a board on \
         which the solver, with what a hint reads off the notes, has no step: a what-if for a hand \
         that the board and the notes rule out already. *Stuck* counts those that came to a board \
         without a hint.",
        scope.amounts.orders,
        played.describe(&scope.sizes, "puzzles"),
    ));
    format!(
        "### Hints\n\n{text}\n{}\n{more}\n{}",
        shown(&alone),
        shown(&entries)
    )
}
