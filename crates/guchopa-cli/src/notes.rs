//! The notes of a player as a text, for `guchopa hint --notes`.
//!
//! The text has one line for every row of the board and in it one token for
//! every cell, with blanks between the tokens. A token is `.` for a cell
//! without a note, or the letters of the hands that the player still holds
//! possible there, in any order: `RP`, `SR`, `RPS`. Blank lines before and
//! after the rows do not count.

use std::fmt;

use guchopa_core::{Board, Cell, Hand, HandSet};

/// Why a text is not the notes for a board. Lines and tokens are counted
/// from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotesError {
    /// The text ends before the last row. `line` is the last one that it has.
    MissingRow { line: usize, rows: usize, size: u8 },
    /// The text goes on after the last row.
    ExtraRow { line: usize, size: u8 },
    /// A row ends before its last cell.
    MissingToken {
        line: usize,
        tokens: usize,
        size: u8,
    },
    /// A row goes on after its last cell.
    ExtraToken { line: usize, size: u8 },
    /// A token has a letter that names no hand.
    NotAHand {
        line: usize,
        token: usize,
        letter: char,
    },
    /// A token has the letter of a hand twice.
    Twice {
        line: usize,
        token: usize,
        hand: Hand,
    },
}

impl fmt::Display for NotesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            NotesError::MissingRow { line, rows, size } => write!(
                f,
                "line {line}: the notes have too few rows: {rows} instead of {size}"
            ),
            NotesError::ExtraRow { line, size } => {
                write!(
                    f,
                    "line {line}: the notes go on after the {size} rows of the board"
                )
            }
            NotesError::MissingToken { line, tokens, size } => write!(
                f,
                "line {line}: the row has too few tokens: {tokens} instead of {size}"
            ),
            NotesError::ExtraToken { line, size } => write!(
                f,
                "line {line}, token {}: the row goes on after the {size} columns of the board",
                usize::from(size) + 1
            ),
            NotesError::NotAHand {
                line,
                token,
                letter,
            } => write!(
                f,
                "line {line}, token {token}: {letter:?} is not a hand: \
                 a note is `.` or made of the letters `R`, `P` and `S`"
            ),
            NotesError::Twice { line, token, hand } => write!(
                f,
                "line {line}, token {token}: the hand {:?} stands there twice",
                hand.letter()
            ),
        }
    }
}

impl std::error::Error for NotesError {}

/// Reads `text` into the notes of the empty cells of `board`. What stands
/// for a filled cell is not looked at.
///
/// # Errors
///
/// Returns the first place where the text is not the notes for a board of
/// this size. The board can have some of the notes then.
pub fn read(text: &str, board: &mut Board) -> Result<(), NotesError> {
    let size = board.size();
    let text = text.trim_end();
    let mut cells = Cell::all(size);
    let mut rows = 0;
    let mut last = 1;
    for (index, row) in text.lines().enumerate() {
        let line = index + 1;
        if rows == 0 && row.trim().is_empty() {
            continue;
        }
        if rows == usize::from(size) {
            return Err(NotesError::ExtraRow { line, size });
        }
        let mut tokens = 0;
        for word in row.split_whitespace() {
            if tokens == usize::from(size) {
                return Err(NotesError::ExtraToken { line, size });
            }
            tokens += 1;
            let cell = cells.next().expect("the row and the cell are on the board");
            if board.get(cell).is_none() {
                board.set_note(cell, note(word, line, tokens)?);
            }
        }
        if tokens < usize::from(size) {
            return Err(NotesError::MissingToken { line, tokens, size });
        }
        rows += 1;
        last = line;
    }
    if rows < usize::from(size) {
        return Err(NotesError::MissingRow {
            line: last,
            rows,
            size,
        });
    }
    Ok(())
}

/// The note that a token stands for.
fn note(word: &str, line: usize, token: usize) -> Result<HandSet, NotesError> {
    let mut note = HandSet::EMPTY;
    if word == "." {
        return Ok(note);
    }
    for letter in word.chars() {
        let hand = Hand::from_letter(letter).ok_or(NotesError::NotAHand {
            line,
            token,
            letter,
        })?;
        if !note.insert(hand) {
            return Err(NotesError::Twice { line, token, hand });
        }
    }
    Ok(note)
}

#[cfg(test)]
mod tests {
    use guchopa_core::Grid;
    use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};

    use super::*;

    const ROWS: &str = "\
. . RP . S .
. . . . . .
. SR . . . .
. . . . . .
. . . . . PSR
. . . . . .
";

    /// The notes of a board of six on which the first cell is filled.
    fn notes(text: &str) -> Result<Vec<(Cell, HandSet)>, NotesError> {
        let mut cells = Grid::new(6);
        cells.set(Cell::new(0, 0), Some(R));
        let mut board = Board::new(cells);
        read(text, &mut board)?;
        let all = Cell::all(6).map(|cell| (cell, board.note(cell)));
        Ok(all.filter(|(_, note)| !note.is_empty()).collect())
    }

    #[test]
    fn a_token_holds_the_hands_that_are_still_possible() {
        let expected = [
            (Cell::new(0, 2), HandSet::from_iter([R, P])),
            (Cell::new(0, 4), HandSet::only(S)),
            (Cell::new(2, 1), HandSet::from_iter([R, S])),
            (Cell::new(4, 5), HandSet::from_iter([R, P, S])),
        ];
        assert_eq!(notes(ROWS).unwrap(), expected);
        // The space around the rows and between the tokens is free.
        let loose = format!(
            "\n  \n{}\n\n",
            ROWS.replace('\n', " \r\n").replace(' ', " \t ")
        );
        assert_eq!(notes(&loose).unwrap(), expected);
    }

    #[test]
    fn what_stands_for_a_filled_cell_is_not_looked_at() {
        let expected = notes(ROWS).unwrap();
        for token in ["R", "P", "RP", "RR", "-", "x5"] {
            let text = format!("{token}{}", &ROWS[1..]);
            assert_eq!(notes(&text).unwrap(), expected, "{token}");
        }
    }

    #[test]
    fn an_error_names_the_line_and_the_token() {
        let error = |text: &str| notes(text).unwrap_err().to_string();
        assert_eq!(
            error(""),
            "line 1: the notes have too few rows: 0 instead of 6"
        );
        assert_eq!(
            error("\n. . . . . .\n. . . . . .\n\n"),
            "line 3: the notes have too few rows: 2 instead of 6"
        );
        assert_eq!(
            error(&format!("{ROWS}. . . . . .\n")),
            "line 7: the notes go on after the 6 rows of the board"
        );
        // A blank line between two rows is a row without a token.
        assert_eq!(
            error(&ROWS.replacen('\n', "\n\n", 1)),
            "line 2: the row has too few tokens: 0 instead of 6"
        );
        assert_eq!(
            error(&ROWS.replacen(" SR", "", 1)),
            "line 3: the row has too few tokens: 5 instead of 6"
        );
        assert_eq!(
            error(&ROWS.replacen(" SR", " S R", 1)),
            "line 3, token 7: the row goes on after the 6 columns of the board"
        );
        assert_eq!(
            error(&ROWS.replacen(" SR", " SX", 1)),
            "line 3, token 2: 'X' is not a hand: a note is `.` or made of the letters `R`, `P` and `S`"
        );
        assert_eq!(
            error(&ROWS.replacen(" SR", " S.", 1)),
            "line 3, token 2: '.' is not a hand: a note is `.` or made of the letters `R`, `P` and `S`"
        );
        assert_eq!(
            error(&ROWS.replacen(" SR", " SRS", 1)),
            "line 3, token 2: the hand 'S' stands there twice"
        );
    }
}
