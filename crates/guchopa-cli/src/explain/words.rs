//! The names of cells and lines and the small words that the texts of both
//! games are made of.
//!
//! Rows, columns and the cells of a line are counted from 1.

use guchopa_core::{Cell, Dir, Edge, Hand, Line, Puzzle, Sign};

/// `row` or `column`.
pub(super) fn noun(line: Line) -> &'static str {
    match line {
        Line::Row(_) => "row",
        Line::Col(_) => "column",
    }
}

/// What tells the cells of `line` apart: `column` in a row, `row` in a
/// column.
pub(super) fn cross_noun(line: Line) -> &'static str {
    match line {
        Line::Row(_) => "column",
        Line::Col(_) => "row",
    }
}

/// `row 2` or `column 3`.
pub(super) fn line_name(line: Line) -> String {
    let (Line::Row(index) | Line::Col(index)) = line;
    format!("{} {}", noun(line), usize::from(index) + 1)
}

/// `row 2, column 3`.
pub(super) fn cell_name(cell: Cell) -> String {
    let (row, col) = (usize::from(cell.row) + 1, usize::from(cell.col) + 1);
    format!("row {row}, column {col}")
}

/// The number that tells `cell` apart in `line`, counted from 1.
pub(super) fn number_in(line: Line, cell: Cell) -> usize {
    let index = match line {
        Line::Row(_) => cell.col,
        Line::Col(_) => cell.row,
    };
    usize::from(index) + 1
}

/// Cells of `line` by what tells them apart: `column 4`, `columns 4 and
/// 5` or `rows 1, 2 and 6`.
pub(super) fn places(line: Line, cells: &[Cell]) -> String {
    let numbers: Vec<String> = cells
        .iter()
        .map(|&cell| number_in(line, cell).to_string())
        .collect();
    let plural = if numbers.len() == 1 { "" } else { "s" };
    format!("{}{plural} {}", cross_noun(line), listed(&numbers))
}

/// Neighbouring cells of `line` from `first` to `last`: `columns 3 to 5`.
pub(super) fn span(line: Line, first: Cell, last: Cell) -> String {
    format!(
        "{}s {} to {}",
        cross_noun(line),
        number_in(line, first),
        number_in(line, last)
    )
}

/// Neighbouring cells of `line`: `column 3`, `columns 3 and 4` or `columns 3 to
/// 5`.
pub(super) fn group_places(line: Line, cells: &[Cell]) -> String {
    match cells {
        [first, _, .., last] => span(line, *first, *last),
        _ => places(line, cells),
    }
}

/// The two cells of an edge.
pub(super) fn ends(edge: Edge) -> [Cell; 2] {
    [edge.first(), edge.second()]
}

/// The mark of `sign` in the text format, on an edge in the direction
/// `dir`: a sign that names the winner is open towards it.
pub(super) fn symbol(sign: Sign, dir: Dir) -> &'static str {
    match (sign, dir) {
        (Sign::Same, _) => "=",
        (Sign::Differ, _) => "x",
        (Sign::FirstWins, Dir::Right) => ">",
        (Sign::SecondWins, Dir::Right) => "<",
        (Sign::FirstWins, Dir::Down) => "v",
        (Sign::SecondWins, Dir::Down) => "^",
    }
}

/// The mark of the sign that `puzzle` has on `edge`. The text is empty
/// where there is none.
pub(super) fn symbol_on(puzzle: &Puzzle, edge: Edge) -> &'static str {
    puzzle
        .signs()
        .get(edge)
        .map_or("", |sign| symbol(sign, edge.dir))
}

/// `sign` on an edge in the direction `dir` with its article: `an = sign`, `a v
/// sign`.
pub(super) fn a_sign(sign: Sign, dir: Dir) -> String {
    let article = match sign {
        Sign::Same | Sign::Differ => "an",
        Sign::FirstWins | Sign::SecondWins => "a",
    };
    format!("{article} {} sign", symbol(sign, dir))
}

/// The signs of `line` that what goes into its empty cells has to respect: `an
/// = sign joins the cells in rows 1 and 2`, `x signs join the cells in rows 1
/// and 2 and in rows 5 and 6`. A sign between two filled cells holds already
/// and rules nothing out. The signs of a kind are told together, the kind first
/// that comes first in the line.
pub(super) fn signs_at(
    puzzle: &Puzzle,
    line: Line,
    is_empty: impl Fn(Cell) -> bool,
) -> Vec<String> {
    let mut signs: Vec<(Sign, Vec<String>)> = Vec::new();
    for edge in line.edges(puzzle.size()) {
        let Some(sign) = puzzle.signs().get(edge) else {
            continue;
        };
        if ends(edge).into_iter().any(&is_empty) {
            let joined = format!("in {}", places(line, &ends(edge)));
            match signs.iter_mut().find(|(kind, _)| *kind == sign) {
                Some((_, all)) => all.push(joined),
                None => signs.push((sign, vec![joined])),
            }
        }
    }
    let told = |(sign, joined): &(Sign, Vec<String>)| match joined.as_slice() {
        [one] => format!("{} joins the cells {one}", a_sign(*sign, line.dir())),
        all => {
            let symbol = symbol(*sign, line.dir());
            format!("{symbol} signs join the cells {}", listed(all))
        }
    };
    signs.iter().map(told).collect()
}

/// The hands of a line as letters: `R R P P R P`.
pub(super) fn letters(hands: &[Hand]) -> String {
    let letters: Vec<String> = hands.iter().map(|hand| hand.letter().to_string()).collect();
    letters.join(" ")
}

/// `a`, `a and b` or `a, b and c`.
pub(super) fn listed(items: &[String]) -> String {
    match items.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => items.concat(),
    }
}

/// The same with a comma before the last item, for items that hold an `and`
/// themselves: `rows 1 and 2, and rows 4 and 5`.
pub(super) fn listed_apart(items: &[String]) -> String {
    match items.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{}, and {last}", rest.join(", ")),
        _ => items.concat(),
    }
}

/// `a`, `a or b` or `a, b or c`.
pub(super) fn either(items: &[String]) -> String {
    match items.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => items.concat(),
    }
}

/// The same with a comma before the last item, for items that are long or hold
/// an `and` or an `or` themselves: `columns 1 and 2, or columns 3 and 4`.
pub(super) fn either_apart(items: &[String]) -> String {
    match items.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{}, or {last}", rest.join(", ")),
        _ => items.concat(),
    }
}

/// Items under their keys, each key once and in the order of its first item.
pub(super) fn grouped<K: PartialEq, T>(
    items: impl IntoIterator<Item = (K, T)>,
) -> Vec<(K, Vec<T>)> {
    let mut groups: Vec<(K, Vec<T>)> = Vec::new();
    for (key, item) in items {
        match groups.iter_mut().find(|(known, _)| *known == key) {
            Some((_, group)) => group.push(item),
            None => groups.push((key, vec![item])),
        }
    }
    groups
}

/// `text` with a capital first letter.
pub(super) fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// `1 cell` or `2 cells`.
pub(super) fn count_of_cells(count: usize) -> String {
    let cells = if count == 1 { "cell" } else { "cells" };
    format!("{count} {cells}")
}

/// Cells of `line` by name: `the cell in column 4` or `the cells in columns
/// 4 and 5`.
///
/// The texts of the three-hand game speak of a cell in this way and never of
/// its row or column alone: `row 4 cannot be paper` would be wrong of a row
/// that holds paper, which is often why its cell cannot.
pub(super) fn the_cells(line: Line, cells: &[Cell]) -> String {
    let noun = if cells.len() == 1 { "cell" } else { "cells" };
    format!("the {noun} in {}", places(line, cells))
}

/// Cells of `line` of which one is meant: `column 3`, `column 3, 5 or 6`.
pub(super) fn cells_or(line: Line, cells: &[Cell]) -> String {
    let numbers = cells.iter().map(|&cell| number_in(line, cell).to_string());
    let numbers: Vec<String> = numbers.collect();
    format!("{} {}", cross_noun(line), either(&numbers))
}
