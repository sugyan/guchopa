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

/// `text` with a capital first letter.
pub(super) fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}
