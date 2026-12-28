//! The words for the reasons of a whole line.

use guchopa_core::Hand::{self, Paper as P, Rock as R, Scissors as S};
use guchopa_core::Line;
use guchopa_solver::logic::Reason;

use crate::explain::testing::told_where;

/// The words for the `line-count` of `hand` in `line` on the board that `text`
/// draws, line by line.
fn counted(line: Line, hand: Hand, text: &str) -> Vec<String> {
    counted_with_notes(line, hand, text, "")
}

/// The same for a player with these notes.
fn counted_with_notes(line: Line, hand: Hand, text: &str, notes: &str) -> Vec<String> {
    let here = (line, hand);
    told_where(
        |step| matches!(&step.reason, Reason::LineCount { line, hand, .. } if (*line, *hand) == here),
        text,
        notes,
    )
}

/// The words for the `hand-fit` of `hand` in `line` on the board that `text`
/// draws, line by line.
fn chosen(line: Line, hand: Hand, text: &str) -> Vec<String> {
    let here = (line, hand);
    told_where(
        |step| matches!(&step.reason, Reason::HandFit { line, hand, .. } if (*line, *hand) == here),
        text,
        "",
    )
}

/// The words for the `line-fit` of `line` on the board that `text` draws, line
/// by line.
fn completed(line: Line, text: &str) -> Vec<String> {
    let here = line;
    told_where(
        |step| matches!(&step.reason, Reason::LineFit { line, .. } if *line == here),
        text,
        "",
    )
}

#[test]
fn a_count_that_is_too_high_is_told_with_what_the_others_bring() {
    assert_eq!(
        counted(
            Line::Col(4),
            R,
            "hands=3
            +-------------+
            | . . . S=S . |
            |             |
            | . . P . . . |
            |             |
            | . . . . . . |
            |   v     ^   |
            | . . . . .<. |
            |     ^ ^ ^ v |
            | .=. . . . . |
            | v           |
            | . . . . R=R |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Column 5 holds rock in 1 cell and needs it in 1 more. Signs tie the empty cells in \
             rows 3 to 5 together: from top to bottom they are R P S, P S R or S R P. With rock \
             in row 2, the column would get rock in at least 2 more cells, 1 there and 1 in rows \
             3 to 5, but it needs only 1.",
            "So row 2, column 5 cannot be rock.",
            "In the notes, write PS (paper or scissors) for row 2, column 5.",
        ]
    );
    assert_eq!(
        counted(
            Line::Row(3),
            P,
            "hands=3
            +-------------+
            | . . R . . . |
            |       ^     |
            | . R . . . . |
            |   ^         |
            | .=. . . . . |
            |             |
            | . .<.>. .=. |
            | v           |
            | . . . R .<. |
            |   v         |
            | . . R . . . |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Row 4 holds no paper yet and needs it in 2 cells. Signs tie the empty cells in \
             columns 2 to 4 together: from left to right they are R P R, P S P or S R S. A sign \
             ties the empty cells in columns 5 and 6 together: they are R R, P P or S S. The \
             cell in column 3 cannot be rock: column 3 already holds rock in 2 cells, as many as \
             a column may hold. That rules out S R S in columns 2 to 4. With P P in columns 5 \
             and 6, the row would get paper in at least 3 more cells, 2 there and at least 1 in \
             columns 2 to 4, but it needs only 2. That leaves R R or S S in columns 5 and 6.",
            "So in row 4, the cells in columns 5 and 6 cannot be paper.",
            "In the notes of row 4, write RS (rock or scissors) in columns 5 and 6.",
        ]
    );
    assert_eq!(
        counted(
            Line::Row(4),
            P,
            "hands=3
            +-------------+
            | . R . R<P . |
            |             |
            | R<P . S=S . |
            |             |
            | . R>S R<P . |
            |             |
            | R S P P S R |
            |             |
            | . S S . R . |
            |   v ^       |
            | . P R . R>S |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Row 5 holds no paper yet and needs it in 2 cells. The cell in column 1 cannot be \
             rock: column 1 already holds rock in 2 cells, as many as a column may hold. The \
             cells in columns 1, 4 and 6 cannot be scissors: row 5 already holds scissors in 2 \
             cells, as many as a row may hold. The cell in column 4 cannot be rock: column 4 \
             already holds rock in 2 cells, as many as a column may hold. With paper in column \
             6, the row would get paper in at least 3 more cells, 1 there and 1 in each of \
             columns 1 and 4, but it needs only 2. That leaves only rock for the cell in column \
             6.",
            "So row 5, column 6 is rock.",
        ]
    );
    assert_eq!(
        counted(
            Line::Row(1),
            R,
            "hands=3
            +-------------+
            | . . .>. . . |
            |             |
            | .<.>.<. . R |
            | =           |
            | . .=. . . . |
            | v   ^   v   |
            | . . .<. . . |
            |   =       v |
            | . . . . . . |
            | =           |
            | . . . . . . |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Row 2 holds rock in 1 cell and needs it in 1 more. Signs tie the empty cells in \
             columns 1 to 4 together: from left to right they are R P R P, P S P S or S R S R. \
             With R P R P or S R S R in columns 1 to 4, the row would get rock in at least 2 \
             more cells, but it needs only 1. That leaves only P S P S in columns 1 to 4.",
            "So in row 2, the cells in columns 1 and 3 are paper, and the cells in columns 2 and \
             4 are scissors.",
        ]
    );
}

#[test]
fn a_count_that_is_too_low_is_told_with_what_the_others_can_bring() {
    assert_eq!(
        counted(
            Line::Col(3),
            R,
            "hands=3
            +-------------+
            | R P . S S . |
            |   v   v ^   |
            | P R>S P R>S |
            | =           |
            | P>R . . . . |
            |             |
            | S . . . .<. |
            |       ^   = |
            | S . . . P . |
            |       ^ =   |
            | R . . . P . |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Column 4 holds no rock yet and needs it in 2 cells. Signs tie the empty cells in \
             rows 4 to 6 together: from top to bottom they are R P S, P S R or S R P. With no \
             rock in row 3, the column would get rock in at most 1 more cell, none there and 1 \
             in rows 4 to 6, but it needs 2.",
            "So row 3, column 4 is rock.",
        ]
    );
    assert_eq!(
        counted(
            Line::Col(5),
            R,
            "hands=3
            +-------------+
            | . . . P S P |
            |         ^   |
            | . . . R R . |
            |             |
            | . P P . . S |
            |             |
            | . . . . . . |
            | v   ^     ^ |
            | . . . . P . |
            |             |
            | R S . . P . |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Column 6 holds no rock yet and needs it in 2 cells. A sign ties the empty cells in \
             rows 4 and 5 together: from top to bottom they are R P, P S or S R. The cell in row \
             2 cannot be rock: row 2 already holds rock in 2 cells, as many as a row may hold. \
             With P S in rows 4 and 5, the column would get rock in at most 1 more cell, none \
             there and at most 1 in row 6, but it needs 2. With no rock in row 6, the column \
             would get rock in at most 1 more cell, none there and at most 1 in rows 4 and 5, \
             but it needs 2. That leaves R P or S R in rows 4 and 5.",
            "So in column 6, the cell in row 4 cannot be paper, the cell in row 5 cannot be \
             scissors, and the cell in row 6 is rock.",
            "In the notes of column 6, write RS (rock or scissors) in row 4, and RP (rock or \
             paper) in row 5.",
        ]
    );
    assert_eq!(
        counted(
            Line::Col(5),
            P,
            "hands=3
            +-------------+
            | . P P R S . |
            |     v ^     |
            | S R R P P S |
            |             |
            | . . P S R P |
            |             |
            | P P R S S<R |
            |             |
            | P . S<R<P . |
            |             |
            | .<. S P>R . |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Column 6 holds paper in 1 cell and needs it in 1 more. The cell in row 1 cannot be \
             paper: row 1 already holds paper in 2 cells, as many as a row may hold. The cell in \
             row 5 cannot be paper: row 5 already holds paper in 2 cells, as many as a row may \
             hold. With no paper in row 6, the column would get no more paper, but it needs 1.",
            "So row 6, column 6 is paper.",
        ]
    );
    assert_eq!(
        counted(
            Line::Col(5),
            P,
            "hands=3
            +-------------+
            | . P P R S . |
            |     v ^     |
            | S R R P P S |
            |             |
            | . . P . . . |
            |             |
            | . . . . S<R |
            |             |
            | P . S<R<P . |
            |             |
            | .<. . .>. . |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Column 6 holds no paper yet and needs it in 2 cells. The cell in row 1 cannot be \
             paper: row 1 already holds paper in 2 cells, as many as a row may hold. The cell in \
             row 5 cannot be paper: row 5 already holds paper in 2 cells, as many as a row may \
             hold. With no paper in one of the cells in rows 3 and 6, the column would get paper \
             in at most 1 more cell, the other one, but it needs 2.",
            "So in column 6, the cells in rows 3 and 6 are paper.",
        ]
    );
    assert_eq!(
        counted(
            Line::Row(7),
            R,
            "hands=3
            +-------------------+
            | . R .=. . . R . . |
            |   =             ^ |
            | R R . . . P . S . |
            | v               v |
            | S . . . . . . .>. |
            |                   |
            | . . . P>R . . . . |
            |     ^             |
            | . R . . . . .>. . |
            |                   |
            | P P . . .>. . . . |
            | v       ^         |
            | R<P R>S<R>S P . . |
            |     v       =     |
            | P S S>P . . P . . |
            | =     =           |
            | P . . P>R . R S S |
            +-------------------+",
        ),
        [
            "line-count (hard)",
            "Row 8 holds no rock yet and needs it in 3 cells. The cell in column 5 cannot be \
             rock: column 5 already holds rock in 3 cells, as many as a column may hold. The \
             cells in columns 5, 6, 8 and 9 cannot be paper: row 8 already holds paper in 3 \
             cells, as many as a row may hold. With no rock in one of the cells in columns 6, 8 \
             and 9, the row would get rock in at most 2 more cells, the other 2, but it needs 3.",
            "So in row 8, the cells in columns 6, 8 and 9 are rock.",
        ]
    );
    assert_eq!(
        counted(
            Line::Row(3),
            R,
            "hands=3
            +-------------------+
            | P . . . P . . . . |
            |       ^           |
            | .=.<. . . .=. . R |
            |       =         = |
            | . . R . . . . . R |
            |                   |
            | S . S>P .<. S . P |
            |                   |
            | R R . .=. R . . . |
            |                   |
            | .=. . R . . . . S |
            |                 v |
            | . . . . . . . R<P |
            |                   |
            | . . .<. . . . R . |
            | ^ ^               |
            | .<. .=. . . .<.>. |
            +-------------------+",
        ),
        [
            "line-count (hard)",
            "Row 4 holds no rock yet and needs it in 3 cells. A sign ties the empty cells in \
             columns 5 and 6 together: from left to right they are R P, P S or S R. The cells in \
             columns 2, 5, 6 and 8 cannot be scissors: row 4 already holds scissors in 3 cells, \
             as many as a row may hold. That rules out P S and S R in columns 5 and 6. With no \
             rock in one of the cells in columns 2 and 8, the row would get rock in at most 2 \
             more cells, 1 in columns 5 and 6 and 1 in the other, but it needs 3.",
            "So in row 4, the cells in columns 2 and 8 are rock.",
        ]
    );
    assert_eq!(
        counted_with_notes(
            Line::Col(1),
            S,
            "hands=3
            +-------------------------+
            | S . . S P R . S . . . . |
            | ^             v   v     |
            | R . . . R R . P R . P S |
            |         =     ^       = |
            | R=R . . R P>R S . P S=S |
            |         v           =   |
            | P=P R R>S R S . . R>S P |
            | =   v               ^   |
            | P P S . P R . R . . R R |
            |       ^ =               |
            | S . . . P S<R . . . . P |
            |           v ^           |
            | S . P S S>P P . . . R R |
            | ^   =                   |
            | R R P S R S S R<P S>P P |
            | ^           =         ^ |
            | P P S R=R<P S S . R=R S |
            | =     ^       ^   =     |
            | P P . P<S>P R R S R R S |
            |           ^             |
            | S . . . P S R<P .>. S . |
            |                     v   |
            | R . S . S S P .<. P P R |
            +-------------------------+",
            ". . . . . RP . . . . . .
             . . . . . RP . . . . . .
             . . . PS . RP . PS PS . . .
             . . . . . . . . . . . .
             . . . . . RP . . . . . .
             . . . . . . . . . . . .
             . . . . . . . . . . . .
             . . . . . . . . . . . .
             . . . . . . . . . . . .
             . . . . . . . . . . . .
             . RP RP RP . . . . . . . .
             . RP . . . . . . . . . .",
        ),
        [
            "line-count (hard)",
            "Column 2 holds no scissors yet and needs it in 4 cells. The cells in rows 1, 2, 6, \
             7, 11 and 12 cannot be paper: column 2 already holds paper in 4 cells, as many as a \
             column may hold. The cell in row 2 cannot be rock: row 2 already holds rock in 4 \
             cells, as many as a row may hold. The cells in rows 11 and 12 cannot be scissors: \
             their notes leave scissors out. With no scissors in one of the cells in rows 1, 6 \
             and 7, the column would get scissors in at most 3 more cells, 1 in row 2 and 1 in \
             each of the others, but it needs 4.",
            "So in column 2, the cells in rows 1, 6 and 7 are scissors.",
        ]
    );
}

#[test]
fn what_is_out_from_the_start_takes_ways_of_a_group_with_it() {
    assert_eq!(
        counted(
            Line::Col(1),
            R,
            "hands=3
            +-------------+
            | .>.=. . . P |
            |   ^         |
            | . . . . P<S |
            |           v |
            | . . .>. . P |
            |           v |
            | S R . . . R |
            | ^         v |
            | R P . R S S |
            | ^     v ^   |
            | P S P S R R |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Column 2 holds rock in 1 cell and needs it in 1 more. A sign ties the empty cells \
             in rows 1 and 2 together: from top to bottom they are R P, P S or S R. The cell in \
             row 1 cannot be paper: if it were, the = sign to row 1, column 3 would ask for \
             paper there as well; but row 1 has no room for two more: it holds paper in 1 cell \
             and may hold it in 2. That rules out P S in rows 1 and 2. With rock in row 3, the \
             column would get rock in at least 2 more cells, 1 there and 1 in rows 1 and 2, but \
             it needs only 1.",
            "So row 3, column 2 cannot be rock.",
            "In the notes, write PS (paper or scissors) for row 3, column 2.",
        ]
    );
    assert_eq!(
        counted(
            Line::Col(2),
            R,
            "hands=3
            +-------------+
            | . S P .>. . |
            |       v   v |
            | . . . P . . |
            |     ^       |
            | . . . S S . |
            |   ^         |
            | . . P . . . |
            |     ^   ^   |
            | . . S . S . |
            |             |
            | . . . . . . |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Column 3 holds no rock yet and needs it in 2 cells. A sign ties the empty cells in \
             rows 2 and 3 together: from top to bottom they are R P, P S or S R. The cells in \
             rows 2, 3 and 6 cannot be paper: column 3 already holds paper in 2 cells, as many \
             as a column may hold. That rules out R P and P S in rows 2 and 3. With no rock in \
             row 6, the column would get rock in at most 1 more cell, none there and 1 in rows 2 \
             and 3, but it needs 2.",
            "So row 6, column 3 is rock.",
        ]
    );
    assert_eq!(
        counted(
            Line::Col(8),
            S,
            "hands=3
            +-------------------+
            | .=. . . . R . . . |
            |               ^   |
            | P . . P . . . . R |
            |     ^           = |
            | . . .<. . .>. P>R |
            |           v       |
            | . . P . . . . .<. |
            | v               = |
            | .>. P . . R<P .=. |
            |                   |
            | . .>. . . . S . . |
            |                 = |
            | R<P . . . . P . . |
            |                   |
            | . . .>. . S . S . |
            |                   |
            | .>. . . P=P .>. R |
            +-------------------+",
        ),
        [
            "line-count (hard)",
            "Column 9 holds no scissors yet and needs it in 3 cells. A sign ties the empty cells \
             in rows 4 and 5 together: from top to bottom they are R R, P P or S S. A sign ties \
             the empty cells in rows 6 and 7 together: they are R R, P P or S S. The cells in \
             rows 1, 4, 6 and 8 cannot be rock: column 9 already holds rock in 3 cells, as many \
             as a column may hold. That rules out R R in rows 4 and 5, and R R in rows 6 and 7. \
             The cell in row 5 cannot be paper: if it were, the = sign to row 5, column 8 would \
             ask for paper there as well; but row 5 has no room for two more: it holds paper in \
             2 cells and may hold it in 3. That rules out P P in rows 4 and 5. With S S in rows \
             6 and 7, the column would get scissors in at least 4 more cells, 2 there and 2 in \
             rows 4 and 5, but it needs only 3. That leaves only P P in rows 6 and 7.",
            "So in column 9, the cells in rows 6 and 7 are paper.",
        ]
    );
}

#[test]
fn the_choices_for_a_hand_are_told_with_what_is_wrong_with_the_others() {
    assert_eq!(
        chosen(
            Line::Row(4),
            S,
            "hands=3
            +-------------+
            | . .>. . P S |
            |       v   v |
            | . . P . S>P |
            |             |
            | . R S . . S |
            |             |
            | . P .>. . . |
            |             |
            | .=. .=.<. . |
            |             |
            | . . . P . . |
            +-------------+",
        ),
        [
            "hand-fit (hard)",
            "Row 5 holds no scissors yet and needs it in 2 cells. A sign ties the empty cells in \
             columns 1 and 2 together: from left to right they are R R, P P or S S. Signs tie \
             the empty cells in columns 3 to 5 together: they are R R P, P P S or S S R. The \
             cell in column 6 cannot be scissors: column 6 already holds scissors in 2 cells, as \
             many as a column may hold. The row has to take the 2 scissors that it needs in one \
             of 2 ways: in columns 1 and 2, or in columns 3 and 4. Every other choice takes a \
             cell that cannot be scissors, or does not go with what is left in columns 1 and 2 \
             or in columns 3 to 5. Neither of the two ways goes with P P S in columns 3 to 5. \
             That leaves R R P or S S R in columns 3 to 5.",
            "So in row 5, the cells in columns 3 and 4 cannot be paper, and the cell in column 5 \
             cannot be scissors.",
            "In the notes of row 5, write RS (rock or scissors) in columns 3 and 4, and RP (rock \
             or paper) in column 5.",
        ]
    );
    assert_eq!(
        chosen(
            Line::Row(1),
            R,
            "hands=3
            +-------------+
            | . . .>. . . |
            |             |
            | .<.>.<. . R |
            | =           |
            | . .=. . . . |
            | v   ^   v   |
            | . . .<. . . |
            |   =       v |
            | . . . . . . |
            | =           |
            | . . . . . . |
            +-------------+",
        ),
        [
            "hand-fit (hard)",
            "Row 2 holds rock in 1 cell and needs it in 1 more. Signs tie the empty cells in \
             columns 1 to 4 together: from left to right they are R P R P, P S P S or S R S R. \
             The row has to take the one rock that it needs in column 5. No other choice goes \
             with what is left in columns 1 to 4. This way does not go with R P R P or S R S R \
             in columns 1 to 4. This way has rock in column 5. That leaves only P S P S in \
             columns 1 to 4.",
            "So in row 2, the cells in columns 1 and 3 are paper, the cells in columns 2 and 4 \
             are scissors, and the cell in column 5 is rock.",
        ]
    );
    assert_eq!(
        chosen(
            Line::Col(0),
            P,
            "hands=3
            +-------------+
            | . . . .<.>. |
            | v       v   |
            | . . . . . . |
            |       ^ v   |
            | P .<.>. . . |
            |     =       |
            | . . . . . . |
            | ^ v   v     |
            | . . . . . . |
            | ^           |
            | . . . . .<. |
            +-------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 1 holds paper in 1 cell and needs it in 1 more. A sign ties the empty cells \
             in rows 1 and 2 together: from top to bottom they are R S, P R or S P. Signs tie \
             the empty cells in rows 4 to 6 together: they are R P S, P S R or S R P. The column \
             has to take the one paper that it needs in one of 3 ways: in row 4, in row 5, or in \
             row 6. No other choice goes with what is left in rows 4 to 6. None of the 3 ways \
             goes with P R or S P in rows 1 and 2. That leaves only R S in rows 1 and 2.",
            "So in column 1, the cell in row 1 is rock, and the cell in row 2 is scissors.",
        ]
    );
    assert_eq!(
        chosen(
            Line::Col(3),
            R,
            "hands=3
            +-------------+
            | .<. . . S . |
            |             |
            | P . .>S R>S |
            |             |
            | S R S<R P=P |
            |   v v   =   |
            | . S P . P . |
            |     v       |
            | P S R>S R P |
            | v   v       |
            | R P S P S R |
            +-------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 4 holds rock in 1 cell and needs it in 1 more. The cells in rows 1 and 4 \
             cannot be scissors: column 4 already holds scissors in 2 cells, as many as a column \
             may hold. The cell in row 4 cannot be paper: row 4 already holds paper in 2 cells, \
             as many as a row may hold. The column has to take the one rock that it needs in row \
             4. Every other choice leaves out a cell that can only be rock. This way has no rock \
             in row 1. That leaves only paper for the cell in row 1.",
            "So row 1, column 4 is paper.",
        ]
    );
    assert_eq!(
        chosen(
            Line::Col(2),
            R,
            "hands=3
            +-------------------+
            | . R<P . P . . . . |
            |                   |
            | . . . . . . .>. . |
            |                   |
            | . R S>. . . S . . |
            |   =       =       |
            | R R<P S=S . . . . |
            |   v   =     ^     |
            | . S R S R . . . . |
            |           ^ =   ^ |
            | . . . .<. . . .=. |
            |                   |
            | . . . . .>. P>R . |
            |         v         |
            | S . P . .>. S . . |
            |     ^   ^   ^     |
            | S P S R . S<R . . |
            +-------------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 3 holds rock in 1 cell and needs it in 2 more. The cells in rows 2, 6 and 7 \
             cannot be paper: column 3 already holds paper in 3 cells, as many as a column may \
             hold. The column has to take the 2 rock that it needs in one of 2 ways: in rows 2 \
             and 6, or in rows 2 and 7. Every other choice makes three in a row. Both ways have \
             rock in row 2.",
            "So row 2, column 3 is rock.",
        ]
    );
    assert_eq!(
        chosen(
            Line::Col(1),
            P,
            "hands=3
            +-------------------+
            | R=R . S . . .<P . |
            |         ^       ^ |
            | P . . . . . . . . |
            |                   |
            | S . . S . . . . . |
            |           =       |
            | . .>. .>. . P . . |
            |   ^               |
            | R . . . . . . . R |
            | ^               v |
            | . R . . .<. . . . |
            |           ^       |
            | . R . . . . R . . |
            |     v     ^     v |
            | .<.=. . . R . P P |
            |     ^             |
            | . . . . R P . . . |
            +-------------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 2 holds no paper yet and needs it in 3 cells. A sign ties the empty cells in \
             rows 4 and 5 together: from top to bottom they are R P, P S or S R. The cells in \
             rows 2, 3, 4, 5, 8 and 9 cannot be rock: column 2 already holds rock in 3 cells, as \
             many as a column may hold. That rules out R P and S R in rows 4 and 5. The cell in \
             row 8 cannot be paper: if it were, the = sign to row 8, column 3 would ask for \
             paper there as well; but row 8 has no room for two more: it holds paper in 2 cells \
             and may hold it in 3. The column has to take the 3 paper that it needs in one of 2 \
             ways: in rows 2, 4 and 9, or in rows 3, 4 and 9. Every other choice takes a cell \
             that cannot be paper, does not go with what is left in rows 4 and 5, or makes three \
             in a row. Both ways have paper in row 9.",
            "So row 9, column 2 is paper.",
        ]
    );
}

#[test]
fn a_choice_that_an_x_sign_forbids_is_named() {
    assert_eq!(
        chosen(
            Line::Col(4),
            P,
            "hands=3
            +-------------------+
            | .x. .x.x. . . . . |
            | x =     x x x x   |
            | .x. . .x.x.x.x.xS |
            | x     x         x |
            | .xS . .x. S .x. . |
            | x           x     |
            | . . . . SxPx.x.x. |
            |   x x x x         |
            | . . P P R S=S .x. |
            | x x   x           |
            | .x.x. RxS . .x.x. |
            |   x     =   x x   |
            | .x.x.x. S .x.x.x. |
            |   x           x x |
            | Px.x.x.x.x. . . R |
            |   x x x       x x |
            | .x. PxSxRx. . . . |
            +-------------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 5 holds no paper yet and needs it in 3 cells. The cells in rows 1, 2, 3 and \
             8 cannot be scissors: column 5 already holds scissors in 3 cells, as many as a \
             column may hold. The column has to take the 3 paper that it needs in one of 3 ways: \
             in rows 1, 2 and 8, in rows 1, 3 and 8, or in rows 2, 3 and 8. Every other choice \
             makes three in a row. Paper in rows 1, 2 and 8 would break the x sign between rows \
             1 and 2, but the step does not need that. All 3 ways have paper in row 8.",
            "So row 8, column 5 is paper.",
        ]
    );
    // One sign can forbid several choices.
    assert_eq!(
        chosen(
            Line::Col(0),
            P,
            "hands=3
            +-------------------+
            | . . . . . . . . . |
            | x                 |
            | . R R S S R S . . |
            |                   |
            | . . . . . . . . . |
            | =                 |
            | . . . . . . . . . |
            |                   |
            | R . . . . . . . . |
            |                   |
            | . . . . . . . . . |
            |                   |
            | S . . . . . . . . |
            |                   |
            | . . . . . . . . . |
            |                   |
            | R . . . . . . . . |
            +-------------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 1 holds no paper yet and needs it in 3 cells. A sign ties the empty cells in \
             rows 3 and 4 together: from top to bottom they are R R, P P or S S. The cell in row \
             2 cannot be rock: row 2 already holds rock in 3 cells, as many as a row may hold. \
             It cannot be scissors: row 2 already holds scissors in 3 cells, as many as a row \
             may hold. The cell in row 3 cannot be rock: if it were, the = sign to row 4, column \
             1 would ask for rock there as well; but column 1 has no room for two more: it holds \
             rock in 2 cells and may hold it in 3. That rules out R R in rows 3 and 4. The \
             column has to take the 3 paper that it needs in one of 3 ways: in rows 1, 2 and 6, \
             in rows 1, 2 and 8, or in rows 2, 6 and 8. Every other choice leaves out a cell \
             that can only be paper, does not go with what is left in rows 3 and 4, or makes \
             three in a row. Paper in rows 1, 2 and 6 or in rows 1, 2 and 8 would break the x \
             sign between rows 1 and 2, but the step does not need that. None of the 3 ways goes \
             with P P in rows 3 and 4. That leaves only S S in rows 3 and 4.",
            "So in column 1, the cells in rows 3 and 4 are scissors.",
        ]
    );
    // Two signs can forbid one each.
    assert_eq!(
        chosen(
            Line::Col(6),
            P,
            "hands=3
            +-------------------+
            | . . . . . . . . . |
            |                   |
            | . . . . . . S . . |
            |                   |
            | . . . . . . . . . |
            |             x     |
            | . . . . . . . . . |
            |             x     |
            | . . . . . . . . . |
            |                   |
            | . . . . . . S . . |
            |                   |
            | . . . . . . R . . |
            |                   |
            | . . . . . . R . . |
            |                   |
            | . . . . . . S . . |
            +-------------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 7 holds no paper yet and needs it in 3 cells. The cells in rows 1, 3, 4 and \
             5 cannot be scissors: column 7 already holds scissors in 3 cells, as many as a \
             column may hold. The column has to take the 3 paper that it needs in one of 3 ways: \
             in rows 1, 3 and 4, in rows 1, 3 and 5, or in rows 1, 4 and 5. Every other choice \
             makes three in a row. Paper in rows 1, 3 and 4 would break the x sign between rows \
             3 and 4, and paper in rows 1, 4 and 5 would break the x sign between rows 4 and 5, \
             but the step does not need that. All 3 ways have paper in row 1.",
            "So row 1, column 7 is paper.",
        ]
    );
    // Where the line needs two, the sign joins them.
    assert_eq!(
        chosen(
            Line::Col(4),
            S,
            "hands=3
            +-------------+
            | .x. . . . . |
            |         x x |
            | . R . .<. . |
            |         v   |
            | R . . . . R |
            |             |
            | . . . S P . |
            |             |
            | R . . . R . |
            |     ^       |
            | . S S . . . |
            +-------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 5 holds no scissors yet and needs it in 2 cells. A sign ties the empty cells \
             in rows 2 and 3 together: from top to bottom they are R S, P R or S P. The cell in \
             row 3 cannot be rock: row 3 already holds rock in 2 cells, as many as a row may \
             hold. That rules out P R in rows 2 and 3. The cell in row 6 cannot be scissors: row \
             6 already holds scissors in 2 cells, as many as a row may hold. The column has to \
             take the 2 scissors that it needs in one of 2 ways: in rows 1 and 2, or in rows 1 \
             and 3. Every other choice takes a cell that cannot be scissors, or does not go with \
             what is left in rows 2 and 3. Scissors in rows 1 and 2 would break the x sign \
             between them, but the step does not need that. Both ways have scissors in row 1.",
            "So row 1, column 5 is scissors.",
        ]
    );
}

#[test]
fn what_the_choices_agree_on_is_told() {
    assert_eq!(
        chosen(
            Line::Row(0),
            P,
            "hands=3
            +-------------+
            | R>S . .>.>. |
            |   =         |
            | . . .>. . . |
            | ^           |
            | .<R . . . R |
            |     ^       |
            | . . .=. . . |
            |             |
            | . . . . . R |
            |       v     |
            | .>. . . . . |
            +-------------+",
        ),
        [
            "hand-fit (hard)",
            "Row 1 holds no paper yet and needs it in 2 cells. Signs tie the empty cells in \
             columns 4 to 6 together: from left to right they are R S P, P R S or S P R. The \
             cell in column 6 cannot be rock: column 6 already holds rock in 2 cells, as many as \
             a column may hold. That rules out S P R in columns 4 to 6. The row has to take the \
             2 paper that it needs in one of 2 ways: in columns 3 and 4, or in columns 3 and 6. \
             No other choice goes with what is left in columns 4 to 6. Both ways have paper in \
             column 3.",
            "So row 1, column 3 is paper.",
        ]
    );
    assert_eq!(
        chosen(
            Line::Col(4),
            S,
            "hands=3
            +-------------+
            | .<. P>R P . |
            |         v   |
            | .=. .=. R . |
            |             |
            | . . . . .>. |
            |       ^ ^   |
            | . . .>. . . |
            |         ^ v |
            | .<.<. . .>. |
            |     v       |
            | . . . . . . |
            +-------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 5 holds no scissors yet and needs it in 2 cells. Signs tie the empty cells \
             in rows 3 to 5 together: from top to bottom they are R P S, P S R or S R P. The \
             column has to take the 2 scissors that it needs in one of 3 ways: in rows 3 and 6, \
             in rows 4 and 6, or in rows 5 and 6. No other choice goes with what is left in rows \
             3 to 5. All 3 ways have scissors in row 6.",
            "So row 6, column 5 is scissors.",
        ]
    );
    assert_eq!(
        chosen(
            Line::Col(4),
            R,
            "hands=3
            +-------------+
            | .<. P>R P . |
            |         v   |
            | .=. .=. R . |
            |             |
            | . . . . .>. |
            |       ^ ^   |
            | . . .>. . . |
            |         ^ v |
            | .<.<. . .>. |
            |     v       |
            | . . . . . . |
            +-------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 5 holds rock in 1 cell and needs it in 1 more. Signs tie the empty cells in \
             rows 3 to 5 together: from top to bottom they are R P S, P S R or S R P. The column \
             has to take the one rock that it needs in one of 3 ways: in row 3, in row 4, or in \
             row 5. No other choice goes with what is left in rows 3 to 5. None of the 3 ways \
             has rock in row 6.",
            "So row 6, column 5 cannot be rock.",
            "In the notes, write PS (paper or scissors) for row 6, column 5.",
        ]
    );
}

#[test]
fn a_step_that_fills_cells_and_rules_hands_out_says_both() {
    assert_eq!(
        counted(
            Line::Col(4),
            P,
            "hands=3
            +-------------+
            | . . . . .<. |
            |   v     ^   |
            | . . . .=. . |
            |   v     ^ v |
            | . . S P . . |
            |       ^     |
            | R R P S . . |
            |             |
            | . S=S R P>. |
            |             |
            | . P . . . . |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Column 5 holds paper in 1 cell and needs it in 1 more. Signs tie the empty cells in \
             rows 1 to 3 together: from top to bottom they are R P S, P S R or S R P. The cell \
             in row 4 cannot be rock: row 4 already holds rock in 2 cells, as many as a row may \
             hold. With paper in row 4 or 6, the column would get paper in at least 2 more \
             cells, 1 there and 1 in rows 1 to 3, but it needs only 1. That leaves only scissors \
             for the cell in row 4.",
            "So in column 5, the cell in row 4 is scissors, and the cell in row 6 cannot be \
             paper.",
            "In the notes, write RS (rock or scissors) for row 6, column 5.",
        ]
    );
    assert_eq!(
        chosen(
            Line::Col(4),
            P,
            "hands=3
            +-------------+
            | . . . . .<. |
            |   v     ^   |
            | . . . .=. . |
            |   v     ^ v |
            | . . S P . . |
            |       ^     |
            | R R P S . . |
            |             |
            | . S=S R P>. |
            |             |
            | . P . . . . |
            +-------------+",
        ),
        [
            "hand-fit (hard)",
            "Column 5 holds paper in 1 cell and needs it in 1 more. Signs tie the empty cells in \
             rows 1 to 3 together: from top to bottom they are R P S, P S R or S R P. The cell \
             in row 4 cannot be rock: row 4 already holds rock in 2 cells, as many as a row may \
             hold. The column has to take the one paper that it needs in one of 3 ways: in row \
             1, in row 2, or in row 3. No other choice goes with what is left in rows 1 to 3. \
             None of the 3 ways has paper in row 4 or 6. That leaves only scissors for the cell \
             in row 4.",
            "So in column 5, the cell in row 4 is scissors, and the cell in row 6 cannot be \
             paper.",
            "In the notes, write RS (rock or scissors) for row 6, column 5.",
        ]
    );
}

#[test]
fn the_ways_to_complete_a_line_are_listed_with_the_rules() {
    assert_eq!(
        completed(
            Line::Col(1),
            "hands=3
            +-------------+
            | P=P S<R R S |
            |       v   v |
            | . . P S<R P |
            |   =         |
            | S . . . . . |
            |     v       |
            | P . . . . S |
            |             |
            | . . . . . . |
            |   v         |
            | . . . .=. R |
            +-------------+",
        ),
        [
            "line-fit (hard)",
            "In column 2, the cell in row 3 cannot be paper: if it were, the = sign to row 2, \
             column 2 would ask for paper there as well; but column 2 has no room for two more: \
             it holds paper in 1 cell and may hold it in 2. That also rules out paper for the \
             cell in row 2. With that, column 2 can be completed in 2 ways, from top to bottom: \
             P R R S S P and P S S R P R. These are all the ways to fill the column without a \
             hand that is out and without breaking a rule: the column needs 2 more rock, 1 more \
             paper and 2 more scissors, an = sign joins the cells in rows 2 and 3, a v sign \
             joins the cells in rows 5 and 6, and no three equal hands may stand in a row. A \
             hand that a cell holds in none of them is out there.",
            "So in column 2, the cell in row 4 cannot be paper, the cell in row 5 cannot be \
             rock, and the cell in row 6 cannot be scissors.",
            "In the notes of column 2, write RS (rock or scissors) in row 4, PS (paper or \
             scissors) in row 5, and RP (rock or paper) in row 6.",
        ]
    );
    assert_eq!(
        completed(
            Line::Col(2),
            "hands=3
            +-------------+
            | R . . . . . |
            |     ^     ^ |
            | . S . . . P |
            |             |
            | . . R . . . |
            |             |
            | . . . . . . |
            |         v   |
            | . . .<. . . |
            |     ^   =   |
            | . .>P .>R . |
            +-------------+",
        ),
        [
            "line-fit (hard)",
            "Column 3 can be completed in one way only, from top to bottom: P S R S R P. Every \
             other way to fill the column breaks a rule: the column needs 1 more rock, 1 more \
             paper and 2 more scissors, ^ signs join the cells in rows 1 and 2 and in rows 5 and \
             6, and no three equal hands may stand in a row.",
            "So in column 3, the cell in row 1 is paper, the cells in rows 2 and 4 are scissors, \
             and the cell in row 5 is rock.",
        ]
    );
    assert_eq!(
        completed(
            Line::Col(0),
            "hands=3
            +-------------+
            | . .>. . . . |
            | v           |
            | R>S>P S . . |
            |           ^ |
            | S . . . . . |
            |       v =   |
            | . R . . P . |
            | v           |
            | .>. . . .>. |
            |             |
            | . . . . . P |
            +-------------+",
        ),
        [
            "line-fit (hard)",
            "Column 1 can be completed in 3 ways, from top to bottom: P R S R S P, P R S P R S \
             and P R S S P R. These are all the ways to fill the column without breaking a rule: \
             the column needs 1 more rock, 2 more paper and 1 more scissors, v signs join the \
             cells in rows 1 and 2 and in rows 4 and 5, and no three equal hands may stand in a \
             row. A cell that holds the same hand in all of them is certain.",
            "So row 1, column 1 is paper.",
        ]
    );
    assert_eq!(
        completed(
            Line::Row(5),
            "hands=3
            +-------------+
            | . . .<. . . |
            |             |
            | .>. . . . S |
            | v         ^ |
            | . . . . . . |
            | ^   =   v   |
            | . . . . .>. |
            |             |
            | .=. . . R . |
            |           ^ |
            | R P>. . S . |
            +-------------+",
        ),
        [
            "line-fit (hard)",
            "Row 6 can be completed in 2 ways, from left to right: R P R P S S and R P R S S P. \
             These are all the ways to fill the row without breaking a rule: the row needs 1 \
             more rock, 1 more paper and 1 more scissors, a > sign joins the cells in columns 2 \
             and 3, and no three equal hands may stand in a row. A cell that holds the same hand \
             in all of them is certain, and a hand that a cell holds in none of them is out \
             there.",
            "So in row 6, the cell in column 3 is rock, and the cells in columns 4 and 6 cannot \
             be rock.",
            "In the notes of row 6, write PS (paper or scissors) in columns 4 and 6.",
        ]
    );
}

#[test]
fn a_longer_list_of_ways_is_told_in_the_same_words() {
    assert_eq!(
        completed(
            Line::Row(1),
            "hands=3
            +-------------+
            | .>. . . P . |
            |       v     |
            | .=. . . .<. |
            |     v   v   |
            | . R . S . . |
            |       v     |
            | S=S P P R=R |
            |             |
            | . R . . . . |
            | v           |
            | . . .<. . . |
            +-------------+",
        ),
        [
            "long-line-fit (expert)",
            "In row 2, the cell in column 1 cannot be rock: if it were, the = sign to row 2, \
             column 2 would ask for rock there as well; but column 2 already holds rock in 2 \
             cells, as many as a column may hold. That also rules out rock for the cell in column \
             2. With that, row 2 can be completed in 4 ways, from left to right: P P R S S R, P P \
             S R S R, S S R P R P and S S P R R P. These are all the ways to fill the row without \
             a hand that is out and without breaking a rule: the row needs 2 more rock, 2 more \
             paper and 2 more scissors, an = sign joins the cells in columns 1 and 2, a < sign \
             joins the cells in columns 5 and 6, and no three equal hands may stand in a row. A \
             hand that a cell holds in none of them is out there.",
            "So in row 2, the cell in column 5 cannot be paper, and the cell in column 6 cannot be \
             scissors.",
            "In the notes of row 2, write RS (rock or scissors) in column 5, and RP (rock or \
             paper) in column 6.",
        ]
    );
    assert_eq!(
        completed(
            Line::Col(6),
            "hands=3
            +-------------------+
            | . . . . . . . . . |
            |                   |
            | . . . . . . . . . |
            |                   |
            | . . . . . . . . . |
            |                   |
            | . . . . . . . . . |
            |             v     |
            | . . . . . . . . . |
            |             ^     |
            | . . . . . . . . . |
            |             =     |
            | . . . S P R . . . |
            |             v     |
            | . . . . . . . . . |
            |         =         |
            | . . . . .=.>. . . |
            +-------------------+",
        ),
        [
            "long-line-fit (expert)",
            "In column 7, the cell in row 9 cannot be rock: if it were, the > sign to row 9, \
             column 6 would ask for paper there, which beats rock; then the = sign to row 9, \
             column 5 would ask for paper there as well; then the = sign to row 8, column 5 would \
             ask for paper there as well; but in column 5, rows 7 to 9 would then hold paper three \
             times in a row, because the cell in row 7 holds it already. With that, column 7 can \
             be completed in 6 ways, from top to bottom: R S S P R P P R S, P P S R S R R S P, P S \
             P R S R R S P, S R S P R P P R S, S P P R S R R S P and S S R P R P P R S. These are \
             all the ways to fill the column without a hand that is out and without breaking a \
             rule: the column needs 3 more rock, 3 more paper and 3 more scissors, v signs join \
             the cells in rows 4 and 5 and in rows 7 and 8, a ^ sign joins the cells in rows 5 and \
             6, an = sign joins the cells in rows 6 and 7, and no three equal hands may stand in a \
             row. A hand that a cell holds in none of them is out there.",
            "So in column 7, the cells in rows 4, 6 and 7 cannot be scissors, and the cells in \
             rows 5 and 8 cannot be paper.",
            "In the notes of column 7, write RP (rock or paper) in rows 4, 6 and 7, and RS (rock \
             or scissors) in rows 5 and 8.",
        ]
    );
}

#[test]
fn a_hand_that_a_way_along_the_signs_shows_is_told_with_it() {
    assert_eq!(
        completed(
            Line::Row(4),
            "hands=3
            +-------------+
            | . .=R<. P . |
            |             |
            | . P . . . . |
            |             |
            | . P . .<. . |
            |             |
            | R .<. . . . |
            |             |
            | .<. P .>. S |
            |             |
            | .>. . . . . |
            +-------------+",
        ),
        [
            "line-fit (hard)",
            "In row 5, the cell in column 1 cannot be rock: if it were, the < sign to row 5, \
             column 2 would ask for paper there, which beats rock; but column 2 already holds \
             paper in 2 cells, as many as a column may hold. That also rules out paper for the \
             cell in column 2. With that, row 5 can be completed in one way only, from left to \
             right: S R P P R S. Every other way to fill the row uses a hand that is out or \
             breaks a rule: the row needs 2 more rock, 1 more paper and 1 more scissors, a < \
             sign joins the cells in columns 1 and 2, a > sign joins the cells in columns 4 and \
             5, and no three equal hands may stand in a row.",
            "So in row 5, the cell in column 1 is scissors, the cells in columns 2 and 5 are \
             rock, and the cell in column 4 is paper.",
        ]
    );
    assert_eq!(
        completed(
            Line::Row(0),
            "hands=3
            +-------------+
            | R>S . .>.>. |
            |   =         |
            | . . .>. . . |
            | ^           |
            | .<R . . . R |
            |     ^       |
            | . . .=. . . |
            |             |
            | . . . . . R |
            |       v     |
            | .>. . . . . |
            +-------------+",
        ),
        [
            "line-fit (hard)",
            "In row 1, the cell in column 4 cannot be scissors: if it were, the > sign to row 1, \
             column 5 would ask for paper there, which loses to scissors; then the > sign to row \
             1, column 6 would ask for rock there, which loses to paper; but column 6 already \
             holds rock in 2 cells, as many as a column may hold. That also rules out paper for \
             the cell in column 5, and rock for the cell in column 6. With that, row 1 can be \
             completed in 2 ways, from left to right: R S P R S P and R S P P R S. These are all \
             the ways to fill the row without a hand that is out and without breaking a rule: \
             the row needs 1 more rock, 2 more paper and 1 more scissors, > signs join the cells \
             in columns 4 and 5 and in columns 5 and 6, and no three equal hands may stand in a \
             row. A cell that holds the same hand in all of them is certain.",
            "So row 1, column 3 is paper.",
        ]
    );
    assert_eq!(
        completed(
            Line::Row(1),
            "hands=3
            +-------------+
            | . S . P . . |
            |   ^   v     |
            | P>R S R . P |
            |         ^   |
            | . . . . . R |
            |             |
            | . . . .=. . |
            |       ^     |
            | . . .=. . R |
            |   v         |
            | . . . .<. . |
            +-------------+",
        ),
        [
            "line-fit (hard)",
            "In row 2, the cell in column 5 cannot be rock: row 2 already holds rock in 2 cells, \
             as many as a row may hold. It cannot be paper: row 2 already holds paper in 2 \
             cells, as many as a row may hold. With that, row 2 can be completed in one way \
             only, from left to right: P R S R S P. Every other way to fill the row uses a hand \
             that is out or breaks a rule: the row needs 1 more scissors, and no three equal \
             hands may stand in a row.",
            "So row 2, column 5 is scissors.",
        ]
    );
}

#[test]
fn what_is_left_for_cells_by_themselves_is_one_sentence() {
    assert_eq!(
        counted(
            Line::Col(2),
            P,
            "hands=3
            +-------------+
            | S . . P S R |
            | ^           |
            | R . . P=P S |
            |         v   |
            | . . . R R . |
            |             |
            | . . . S P R |
            |   v ^       |
            | R . . R S . |
            |         ^   |
            | . R<P S R . |
            +-------------+",
        ),
        [
            "line-count (hard)",
            "Column 3 holds paper in 1 cell and needs it in 1 more. A sign ties the empty cells \
             in rows 4 and 5 together: from top to bottom they are R P, P S or S R. The cell in \
             row 1 cannot be scissors: row 1 already holds scissors in 2 cells, as many as a row \
             may hold. The cell in row 2 cannot be paper: row 2 already holds paper in 2 cells, \
             as many as a row may hold. The cell in row 3 cannot be rock: row 3 already holds \
             rock in 2 cells, as many as a row may hold. The cell in row 5 cannot be rock: row 5 \
             already holds rock in 2 cells, as many as a row may hold. That rules out S R in \
             rows 4 and 5. With paper in row 1 or 3, the column would get paper in at least 2 \
             more cells, 1 there and 1 in rows 4 and 5, but it needs only 1. That leaves only \
             rock for the cell in row 1, and only scissors for the cell in row 3.",
            "So in column 3, the cell in row 1 is rock, and the cell in row 3 is scissors.",
        ]
    );
}
