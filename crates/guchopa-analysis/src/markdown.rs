//! Tables in Markdown and the numbers in them.

use std::fmt;

/// The side of a column on which its cells are lined up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// For names.
    Left,
    /// For numbers.
    Right,
}

/// A table in Markdown. Its columns are padded, so that it can be read as
/// plain text as well.
#[derive(Debug, Clone)]
pub struct Table {
    align: Vec<Align>,
    /// The header and then the rows.
    lines: Vec<Vec<String>>,
}

impl Table {
    /// A table without a row, with the names of its columns.
    pub fn new<S: Into<String>>(columns: impl IntoIterator<Item = (S, Align)>) -> Table {
        let (header, align) = columns
            .into_iter()
            .map(|(name, align)| (name.into(), align))
            .unzip();
        Table {
            align,
            lines: vec![header],
        }
    }

    /// Adds a row.
    ///
    /// # Panics
    ///
    /// Panics if the row does not have a cell for every column.
    pub fn row(&mut self, cells: Vec<String>) {
        assert_eq!(cells.len(), self.align.len(), "a cell for every column");
        self.lines.push(cells);
    }

    /// Whether the table has no row.
    pub fn is_empty(&self) -> bool {
        self.lines.len() == 1
    }
}

/// Writes the lines of the table, each with its line break.
impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let width = |column: usize| {
            let cells = self.lines.iter().map(|line| line[column].chars().count());
            // The line below the header needs three characters.
            cells.max().unwrap_or(0).max(3)
        };
        let widths: Vec<usize> = (0..self.align.len()).map(width).collect();
        for (index, line) in self.lines.iter().enumerate() {
            for ((cell, &width), align) in line.iter().zip(&widths).zip(&self.align) {
                match align {
                    Align::Left => write!(f, "| {cell:<width$} ")?,
                    Align::Right => write!(f, "| {cell:>width$} ")?,
                }
            }
            writeln!(f, "|")?;
            if index == 0 {
                for (&width, align) in widths.iter().zip(&self.align) {
                    match align {
                        Align::Left => write!(f, "| {} ", "-".repeat(width))?,
                        Align::Right => write!(f, "| {}: ", "-".repeat(width - 1))?,
                    }
                }
                writeln!(f, "|")?;
            }
        }
        Ok(())
    }
}

/// The numbers that a table counts together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group {
    first: u64,
    /// The last one, or `None` when every larger number belongs to them.
    last: Option<u64>,
}

impl Group {
    /// The groups of the numbers from 1 on: one up to each of `ends`, which
    /// ascend, and one for all larger numbers.
    pub fn up_to_each(ends: &[u8]) -> Vec<Group> {
        let lasts = ends.iter().map(|&end| Some(u64::from(end)));
        let mut first = 1;
        let groups = lasts.chain([None]).map(|last| {
            let group = Group { first, last };
            first = last.unwrap_or(first) + 1;
            group
        });
        groups.collect()
    }

    /// A column of numbers for each of `groups`.
    pub fn columns(groups: &[Group]) -> impl Iterator<Item = (String, Align)> {
        groups.iter().map(|group| (group.to_string(), Align::Right))
    }

    /// Whether the number is one of them.
    pub fn contains(self, number: u64) -> bool {
        self.first <= number && self.last.is_none_or(|last| number <= last)
    }
}

/// Writes the name of a column or of a row: `3`, `4–6` or `13 and more`.
impl fmt::Display for Group {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let first = self.first;
        match self.last {
            Some(last) if last == first => write!(f, "{first}"),
            Some(last) => write!(f, "{first}–{last}"),
            None => write!(f, "{first} and more"),
        }
    }
}

/// What stands in a cell that has no number.
pub const NOTHING: &str = "–";

/// `part` as a share of `whole` in percent with one decimal, such as
/// `12.4 %`, or [`NOTHING`] when there is no whole.
pub fn percent(part: u64, whole: u64) -> String {
    if whole == 0 {
        String::from(NOTHING)
    } else {
        format!("{:.1} %", 100.0 * part as f64 / whole as f64)
    }
}

/// `sum` divided by `count` with two decimals, or [`NOTHING`] when there
/// is nothing to divide by.
pub fn mean(sum: u64, count: u64) -> String {
    if count == 0 {
        String::from(NOTHING)
    } else {
        format!("{:.2}", sum as f64 / count as f64)
    }
}

/// A number with a comma in front of every three digits, for a text.
pub fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// The entries of `list` as a part of a sentence: `a`, `a and b` or
/// `a, b and c`.
pub fn enumerated<S: AsRef<str>>(list: &[S]) -> String {
    let mut text = String::new();
    for (index, entry) in list.iter().enumerate() {
        if index > 0 {
            text += if index + 1 == list.len() {
                " and "
            } else {
                ", "
            };
        }
        text += entry.as_ref();
    }
    text
}

/// A board size as it is written: `6x6`.
pub fn board(size: u8) -> String {
    format!("{size}x{size}")
}

/// The length of the lines of a paragraph.
const LINE: usize = 100;

/// A paragraph with its lines broken between words, and a line break at
/// its end. Text between backticks can be broken as well, which Markdown
/// allows.
pub fn wrapped(paragraph: &str) -> String {
    let mut text = String::new();
    let mut length = 0;
    for word in paragraph.split_whitespace() {
        let width = word.chars().count();
        if length > 0 && length + 1 + width > LINE {
            text.push('\n');
            length = 0;
        } else if length > 0 {
            text.push(' ');
            length += 1;
        }
        text += word;
        length += width;
    }
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_is_padded_and_lined_up() {
        let mut table = Table::new([("Style", Align::Left), ("n", Align::Right)]);
        assert!(table.is_empty());
        table.row(vec![String::from("mixed"), String::from("12.4 %")]);
        table.row(vec![String::from("sign-heavy"), String::from(NOTHING)]);
        assert!(!table.is_empty());
        let expected = "\
| Style      |      n |
| ---------- | -----: |
| mixed      | 12.4 % |
| sign-heavy |      – |
";
        assert_eq!(table.to_string(), expected);
    }

    #[test]
    fn a_narrow_column_has_room_for_the_line_below_the_header() {
        let mut table = Table::new([("a", Align::Left), ("b", Align::Right)]);
        table.row(vec![String::from("1"), String::from("2")]);
        assert_eq!(
            table.to_string(),
            "| a   |   b |\n| --- | --: |\n| 1   |   2 |\n"
        );
    }

    #[test]
    fn every_number_from_one_on_is_in_one_group() {
        let groups = Group::up_to_each(&[1, 2, 3, 6, 12]);
        let names: Vec<String> = groups.iter().map(Group::to_string).collect();
        assert_eq!(names, ["1", "2", "3", "4–6", "7–12", "13 and more"]);
        let place = |number| {
            let mut places = (0..groups.len()).filter(|&place| groups[place].contains(number));
            (places.next(), places.next())
        };
        for (number, expected) in [(1, 0), (3, 2), (4, 3), (6, 3), (7, 4), (12, 4), (13, 5)] {
            assert_eq!(place(number), (Some(expected), None), "{number}");
        }
        assert_eq!(place(u64::MAX), (Some(5), None));
        assert_eq!(place(0), (None, None));
    }

    #[test]
    #[should_panic(expected = "a cell for every column")]
    fn a_row_with_a_missing_cell_panics() {
        Table::new([("a", Align::Left)]).row(vec![]);
    }

    #[test]
    fn the_numbers_are_rounded_and_nothing_is_a_dash() {
        assert_eq!(percent(1, 8), "12.5 %");
        assert_eq!(percent(2, 3), "66.7 %");
        assert_eq!(percent(0, 3), "0.0 %");
        assert_eq!(percent(0, 0), "–");
        assert_eq!(mean(7, 3), "2.33");
        assert_eq!(mean(7, 0), "–");
    }

    #[test]
    fn large_numbers_and_lists_are_written_for_a_text() {
        assert_eq!(grouped(7), "7");
        assert_eq!(grouped(300), "300");
        assert_eq!(grouped(3000), "3,000");
        assert_eq!(grouped(1_234_567), "1,234,567");
        assert_eq!(enumerated(&["a"]), "a");
        assert_eq!(enumerated(&["a", "b"]), "a and b");
        assert_eq!(enumerated(&["a", "b", "c"]), "a, b and c");
        assert_eq!(enumerated::<&str>(&[]), "");
        assert_eq!(board(6), "6x6");
    }

    #[test]
    fn a_paragraph_is_broken_between_words() {
        assert_eq!(wrapped("one  two"), "one two\n");
        let long = "word ".repeat(45);
        let text = wrapped(&long);
        let lengths: Vec<usize> = text.lines().map(|line| line.chars().count()).collect();
        assert_eq!(lengths, [99, 99, 24]);
        assert_eq!(text.split_whitespace().count(), 45);
    }
}
