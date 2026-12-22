//! The words of a sentence, taken out of the text again.

use guchopa_core::{Cell, Hand, HandSet, Line};

/// One thing that a sentence names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Word<'t> {
    Line(Line),
    Cell(Cell),
    Places(Places),
    Hand(Hand),
    Count(usize),
    /// The mark of a sign.
    Mark(&'t str),
    /// `row` or `column`, as a line of the kind.
    Noun(Line),
    /// What to write into a note.
    Note(HandSet),
}

impl Word<'_> {
    /// Whether what the word names is on a board of size `n`.
    pub(super) fn is_on_board(&self, n: u8) -> bool {
        match self {
            Word::Line(line) => line.is_inside(n),
            Word::Cell(cell) => cell.is_inside(n),
            Word::Places(places) => places.numbers.iter().all(|&at| (1..=n).contains(&at)),
            _ => true,
        }
    }
}

/// Cells by what tells them apart in their line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Places {
    /// Whether the text counts columns, which tell the cells of a row
    /// apart.
    columns: bool,
    /// The numbers of the text, counted from 1.
    numbers: Vec<u8>,
}

impl Places {
    /// The cells of `line`, or `None` when the text counts the other way.
    pub(super) fn in_line(&self, line: Line) -> Option<Vec<Cell>> {
        let fits = self.columns == matches!(line, Line::Row(_));
        fits.then(|| self.numbers.iter().map(|&at| line.cell(at - 1)).collect())
    }
}

/// The words at the start of `text`, in the order in which `template` has
/// them, and what is left of the text, or `None` when the text does not start
/// in this form. These stand for a word:
///
/// | In the template | In the text |
/// |---|---|
/// | `{line}` | `row 2`, `column 3` |
/// | `{cell}` | `row 2, column 3` |
/// | `{places}` | `column 3`, `columns 3 and 5`, `rows 1, 2 and 6` |
/// | `{span}` | `columns 3 to 5` |
/// | `{cells}` | `the cell in column 3`, `the cells in columns 3 and 5` |
/// | `{hand}` | `rock`, `paper`, `scissors` |
/// | `{count}` | `2` |
/// | `{count cells}` | `1 cell`, `2 cells` |
/// | `{count more cells}` | `1 more cell`, `2 more cells` |
/// | `{mark}` | `=`, `x`, `>`, `<`, `v`, `^` |
/// | `{noun}` | `row`, `column` |
/// | `{note}` | `RS (rock or scissors)` |
///
/// A line, a cell and cells may start with a capital letter.
pub(super) fn start<'t>(template: &str, text: &'t str) -> Option<(Vec<Word<'t>>, &'t str)> {
    let mut words = Vec::new();
    let (mut template, mut text) = (template, text);
    while let Some((before, rest)) = template.split_once('{') {
        let (name, after) = rest
            .split_once('}')
            .expect("a word of a template is closed");
        let (word, left) = word(name, text.strip_prefix(before)?)?;
        words.push(word);
        (template, text) = (after, left);
    }
    Some((words, text.strip_prefix(template)?))
}

fn word<'t>(name: &str, text: &'t str) -> Option<(Word<'t>, &'t str)> {
    match name {
        "line" => {
            let (columns, rest) = noun(text)?;
            let (number, rest) = number(rest.strip_prefix(' ')?)?;
            let index = number.checked_sub(1)?;
            let line = if columns {
                Line::Col(index)
            } else {
                Line::Row(index)
            };
            Some((Word::Line(line), rest))
        }
        "cell" => {
            let (words, rest) = start("{line}, {line}", text)?;
            let [Word::Line(Line::Row(row)), Word::Line(Line::Col(col))] = words[..] else {
                return None;
            };
            Some((Word::Cell(Cell::new(row, col)), rest))
        }
        "places" => {
            let (columns, rest) = noun(text)?;
            let many = rest.strip_prefix("s ");
            let (first, mut rest) = number(many.or_else(|| rest.strip_prefix(' '))?)?;
            let mut numbers = vec![first];
            if many.is_some() {
                while let Some((next, after)) = rest.strip_prefix(", ").and_then(number) {
                    numbers.push(next);
                    rest = after;
                }
                let (last, after) = number(rest.strip_prefix(" and ")?)?;
                numbers.push(last);
                rest = after;
            }
            // A list goes along its line and names no cell twice.
            let ascends = numbers.is_sorted_by(|one, next| one < next);
            ascends.then_some((Word::Places(Places { columns, numbers }), rest))
        }
        "span" => {
            let (columns, rest) = noun(text)?;
            let (first, rest) = number(rest.strip_prefix("s ")?)?;
            let (last, rest) = number(rest.strip_prefix(" to ")?)?;
            let numbers = (first..=last).collect();
            Some((Word::Places(Places { columns, numbers }), rest))
        }
        "cells" => {
            let rest = text
                .strip_prefix("the ")
                .or_else(|| text.strip_prefix("The "))?;
            let (many, rest) = plural("cell", rest)?;
            let (found, rest) = word("places", rest.strip_prefix(" in ")?)?;
            let Word::Places(places) = &found else {
                return None;
            };
            ((places.numbers.len() > 1) == many).then_some((found, rest))
        }
        "hand" => Hand::ALL.into_iter().find_map(|hand| {
            let rest = text.strip_prefix(NAMES[hand.index()])?;
            Some((Word::Hand(hand), rest))
        }),
        "count" => {
            let (count, rest) = number(text)?;
            Some((Word::Count(usize::from(count)), rest))
        }
        "count cells" | "count more cells" => {
            let (count, rest) = number(text)?;
            let between = if name == "count cells" { " " } else { " more " };
            let (many, rest) = plural("cell", rest.strip_prefix(between)?)?;
            (many == (count != 1)).then_some((Word::Count(usize::from(count)), rest))
        }
        "mark" => {
            let (mark, rest) = text.split_at_checked(1)?;
            "=x><v^".contains(mark).then_some((Word::Mark(mark), rest))
        }
        "noun" => {
            let (columns, rest) = noun(text)?;
            let line = if columns { Line::Col(0) } else { Line::Row(0) };
            Some((Word::Noun(line), rest))
        }
        "note" => {
            let (letters, rest) = text.split_once(" (")?;
            let (names, rest) = rest.split_once(')')?;
            let hands: HandSet = letters.chars().filter_map(Hand::from_letter).collect();
            let named: Vec<&str> = hands.iter().map(|hand| NAMES[hand.index()]).collect();
            let fits = hands.len() == letters.len() && names == named.join(" or ");
            fits.then_some((Word::Note(hands), rest))
        }
        _ => panic!("`{{{name}}}` is no word of a template"),
    }
}

/// The names of the hands in the texts.
const NAMES: [&str; 3] = ["rock", "paper", "scissors"];

/// Whether the text starts with `column` and not with `row`, and what
/// follows.
fn noun(text: &str) -> Option<(bool, &str)> {
    let either = |small: &str, large: &str| {
        let rest = text.strip_prefix(small);
        rest.or_else(|| text.strip_prefix(large))
    };
    match either("row", "Row") {
        Some(rest) => Some((false, rest)),
        None => Some((true, either("column", "Column")?)),
    }
}

/// Whether the text starts with the plural of `noun`, and what follows.
fn plural<'t>(noun: &str, text: &'t str) -> Option<(bool, &'t str)> {
    let rest = text.strip_prefix(noun)?;
    Some(match rest.strip_prefix('s') {
        Some(rest) => (true, rest),
        None => (false, rest),
    })
}

fn number(text: &str) -> Option<(u8, &str)> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let (digits, rest) = text.split_at(end);
    Some((digits.parse().ok()?, rest))
}
