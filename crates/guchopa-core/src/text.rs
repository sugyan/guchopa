//! The text format of puzzles and solutions.

use std::fmt::{self, Write as _};
use std::str::{Chars, FromStr};

use crate::geom::{Cell, Dir, Edge};
use crate::grid::{Grid, Signs};
use crate::hand::{Hand, Hands};
use crate::puzzle::{Puzzle, PuzzleError};
use crate::rules::Rules;
use crate::sign::Sign;
use crate::solution::Solution;

/// Writes the puzzle in the text format, without a line break at the end.
///
/// The board is drawn in a box, and the line `hands=3` in front of the box
/// marks the three-hand game:
///
/// ```text
/// hands=3
/// +-------------+
/// | . . .=. . . |
/// |     ^       |
/// | . . . . . . |
/// |       ^   = |
/// | . . . S . . |
/// |       v     |
/// | . . . .=. S |
/// | =           |
/// | . R . . . . |
/// |             |
/// | R>. . . S . |
/// +-------------+
/// ```
///
/// Every other line of the box is a row of the board. A cell is `.` when it
/// is empty and `R`, `P` or `S` when rock, paper or scissors is given. The
/// character between two cells is the sign on their edge, and the lines in
/// between hold the signs on the edges between two rows, each in the column
/// of its two cells. An edge without a sign is a space.
///
/// | Sign                 | Between two cells of a row | Between two rows       |
/// |----------------------|----------------------------|------------------------|
/// | [`Sign::Same`]       | `=`                        | `=`                    |
/// | [`Sign::Differ`]     | `x`                        | `x`                    |
/// | [`Sign::FirstWins`]  | `>`, the left hand wins    | `v`, the upper hand wins |
/// | [`Sign::SecondWins`] | `<`, the right hand wins   | `^`, the lower hand wins |
///
/// The box of a board of size n is 2n + 3 characters wide and 2n + 1 lines
/// high. A puzzle with two hands is written without a first line; the reader
/// also accepts `hands=2` there.
impl fmt::Display for Puzzle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_board(
            f,
            self.rules(),
            self.size(),
            |cell| self.givens().get(cell),
            |edge| self.signs().get(edge),
        )
    }
}

/// Writes the board in the text format of a puzzle that gives every cell and
/// has no signs, without a line break at the end.
impl fmt::Display for Solution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_board(
            f,
            self.rules(),
            self.size(),
            |cell| Some(self.get(cell)),
            |_| None,
        )
    }
}

/// Reads a puzzle from the text format that its `Display` implementation
/// writes and describes.
///
/// White space around a line and blank lines before and after the puzzle
/// are ignored, so a puzzle may be indented. Everything else has to match
/// the format exactly.
impl FromStr for Puzzle {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Puzzle, ParseError> {
        let mut lines = Lines {
            lines: text.lines(),
            read: 0,
        };
        let Some(first) = lines.find(|line| !line.text.is_empty()) else {
            return Err(ParseError {
                kind: ParseErrorKind::Empty,
                line: 1,
                column: 1,
            });
        };
        let (hands, top) = if first.text.starts_with('+') {
            (Hands::Two, first)
        } else {
            let hands = match first.text {
                "hands=2" => Hands::Two,
                "hands=3" => Hands::Three,
                _ => return Err(first.error(0, ParseErrorKind::InvalidHeader)),
            };
            (hands, lines.require()?)
        };
        let n = read_top_border(top)?;
        let mut puzzle = Puzzle::new(Rules { hands }, Grid::new(n), Signs::new(n))
            .map_err(|error| top.error(0, ParseErrorKind::Puzzle(error)))?;
        for row in 0..n {
            if row > 0 {
                read_gap(lines.require()?, row - 1, &mut puzzle)?;
            }
            read_row(lines.require()?, row, &mut puzzle)?;
        }
        read_bottom_border(lines.require()?, top.text)?;
        match lines.find(|line| !line.text.is_empty()) {
            Some(line) => Err(line.error(0, ParseErrorKind::TrailingText)),
            None => Ok(puzzle),
        }
    }
}

/// The reason why a text is not a puzzle, with the place in the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ParseError {
    /// What is wrong.
    pub kind: ParseErrorKind,
    /// The number of the line, counted from 1.
    pub line: usize,
    /// The number of the character in the line, counted from 1. White space
    /// in front of the puzzle counts, and every character counts as one.
    pub column: usize,
}

/// What is wrong with a text that is not a puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParseErrorKind {
    /// The text holds nothing but white space.
    Empty,
    /// The first line is neither `hands=2`, `hands=3` nor a top border.
    InvalidHeader,
    /// A border is not `+`, then `-` twice for every column and once more,
    /// then `+`; or the bottom border differs from the top border.
    InvalidBorder,
    /// The box or the spacing is broken: another character stands in the
    /// place of this one, which is `|` or a space.
    Expected(char),
    /// A character that is neither `.` nor the letter of a hand stands in
    /// the place of a cell.
    InvalidCell(char),
    /// A character that is neither a space nor a sign for the direction of
    /// its edge stands in the place of a sign.
    InvalidSign(char),
    /// A line ends before the right side of the box.
    ShortLine,
    /// The text ends before the bottom border.
    UnexpectedEnd,
    /// Text follows the right side of the box or the bottom border.
    TrailingText,
    /// The text is well formed but describes no puzzle: the size is not
    /// supported, or a hand or a sign is not in play with two hands.
    Puzzle(PuzzleError),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {}, column {}: {}",
            self.line, self.column, self.kind
        )
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            ParseErrorKind::Puzzle(error) => Some(error),
            _ => None,
        }
    }
}

impl fmt::Display for ParseErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            ParseErrorKind::Empty => f.write_str("the text holds no puzzle"),
            ParseErrorKind::InvalidHeader => {
                f.write_str("expected `hands=2`, `hands=3` or the top border of the board")
            }
            ParseErrorKind::InvalidBorder => f.write_str(
                "expected a border of the board: `+`, then `-` twice for every column \
                 and once more, then `+`",
            ),
            ParseErrorKind::Expected(' ') => f.write_str("expected a space"),
            ParseErrorKind::Expected(expected) => write!(f, "expected `{expected}`"),
            ParseErrorKind::InvalidCell(found) => {
                write!(f, "{found:?} is not a cell: expected `.`, `R`, `P` or `S`")
            }
            ParseErrorKind::InvalidSign(found) => write!(
                f,
                "{found:?} is not a sign here: expected `=`, `x`, `>`, `<` or a space \
                 between two cells of a row, and `=`, `x`, `v`, `^` or a space between two rows"
            ),
            ParseErrorKind::ShortLine => {
                f.write_str("the line ends before the right side of the board")
            }
            ParseErrorKind::UnexpectedEnd => {
                f.write_str("the text ends before the bottom border of the board")
            }
            ParseErrorKind::TrailingText => f.write_str("unexpected text after the board"),
            ParseErrorKind::Puzzle(error) => error.fmt(f),
        }
    }
}

/// Writes the box of a board with the contents that `hand` and `sign` tell
/// for every cell and every edge.
fn write_board(
    f: &mut fmt::Formatter<'_>,
    rules: Rules,
    n: u8,
    hand: impl Fn(Cell) -> Option<Hand>,
    sign: impl Fn(Edge) -> Option<Sign>,
) -> fmt::Result {
    if rules.hands == Hands::Three {
        f.write_str("hands=3\n")?;
    }
    write_border(f, n)?;
    for row in 0..n {
        if row > 0 {
            f.write_str("\n| ")?;
            for col in 0..n {
                if col > 0 {
                    f.write_char(' ')?;
                }
                let edge = Edge::new(Cell::new(row - 1, col), Dir::Down);
                f.write_char(sign_symbol(sign(edge), Dir::Down))?;
            }
            f.write_str(" |")?;
        }
        f.write_str("\n| ")?;
        for col in 0..n {
            if col > 0 {
                let edge = Edge::new(Cell::new(row, col - 1), Dir::Right);
                f.write_char(sign_symbol(sign(edge), Dir::Right))?;
            }
            f.write_char(hand(Cell::new(row, col)).map_or('.', Hand::letter))?;
        }
        f.write_str(" |")?;
    }
    f.write_char('\n')?;
    write_border(f, n)
}

fn write_border(f: &mut fmt::Formatter<'_>, n: u8) -> fmt::Result {
    f.write_char('+')?;
    for _ in 0..2 * usize::from(n) + 1 {
        f.write_char('-')?;
    }
    f.write_char('+')
}

/// The character for `sign` on an edge that points in the direction `dir`.
fn sign_symbol(sign: Option<Sign>, dir: Dir) -> char {
    match (sign, dir) {
        (None, _) => ' ',
        (Some(Sign::Same), _) => '=',
        (Some(Sign::Differ), _) => 'x',
        (Some(Sign::FirstWins), Dir::Right) => '>',
        (Some(Sign::SecondWins), Dir::Right) => '<',
        (Some(Sign::FirstWins), Dir::Down) => 'v',
        (Some(Sign::SecondWins), Dir::Down) => '^',
    }
}

/// The reverse of [`sign_symbol`]: what `symbol` says about an edge that
/// points in the direction `dir`, or `None` when it says nothing there.
fn read_sign_symbol(symbol: char, dir: Dir) -> Option<Option<Sign>> {
    match (symbol, dir) {
        (' ', _) => Some(None),
        ('=', _) => Some(Some(Sign::Same)),
        ('x', _) => Some(Some(Sign::Differ)),
        ('>', Dir::Right) | ('v', Dir::Down) => Some(Some(Sign::FirstWins)),
        ('<', Dir::Right) | ('^', Dir::Down) => Some(Some(Sign::SecondWins)),
        _ => None,
    }
}

/// One line of the text without the white space around it.
#[derive(Clone, Copy)]
struct SourceLine<'a> {
    /// The number of the line, counted from 1.
    number: usize,
    /// The number of characters of white space in front of `text`.
    indent: usize,
    text: &'a str,
}

impl SourceLine<'_> {
    /// An error at the character of `text` with the given offset.
    fn error(&self, offset: usize, kind: ParseErrorKind) -> ParseError {
        ParseError {
            kind,
            line: self.number,
            column: self.indent + offset + 1,
        }
    }
}

/// The lines of a text, numbered.
struct Lines<'a> {
    lines: std::str::Lines<'a>,
    /// The number of lines that were read so far.
    read: usize,
}

impl<'a> Iterator for Lines<'a> {
    type Item = SourceLine<'a>;

    fn next(&mut self) -> Option<SourceLine<'a>> {
        let line = self.lines.next()?;
        self.read += 1;
        Some(SourceLine {
            number: self.read,
            indent: line.chars().take_while(|c| c.is_whitespace()).count(),
            text: line.trim(),
        })
    }
}

impl<'a> Lines<'a> {
    /// The next line, which the board still needs.
    fn require(&mut self) -> Result<SourceLine<'a>, ParseError> {
        self.next().ok_or(ParseError {
            kind: ParseErrorKind::UnexpectedEnd,
            line: self.read + 1,
            column: 1,
        })
    }
}

/// Walks through the characters of a line.
struct Cursor<'a> {
    line: SourceLine<'a>,
    rest: Chars<'a>,
    /// The offset of the next character.
    offset: usize,
}

impl<'a> Cursor<'a> {
    fn new(line: SourceLine<'a>) -> Cursor<'a> {
        Cursor {
            line,
            rest: line.text.chars(),
            offset: 0,
        }
    }

    /// Takes the next character and returns it with its offset.
    fn take(&mut self) -> Result<(usize, char), ParseError> {
        let offset = self.offset;
        match self.rest.next() {
            Some(symbol) => {
                self.offset += 1;
                Ok((offset, symbol))
            }
            None => Err(self.line.error(offset, ParseErrorKind::ShortLine)),
        }
    }

    /// Takes the next character, which has to be `expected`.
    fn expect(&mut self, expected: char) -> Result<(), ParseError> {
        let (offset, symbol) = self.take()?;
        if symbol == expected {
            Ok(())
        } else {
            Err(self.line.error(offset, ParseErrorKind::Expected(expected)))
        }
    }

    /// Takes the next character as the sign on `edge` and puts the sign into
    /// the puzzle.
    fn sign(&mut self, edge: Edge, puzzle: &mut Puzzle) -> Result<(), ParseError> {
        let (offset, symbol) = self.take()?;
        let sign = read_sign_symbol(symbol, edge.dir)
            .ok_or_else(|| self.line.error(offset, ParseErrorKind::InvalidSign(symbol)))?;
        puzzle
            .set_sign(edge, sign)
            .map_err(|error| self.line.error(offset, ParseErrorKind::Puzzle(error)))
    }

    /// Takes the next character as the contents of `cell` and puts them into
    /// the puzzle.
    fn cell(&mut self, cell: Cell, puzzle: &mut Puzzle) -> Result<(), ParseError> {
        let (offset, letter) = self.take()?;
        let hand = match letter {
            '.' => None,
            _ => Some(
                Hand::from_letter(letter)
                    .ok_or_else(|| self.line.error(offset, ParseErrorKind::InvalidCell(letter)))?,
            ),
        };
        puzzle
            .set_given(cell, hand)
            .map_err(|error| self.line.error(offset, ParseErrorKind::Puzzle(error)))
    }

    /// Checks that the line ends here.
    fn end(mut self) -> Result<(), ParseError> {
        match self.rest.next() {
            Some(_) => Err(self.line.error(self.offset, ParseErrorKind::TrailingText)),
            None => Ok(()),
        }
    }
}

/// Reads the top border and returns the size of the board that it frames.
fn read_top_border(line: SourceLine<'_>) -> Result<u8, ParseError> {
    let invalid = |offset| line.error(offset, ParseErrorKind::InvalidBorder);
    let mut rest = line.text.chars();
    if rest.next() != Some('+') {
        return Err(invalid(0));
    }
    let mut dashes = 0;
    loop {
        match rest.next() {
            Some('-') => dashes += 1,
            Some('+') => break,
            _ => return Err(invalid(1 + dashes)),
        }
    }
    // A board of size n has 2n + 1 dashes.
    if dashes % 2 == 0 {
        return Err(invalid(1 + dashes));
    }
    if rest.next().is_some() {
        return Err(invalid(2 + dashes));
    }
    u8::try_from(dashes / 2).map_err(|_| invalid(0))
}

/// Checks that the line is the bottom border, which equals the top border.
fn read_bottom_border(line: SourceLine<'_>, top: &str) -> Result<(), ParseError> {
    if line.text == top {
        return Ok(());
    }
    let common = line
        .text
        .chars()
        .zip(top.chars())
        .take_while(|(found, expected)| found == expected)
        .count();
    Err(line.error(common, ParseErrorKind::InvalidBorder))
}

/// Reads the line of text for the row with the number `row`: its cells and
/// the signs between them.
fn read_row(line: SourceLine<'_>, row: u8, puzzle: &mut Puzzle) -> Result<(), ParseError> {
    let mut cursor = Cursor::new(line);
    cursor.expect('|')?;
    cursor.expect(' ')?;
    for col in 0..puzzle.size() {
        if col > 0 {
            let edge = Edge::new(Cell::new(row, col - 1), Dir::Right);
            cursor.sign(edge, puzzle)?;
        }
        cursor.cell(Cell::new(row, col), puzzle)?;
    }
    cursor.expect(' ')?;
    cursor.expect('|')?;
    cursor.end()
}

/// Reads the line of text between the row with the number `row` and the row
/// below it: the signs on the edges that join the two rows.
fn read_gap(line: SourceLine<'_>, row: u8, puzzle: &mut Puzzle) -> Result<(), ParseError> {
    let mut cursor = Cursor::new(line);
    cursor.expect('|')?;
    cursor.expect(' ')?;
    for col in 0..puzzle.size() {
        if col > 0 {
            cursor.expect(' ')?;
        }
        let edge = Edge::new(Cell::new(row, col), Dir::Down);
        cursor.sign(edge, puzzle)?;
    }
    cursor.expect(' ')?;
    cursor.expect('|')?;
    cursor.end()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::rules::RulesError;
    use crate::testing::{
        SMALL, SMALL_SOLUTION, THREE_HANDS, THREE_HANDS_SOLUTION, TWO_HANDS, TWO_HANDS_SOLUTION,
        grid, scattered, stripes,
    };
    use Hand::{Paper as P, Rock as R, Scissors as S};

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    fn right(row: u8, col: u8) -> Edge {
        Edge::new(Cell::new(row, col), Dir::Right)
    }

    fn down(row: u8, col: u8) -> Edge {
        Edge::new(Cell::new(row, col), Dir::Down)
    }

    fn parse(text: &str) -> Puzzle {
        text.parse()
            .unwrap_or_else(|error| panic!("{error}\n{text}"))
    }

    /// The error for `text` as its kind, its line and its column.
    fn error(text: &str) -> (ParseErrorKind, usize, usize) {
        let error = text.parse::<Puzzle>().unwrap_err();
        (error.kind, error.line, error.column)
    }

    /// `text` with the line of the given number, counted from 1, replaced.
    fn with_line(text: &str, number: usize, replacement: &str) -> String {
        let mut lines: Vec<&str> = text.lines().collect();
        lines[number - 1] = replacement;
        lines.join("\n")
    }

    /// The error for `SMALL` with one line replaced.
    fn small_error(number: usize, replacement: &str) -> (ParseErrorKind, usize, usize) {
        error(&with_line(SMALL, number, replacement))
    }

    fn givens(puzzle: &Puzzle) -> Vec<(Cell, Hand)> {
        puzzle.givens().filled().collect()
    }

    fn signs(puzzle: &Puzzle) -> Vec<(Edge, Sign)> {
        puzzle.signs().placed().collect()
    }

    #[test]
    fn reads_the_example_with_two_hands() {
        let puzzle = parse(TWO_HANDS);
        assert_eq!(puzzle.rules(), TWO);
        assert_eq!(puzzle.size(), 6);
        let expected = [
            (Cell::new(0, 2), R),
            (Cell::new(3, 5), R),
            (Cell::new(4, 1), P),
            (Cell::new(5, 0), R),
            (Cell::new(5, 3), P),
        ];
        assert_eq!(givens(&puzzle), expected);
        let expected = [
            (right(2, 2), Sign::Differ),
            (right(3, 1), Sign::Differ),
            (down(1, 1), Sign::Same),
            (down(1, 4), Sign::Differ),
            (down(2, 4), Sign::Differ),
            (down(2, 5), Sign::Differ),
            (down(3, 1), Sign::Differ),
            (down(4, 4), Sign::Differ),
        ];
        assert_eq!(signs(&puzzle), expected);

        assert_eq!(puzzle.to_string(), TWO_HANDS);
        let solution = Solution::new(TWO, &grid(&TWO_HANDS_SOLUTION)).unwrap();
        assert!(solution.satisfies(&puzzle));
    }

    #[test]
    fn reads_the_example_with_three_hands() {
        let puzzle = parse(THREE_HANDS);
        assert_eq!(puzzle.rules(), THREE);
        assert_eq!(puzzle.size(), 6);
        let expected = [
            (Cell::new(2, 3), S),
            (Cell::new(3, 5), S),
            (Cell::new(4, 1), R),
            (Cell::new(5, 0), R),
            (Cell::new(5, 4), S),
        ];
        assert_eq!(givens(&puzzle), expected);
        let expected = [
            (right(0, 2), Sign::Same),
            (right(3, 3), Sign::Same),
            (right(5, 0), Sign::FirstWins),
            (down(0, 2), Sign::SecondWins),
            (down(1, 3), Sign::SecondWins),
            (down(1, 5), Sign::Same),
            (down(2, 3), Sign::FirstWins),
            (down(3, 0), Sign::Same),
        ];
        assert_eq!(signs(&puzzle), expected);

        assert_eq!(puzzle.to_string(), THREE_HANDS);
        let solution = Solution::new(THREE, &grid(&THREE_HANDS_SOLUTION)).unwrap();
        assert!(solution.satisfies(&puzzle));
    }

    #[test]
    fn reads_the_small_example() {
        let puzzle = parse(SMALL);
        assert_eq!(puzzle.rules(), TWO);
        assert_eq!(puzzle.size(), 4);
        assert_eq!(
            givens(&puzzle),
            [(Cell::new(1, 1), R), (Cell::new(3, 0), P)]
        );
        let expected = [
            (right(0, 0), Sign::Same),
            (right(1, 0), Sign::Differ),
            (down(2, 3), Sign::Differ),
        ];
        assert_eq!(signs(&puzzle), expected);
        assert_eq!(puzzle.to_string(), SMALL);
        let solution = Solution::new(TWO, &grid(&SMALL_SOLUTION)).unwrap();
        assert!(solution.satisfies(&puzzle));
    }

    #[test]
    fn the_header_is_optional_with_two_hands() {
        let with_header = format!("hands=2\n{SMALL}");
        let puzzle = parse(&with_header);
        assert_eq!(puzzle, parse(SMALL));
        // The header is not written back.
        assert_eq!(puzzle.to_string(), SMALL);
    }

    #[test]
    fn the_header_decides_which_signs_and_hands_are_in_play() {
        let text = "\
+-------------+
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
|             |
| . . . . . . |
+-------------+";
        assert_eq!(parse(text).rules(), TWO);
        assert_eq!(parse(&format!("hands=3\n{text}")).rules(), THREE);

        let scissors = with_line(text, 4, "| . . . S . . |");
        let kind = ParseErrorKind::Puzzle(PuzzleError::HandNotInPlay {
            cell: Cell::new(1, 3),
            hand: S,
        });
        assert_eq!(error(&scissors), (kind, 4, 9));
        let puzzle = parse(&format!("hands=3\n{scissors}"));
        assert_eq!(givens(&puzzle), [(Cell::new(1, 3), S)]);

        let wins = with_line(text, 4, "| .<. . . .>. |");
        let kind = ParseErrorKind::Puzzle(PuzzleError::SignNotInPlay {
            edge: right(1, 0),
            sign: Sign::SecondWins,
        });
        assert_eq!(error(&wins), (kind, 4, 4));
        let puzzle = parse(&format!("hands=3\n{wins}"));
        let expected = [
            (right(1, 0), Sign::SecondWins),
            (right(1, 4), Sign::FirstWins),
        ];
        assert_eq!(signs(&puzzle), expected);

        let wins = with_line(text, 5, "|   ^       v |");
        let kind = ParseErrorKind::Puzzle(PuzzleError::SignNotInPlay {
            edge: down(1, 1),
            sign: Sign::SecondWins,
        });
        assert_eq!(error(&wins), (kind, 5, 5));
        let puzzle = parse(&format!("hands=3\n{wins}"));
        let expected = [
            (down(1, 1), Sign::SecondWins),
            (down(1, 5), Sign::FirstWins),
        ];
        assert_eq!(signs(&puzzle), expected);
    }

    #[test]
    fn white_space_around_the_lines_is_ignored() {
        let expected = parse(SMALL);

        let indented: String = SMALL
            .lines()
            .map(|line| format!("    {line}  \n"))
            .collect();
        assert_eq!(parse(&indented), expected);

        let framed = format!("\n\n  \n{SMALL}\n\n\t\n");
        assert_eq!(parse(&framed), expected);

        let windows = SMALL.replace('\n', "\r\n") + "\r\n";
        assert_eq!(parse(&windows), expected);

        let tabs = SMALL.replace('\n', "\n\t");
        assert_eq!(parse(&tabs), expected);
    }

    #[test]
    fn empty_puzzles_of_every_size_round_trip() {
        for rules in [TWO, THREE] {
            for &n in rules.sizes() {
                let puzzle = Puzzle::new(rules, Grid::new(n), Signs::new(n)).unwrap();
                let text = puzzle.to_string();
                let width = 2 * usize::from(n) + 3;
                let header = usize::from(rules == THREE);
                assert_eq!(text.lines().count(), 2 * usize::from(n) + 1 + header);
                assert!(
                    text.lines().skip(header).all(|line| line.len() == width),
                    "{text}"
                );
                assert_eq!(parse(&text), puzzle);
            }
        }
    }

    #[test]
    fn scattered_clues_round_trip_on_every_size() {
        for rules in [TWO, THREE] {
            for &n in rules.sizes() {
                let puzzle = scattered(rules, n);
                // The helper really scatters clues of every kind.
                let cells = Cell::count(n);
                let edges = Edge::count(n);
                let givens = puzzle.givens().count();
                let signs = puzzle.signs().count();
                assert!(cells / 4 < givens && givens < cells * 3 / 4, "{puzzle}");
                assert!(edges / 4 < signs && signs < edges * 3 / 4, "{puzzle}");

                let text = puzzle.to_string();
                assert_eq!(parse(&text), puzzle, "{text}");
                assert_eq!(parse(&text).to_string(), text);
            }
        }
        // Every hand and every sign occurs somewhere.
        let text = scattered(THREE, 12).to_string();
        for symbol in ['R', 'P', 'S', '.', '=', 'x', '>', '<', 'v', '^'] {
            assert!(text.contains(symbol), "{symbol} in\n{text}");
        }
    }

    #[test]
    fn full_puzzles_round_trip() {
        // Every cell is given and every edge carries a sign; the hands and
        // the signs change from one place to the next so that a mix-up of
        // two places shows.
        for (rules, n) in [(TWO, 4), (TWO, 16), (THREE, 6), (THREE, 12)] {
            let mut puzzle = Puzzle::new(rules, Grid::new(n), Signs::new(n)).unwrap();
            let hands: Vec<Hand> = rules.hands.iter().collect();
            let signs: Vec<Sign> = Sign::ALL
                .into_iter()
                .filter(|sign| sign.valid_for(rules.hands))
                .collect();
            for (index, cell) in Cell::all(n).enumerate() {
                let hand = hands[(index * 7 + index / 5) % hands.len()];
                puzzle.set_given(cell, Some(hand)).unwrap();
            }
            for (index, edge) in Edge::all(n).enumerate() {
                let sign = signs[(index * 3 + index / 7) % signs.len()];
                puzzle.set_sign(edge, Some(sign)).unwrap();
            }
            let text = puzzle.to_string();
            assert!(!text.contains('.'), "{text}");
            assert_eq!(parse(&text), puzzle);
            assert_eq!(parse(&text).to_string(), text);
        }
    }

    #[test]
    fn every_sign_has_its_own_symbol() {
        for dir in [Dir::Right, Dir::Down] {
            let mut symbols = Vec::new();
            for sign in [None].into_iter().chain(Sign::ALL.map(Some)) {
                let symbol = sign_symbol(sign, dir);
                assert_eq!(read_sign_symbol(symbol, dir), Some(sign));
                assert!(!symbols.contains(&symbol));
                symbols.push(symbol);
            }
        }
        // The signs for a win point from the winner to the loser, so they
        // depend on the direction of the edge.
        assert_eq!(sign_symbol(Some(Sign::FirstWins), Dir::Right), '>');
        assert_eq!(sign_symbol(Some(Sign::SecondWins), Dir::Right), '<');
        assert_eq!(sign_symbol(Some(Sign::FirstWins), Dir::Down), 'v');
        assert_eq!(sign_symbol(Some(Sign::SecondWins), Dir::Down), '^');
        for (symbol, dir) in [
            ('v', Dir::Right),
            ('^', Dir::Right),
            ('>', Dir::Down),
            ('<', Dir::Down),
        ] {
            assert_eq!(read_sign_symbol(symbol, dir), None);
        }
        for symbol in ['X', '-', '|', '.', '!', '≠'] {
            assert_eq!(read_sign_symbol(symbol, Dir::Right), None);
            assert_eq!(read_sign_symbol(symbol, Dir::Down), None);
        }
    }

    #[test]
    fn writes_a_solution_as_a_board_without_signs() {
        let solution = Solution::new(TWO, &grid(&SMALL_SOLUTION)).unwrap();
        let expected = "\
+---------+
| R R P P |
|         |
| P R P R |
|         |
| R P R P |
|         |
| P P R R |
+---------+";
        assert_eq!(solution.to_string(), expected);

        // The text reads back as the puzzle that gives every cell.
        let puzzle = parse(expected);
        assert_eq!(puzzle.givens(), &solution.to_grid());
        assert_eq!(puzzle.signs().count(), 0);
        assert!(solution.satisfies(&puzzle));
    }

    #[test]
    fn writes_the_header_of_a_solution_with_three_hands() {
        let solution = Solution::new(THREE, &grid(&THREE_HANDS_SOLUTION)).unwrap();
        let text = solution.to_string();
        let expected = "\
hands=3
+-------------+
| R P S S R P |
|             |
| P S R P S R |
|             |
| P P S S R R |
|             |
| S R R P P S |
|             |
| S R P R P S |
|             |
| R S P R S P |
+-------------+";
        assert_eq!(text, expected);
        let puzzle = parse(&text);
        assert_eq!(puzzle.rules(), THREE);
        assert_eq!(puzzle.givens(), &solution.to_grid());
    }

    #[test]
    fn size_16_round_trips_with_clues_in_the_far_corner() {
        let mut puzzle = Puzzle::new(TWO, Grid::new(16), Signs::new(16)).unwrap();
        puzzle.set_given(Cell::new(15, 15), Some(P)).unwrap();
        puzzle.set_given(Cell::new(0, 15), Some(R)).unwrap();
        puzzle.set_sign(right(15, 14), Some(Sign::Same)).unwrap();
        puzzle.set_sign(down(14, 15), Some(Sign::Differ)).unwrap();
        let text = puzzle.to_string();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 33);
        assert_eq!(lines[0], "+---------------------------------+");
        assert_eq!(lines[1], "| . . . . . . . . . . . . . . . R |");
        assert_eq!(lines[30], "|                               x |");
        assert_eq!(lines[31], "| . . . . . . . . . . . . . . .=P |");
        assert_eq!(lines[32], lines[0]);
        assert_eq!(parse(&text), puzzle);

        let solution = Solution::new(TWO, &stripes(TWO, 16)).unwrap();
        let text = solution.to_string();
        assert_eq!(
            text.lines().nth(31),
            Some("| P R P R P R P R P R P R P R P R |")
        );
        assert_eq!(parse(&text).givens(), &solution.to_grid());
    }

    #[test]
    fn rejects_a_text_without_a_puzzle() {
        for text in ["", "\n", "   ", " \n\t\n  \n"] {
            assert_eq!(error(text), (ParseErrorKind::Empty, 1, 1), "{text:?}");
        }
    }

    #[test]
    fn rejects_an_unknown_first_line() {
        for header in [
            "hands=4",
            "hands=",
            "hands=23",
            "Hands=3",
            "hands = 3",
            "hands=3 unique-lines",
            "puzzle",
        ] {
            let text = format!("{header}\n{SMALL}");
            assert_eq!(
                error(&text),
                (ParseErrorKind::InvalidHeader, 1, 1),
                "{header}"
            );
        }
        // A board without its top border.
        let text = SMALL.lines().skip(1).collect::<Vec<_>>().join("\n");
        assert_eq!(error(&text), (ParseErrorKind::InvalidHeader, 1, 1));
        // The place counts the white space in front of the line.
        let text = format!("\n   hands=1\n{SMALL}");
        assert_eq!(error(&text), (ParseErrorKind::InvalidHeader, 2, 4));
    }

    #[test]
    fn rejects_a_malformed_top_border() {
        let invalid = ParseErrorKind::InvalidBorder;
        // An even number of dashes fits no board.
        assert_eq!(small_error(1, "+--------+"), (invalid, 1, 10));
        assert_eq!(small_error(1, "++"), (invalid, 1, 2));
        // The border is not closed.
        assert_eq!(small_error(1, "+---------"), (invalid, 1, 11));
        assert_eq!(small_error(1, "+"), (invalid, 1, 2));
        // Another character stands in the border or after it.
        assert_eq!(small_error(1, "+----a----+"), (invalid, 1, 6));
        assert_eq!(small_error(1, "+---------+-"), (invalid, 1, 12));
        assert_eq!(small_error(1, "+---------+ |"), (invalid, 1, 12));
        // After the header nothing but a border may follow.
        let text = format!("hands=3\n\n{THREE_HANDS}");
        assert_eq!(error(&text), (invalid, 2, 1));
        let text = format!("hands=2\nhands=2\n{SMALL}");
        assert_eq!(error(&text), (invalid, 2, 1));
        // A border for a board with more than 255 columns.
        let text = format!("+{}+", "-".repeat(513));
        assert_eq!(error(&text), (invalid, 1, 1));
    }

    #[test]
    fn rejects_a_size_that_the_rules_do_not_allow() {
        let unsupported = |rules, size| {
            ParseErrorKind::Puzzle(PuzzleError::Rules(RulesError::UnsupportedSize {
                rules,
                size,
            }))
        };
        assert_eq!(error("+-+"), (unsupported(TWO, 0), 1, 1));
        assert_eq!(error("+-----+\n| . . |"), (unsupported(TWO, 2), 1, 1));
        assert_eq!(error("  +-----------+"), (unsupported(TWO, 5), 1, 3));
        assert_eq!(error("hands=3\n+---------+"), (unsupported(THREE, 4), 2, 1));
        let text = format!("+{}+", "-".repeat(511));
        assert_eq!(error(&text), (unsupported(TWO, 255), 1, 1));
        let text = format!("+{}+", "-".repeat(37));
        assert_eq!(error(&text), (unsupported(TWO, 18), 1, 1));
    }

    #[test]
    fn rejects_a_character_that_is_not_a_cell() {
        for symbol in ['Q', 'r', '0', ' ', '=', '|', 'é'] {
            let line = format!("| .x{symbol} . . |");
            let kind = ParseErrorKind::InvalidCell(symbol);
            assert_eq!(small_error(4, &line), (kind, 4, 5), "{symbol:?}");
        }
        let kind = ParseErrorKind::InvalidCell('?');
        assert_eq!(small_error(2, "| ?=. . . |"), (kind, 2, 3));
        assert_eq!(small_error(8, "| P . . ? |"), (kind, 8, 9));
    }

    #[test]
    fn rejects_a_character_that_is_not_a_sign() {
        for symbol in ['v', '^', 'X', '-', '.', 'R'] {
            let line = format!("| .{symbol}R . . |");
            let kind = ParseErrorKind::InvalidSign(symbol);
            assert_eq!(small_error(4, &line), (kind, 4, 4), "{symbol:?}");
        }
        for symbol in ['>', '<', 'X', '-', '.', 'R'] {
            let line = format!("|       {symbol} |");
            let kind = ParseErrorKind::InvalidSign(symbol);
            assert_eq!(small_error(7, &line), (kind, 7, 9), "{symbol:?}");
        }
        let kind = ParseErrorKind::InvalidSign('?');
        assert_eq!(small_error(3, "| ?       |"), (kind, 3, 3));
        assert_eq!(small_error(8, "| P . .?. |"), (kind, 8, 8));
    }

    #[test]
    fn rejects_a_broken_box() {
        let bar = ParseErrorKind::Expected('|');
        let space = ParseErrorKind::Expected(' ');
        assert_eq!(small_error(2, "+ .=. . . |"), (bar, 2, 1));
        assert_eq!(small_error(2, "|-.=. . . |"), (space, 2, 2));
        assert_eq!(small_error(2, "| .=. . .||"), (space, 2, 10));
        assert_eq!(small_error(2, "| .=. . . +"), (bar, 2, 11));
        assert_eq!(small_error(3, ":         |"), (bar, 3, 1));
        assert_eq!(small_error(3, "|x        |"), (space, 3, 2));
        assert_eq!(small_error(3, "|        x|"), (space, 3, 10));
        assert_eq!(small_error(3, "|         :"), (bar, 3, 11));
        // The signs between two rows stand below the cells, not between
        // them.
        assert_eq!(small_error(7, "|      x  |"), (space, 7, 8));
        assert_eq!(small_error(7, "|  x      |"), (space, 7, 4));
    }

    #[test]
    fn rejects_a_line_of_the_wrong_length() {
        let short = ParseErrorKind::ShortLine;
        let trailing = ParseErrorKind::TrailingText;
        assert_eq!(small_error(2, "| .=. . ."), (short, 2, 10));
        assert_eq!(small_error(2, "| .=. ."), (short, 2, 8));
        assert_eq!(small_error(2, "|"), (short, 2, 2));
        assert_eq!(small_error(2, ""), (short, 2, 1));
        assert_eq!(small_error(3, "|"), (short, 3, 2));
        assert_eq!(small_error(3, "   "), (short, 3, 4));
        assert_eq!(small_error(2, "| .=. . . | x"), (trailing, 2, 12));
        assert_eq!(small_error(2, "| .=. . . ||"), (trailing, 2, 12));
        assert_eq!(small_error(3, "|         |   |"), (trailing, 3, 12));
        // A line of a wider board goes on where the box should end.
        let kind = ParseErrorKind::Expected('|');
        assert_eq!(small_error(2, "| . . . . . . |"), (kind, 2, 11));
        assert_eq!(small_error(3, "|             |"), (kind, 3, 11));
        // A line of a narrower board ends where a cell or a sign should be.
        let kind = ParseErrorKind::InvalidCell('|');
        assert_eq!(small_error(2, "| . . |"), (kind, 2, 7));
        let kind = ParseErrorKind::InvalidSign('|');
        assert_eq!(small_error(3, "|       |"), (kind, 3, 9));
    }

    #[test]
    fn rejects_a_text_that_ends_early() {
        let end = ParseErrorKind::UnexpectedEnd;
        let lines: Vec<&str> = SMALL.lines().collect();
        for kept in 1..lines.len() {
            let text = lines[..kept].join("\n");
            assert_eq!(error(&text), (end, kept + 1, 1), "{kept} lines");
            let text = text + "\n";
            assert_eq!(error(&text), (end, kept + 1, 1), "{kept} lines");
        }
        assert_eq!(error("hands=3"), (end, 2, 1));
        assert_eq!(error("\n\nhands=2\n"), (end, 4, 1));
    }

    #[test]
    fn rejects_a_bottom_border_that_differs_from_the_top_border() {
        let invalid = ParseErrorKind::InvalidBorder;
        assert_eq!(small_error(9, "+--------+"), (invalid, 9, 10));
        assert_eq!(small_error(9, "+-----------+"), (invalid, 9, 11));
        assert_eq!(small_error(9, "+---------"), (invalid, 9, 11));
        assert_eq!(small_error(9, "+---------+ +"), (invalid, 9, 12));
        assert_eq!(small_error(9, "+----=----+"), (invalid, 9, 6));
        // A board with one row too many.
        assert_eq!(small_error(9, "|         |"), (invalid, 9, 1));
        // A blank line inside the board is not skipped.
        let text = SMALL.replace("\n+---------+", "\n\n+---------+");
        assert_eq!(error(&text), (invalid, 9, 1));
    }

    #[test]
    fn rejects_text_after_the_board() {
        let trailing = ParseErrorKind::TrailingText;
        let text = format!("{SMALL}\nsolution");
        assert_eq!(error(&text), (trailing, 10, 1));
        let text = format!("{SMALL}\n\n\n  {SMALL}");
        assert_eq!(error(&text), (trailing, 12, 3));
    }

    #[test]
    fn rejects_hands_and_signs_that_are_not_in_play() {
        let kind = ParseErrorKind::Puzzle(PuzzleError::HandNotInPlay {
            cell: Cell::new(1, 1),
            hand: S,
        });
        assert_eq!(small_error(4, "| .xS . . |"), (kind, 4, 5));

        let kind = ParseErrorKind::Puzzle(PuzzleError::SignNotInPlay {
            edge: right(1, 0),
            sign: Sign::FirstWins,
        });
        assert_eq!(small_error(4, "| .>R . . |"), (kind, 4, 4));

        let kind = ParseErrorKind::Puzzle(PuzzleError::SignNotInPlay {
            edge: down(2, 3),
            sign: Sign::FirstWins,
        });
        assert_eq!(small_error(7, "|       v |"), (kind, 7, 9));
    }

    #[test]
    fn columns_count_characters_and_include_the_indentation() {
        let kind = ParseErrorKind::InvalidCell('Q');
        let indented: String = with_line(SMALL, 4, "| .xQ . . |")
            .lines()
            .map(|line| format!("    {line}\n"))
            .collect();
        assert_eq!(error(&indented), (kind, 4, 9));
        // An ideographic space takes three bytes but is one character.
        assert_eq!(small_error(4, "\u{3000}| .xQ . . |"), (kind, 4, 6));
        assert_eq!(small_error(4, "\t\t| .xQ . . |"), (kind, 4, 7));
    }

    #[test]
    fn reports_the_first_problem_of_a_text() {
        let text = with_line(&with_line(SMALL, 4, "| .xQ . . |"), 2, "| .=. . ? |");
        assert_eq!(error(&text), (ParseErrorKind::InvalidCell('?'), 2, 9));
    }

    #[test]
    fn error_messages() {
        let message = |text: &str| text.parse::<Puzzle>().unwrap_err().to_string();
        assert_eq!(message(""), "line 1, column 1: the text holds no puzzle");
        assert_eq!(
            message("hands=4"),
            "line 1, column 1: expected `hands=2`, `hands=3` or the top border of the board"
        );
        assert_eq!(
            message("+--+"),
            "line 1, column 4: expected a border of the board: `+`, then `-` twice for every \
             column and once more, then `+`"
        );
        assert_eq!(
            message(&with_line(SMALL, 2, "+ .=. . . |")),
            "line 2, column 1: expected `|`"
        );
        assert_eq!(
            message(&with_line(SMALL, 2, "|-.=. . . |")),
            "line 2, column 2: expected a space"
        );
        assert_eq!(
            message(&with_line(SMALL, 4, "| .xq . . |")),
            "line 4, column 5: 'q' is not a cell: expected `.`, `R`, `P` or `S`"
        );
        assert_eq!(
            message(&with_line(SMALL, 4, "| .vR . . |")),
            "line 4, column 4: 'v' is not a sign here: expected `=`, `x`, `>`, `<` or a space \
             between two cells of a row, and `=`, `x`, `v`, `^` or a space between two rows"
        );
        assert_eq!(
            message(&with_line(SMALL, 2, "| .=. .")),
            "line 2, column 8: the line ends before the right side of the board"
        );
        assert_eq!(
            message("+---------+"),
            "line 2, column 1: the text ends before the bottom border of the board"
        );
        assert_eq!(
            message(&format!("{SMALL}\nmore")),
            "line 10, column 1: unexpected text after the board"
        );
        assert_eq!(
            message(&with_line(SMALL, 4, "| .xS . . |")),
            "line 4, column 5: scissors at row 2, column 2 is not in play"
        );
        assert_eq!(
            message("+-----+"),
            "line 1, column 1: board size 2 is not supported with 2 hands \
             (supported sizes: 4, 6, 8, 10, 12, 14, 16)"
        );
    }

    #[test]
    fn the_puzzle_error_is_the_source_of_a_parse_error() {
        let error = "+-----+".parse::<Puzzle>().unwrap_err();
        let source = error.source().expect("a size error has a source");
        assert_eq!(
            source.to_string(),
            "board size 2 is not supported with 2 hands \
             (supported sizes: 4, 6, 8, 10, 12, 14, 16)"
        );
        let error = "".parse::<Puzzle>().unwrap_err();
        assert!(error.source().is_none());
    }
}
