//! The words for the what-ifs of the three-hand game.

use guchopa_core::Hand::{Rock as R, Scissors as S};
use guchopa_core::{Board, Cell, Dir, Edge, Violation};
use guchopa_solver::logic::{Action, Contradiction, Hint, LogicSolver, Reason, Step, Technique};

use crate::explain::hint_text;
use crate::explain::reader::Reader;
use crate::explain::testing::{puzzle, told, told_next, told_of};

#[test]
fn two_hands_for_a_cell_are_one_statement() {
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | . . . . . . |
            |             |
            | . . . . P . |
            |             |
            | . . . . . . |
            |         =   |
            | . S . R . . |
            | =         v |
            | . R . . . . |
            |             |
            | . . . . . . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 2 deductions",
            "Suppose row 5, column 1 holds rock.",
            "Now row 4, column 1 would have to be rock and paper at once:",
            "  - rock, because in column 1, an = sign joins the cells in rows 4 and 5: they hold \
             the same hand. The cell in row 5 holds rock.",
            "  - paper, because row 4 holds no paper yet and needs it in 2 cells. The cell in \
             column 5 cannot be paper: if it were, the = sign to row 3, column 5 would ask for \
             paper there as well; but column 5 has no room for two more: it holds paper in 1 cell \
             and may hold it in 2. The cell in column 6 cannot be paper: if it were, the v sign to \
             row 5, column 6 would ask for rock there, which loses to paper; but row 5 already \
             holds rock in 2 cells, as many as a row may hold. That leaves only the cells in \
             columns 1 and 3 for paper, as many as the row needs. The cell in column 3 takes paper \
             as well, but the chain does not need it.",
            "So row 5, column 1 cannot hold rock.",
            "In the notes, write PS (paper or scissors) for row 5, column 1.",
        ]
    );
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | . . .<.<. . |
            | v       ^ = |
            | . . . .>. . |
            |             |
            | . . . . . . |
            |         ^   |
            | .=. . . .=. |
            | =           |
            | . . S . . . |
            | v   ^       |
            | . . R<P<S . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 3 deductions",
            "Suppose row 1, column 4 holds paper. That forces:",
            "  - Row 1, column 5 is scissors: in row 1, a < sign joins the cells in columns 4 \
             and 5: the one in column 5 wins. The cell in column 4 holds paper, and scissors \
             beats paper.",
            "Now row 2, column 5 would have to be rock and paper at once:",
            "  - rock, because in column 5, a ^ sign joins the cells in rows 1 and 2: the one in \
             row 2 wins. The cell in row 1 holds scissors, and rock beats scissors.",
            "  - paper, because it cannot be rock: if it were, the > sign to row 2, column 4 \
             would ask for paper there, which beats rock; but column 4 already holds paper in 2 \
             cells, as many as a column may hold. It cannot be scissors: column 5 already holds \
             scissors in 2 cells, as many as a column may hold.",
            "So row 1, column 4 cannot hold paper.",
            "In the notes, write RS (rock or scissors) for row 1, column 4.",
        ]
    );
}

#[test]
fn a_cell_without_a_hand_is_told_with_every_certificate() {
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | . P . . . S |
            |             |
            | S .=. .=. S |
            |     ^       |
            | . . . . . P |
            |     v   ^ v |
            | . . . P . R |
            |             |
            | . .>. . . . |
            |             |
            | . . .=. P . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 1 deduction",
            "Suppose row 3, column 2 holds paper.",
            "Now no hand is left for row 2, column 3. It cannot be rock: if it were, the ^ sign \
             to row 3, column 3 would ask for paper there, which beats rock; but row 3 already \
             holds paper in 2 cells, as many as a row may hold. It cannot be paper: if it were, \
             the = sign to row 2, column 2 would ask for paper there as well; but column 2 \
             already holds paper in 2 cells, as many as a column may hold. It cannot be \
             scissors: row 2 already holds scissors in 2 cells, as many as a row may hold.",
            "So row 3, column 2 cannot hold paper.",
            "In the notes, write RS (rock or scissors) for row 3, column 2.",
        ]
    );
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | . .>. . . . |
            |   =       ^ |
            | .=. . . .<. |
            |             |
            | R . . . .<. |
            |         ^   |
            | . . . . . . |
            |             |
            | .<. . .=. . |
            | v     =     |
            | . . . .>. . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 3 deductions",
            "Suppose row 1, column 2 holds rock. That forces:",
            "  - Row 2, column 2 is rock: in column 2, an = sign joins the cells in rows 1 and \
             2: they hold the same hand. The cell in row 1 holds rock.",
            "Which in turn forces:",
            "  - Row 2, column 1 is rock: in row 2, an = sign joins the cells in columns 1 and \
             2: they hold the same hand. The cell in column 2 holds rock.",
            "Now no hand is left for row 5, column 1. It cannot be rock: column 1 already holds \
             rock in 2 cells, as many as a column may hold. It cannot be paper: if it were, the \
             v sign to row 6, column 1 would ask for rock there, which loses to paper; but \
             column 1 already holds rock in 2 cells, as many as a column may hold. It cannot be \
             scissors: if it were, the < sign to row 5, column 2 would ask for rock there, which \
             beats scissors; but column 2 already holds rock in 2 cells, as many as a column may \
             hold.",
            "So row 1, column 2 cannot hold rock.",
            "In the notes, write PS (paper or scissors) for row 1, column 2.",
        ]
    );
    assert_eq!(
        told_next(
            "hands=3
            +-------------+
            | . P . . .<. |
            |   v         |
            | . R . . .>. |
            | ^   ^       |
            | . .>.<. S . |
            |     =   v   |
            | . . . R<P . |
            |             |
            | . . . .<. . |
            |           ^ |
            | S . . . . . |
            +-------------+",
            ". . . . . .
             . . . . . .
             . RP RS RP . .
             . . . . . .
             . . . . . .
             . . . . . .",
        ),
        [
            "what-if-short (master), a chain of 1 deduction",
            "Suppose row 4, column 2 holds rock.",
            "Now no hand is left for row 3, column 3. It cannot be rock: if it were, the = sign \
             to row 4, column 3 would ask for rock there as well; but row 4 already holds rock \
             in 2 cells, as many as a row may hold. It cannot be paper: its note leaves paper \
             out. It cannot be scissors: if it were, the > sign to row 3, column 2 would ask for \
             rock there, which beats scissors; but column 2 already holds rock in 2 cells, as \
             many as a column may hold.",
            "So row 4, column 2 cannot hold rock.",
            "In the notes, write PS (paper or scissors) for row 4, column 2.",
        ]
    );
}

#[test]
fn a_line_without_enough_places_says_how_many_are_left() {
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | . . . S R P |
            |           = |
            | . . P>R S P |
            |         =   |
            | P . S . S<R |
            |   =         |
            | S . R . P S |
            |     v   =   |
            | . S S . P R |
            |             |
            | . . . S<R S |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 1 deduction",
            "Suppose row 3, column 4 holds rock.",
            "Now row 4 holds rock in 1 cell and needs it in 1 more. The cell in column 2 cannot \
             be rock: if it were, the = sign to row 3, column 2 would ask for rock there as \
             well; but row 3 already holds rock in 2 cells, as many as a row may hold. The cell \
             in column 4 cannot be rock: column 4 already holds rock in 2 cells, as many as a \
             column may hold. That leaves no cell for rock, so the row cannot be completed.",
            "So row 3, column 4 cannot hold rock.",
            "In the notes, write PS (paper or scissors) for row 3, column 4.",
        ]
    );
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | .>.<. . . . |
            |             |
            | R S . . . R |
            |         =   |
            | . .>.<. . . |
            |             |
            | . . . . . . |
            |             |
            | . . P=P . . |
            |             |
            | S R . S . . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 2 deductions",
            "Suppose row 6, column 6 holds rock. That forces:",
            "  - In row 6, the cells in columns 3 and 5 are paper: row 6 holds no paper yet and \
             needs it in 2 cells. Only the cells in columns 3 and 5 are empty, as many as the \
             row needs.",
            "Now row 2 holds no paper yet and needs it in 2 cells. The cell in column 3 cannot \
             be paper: column 3 already holds paper in 2 cells, as many as a column may hold. \
             The cell in column 5 cannot be paper: if it were, the = sign to row 3, column 5 \
             would ask for paper there as well; but column 5 has no room for two more: it holds \
             paper in 1 cell and may hold it in 2. That leaves only the cell in column 4 for \
             paper, but the row needs it in 2.",
            "So row 6, column 6 cannot hold rock.",
            "In the notes, write PS (paper or scissors) for row 6, column 6.",
        ]
    );
}

#[test]
fn three_in_a_row_and_a_full_count_are_told_as_they_stand() {
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | .=. . . . . |
            |   =       v |
            | .=. .<. . . |
            |   v       ^ |
            | S . . .<. . |
            |             |
            | . .>.=. . . |
            |   ^         |
            | . . . .<. . |
            |             |
            | . . . . . . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 3 deductions",
            "Suppose row 1, column 1 holds scissors. That forces:",
            "  - Row 1, column 2 is scissors: in row 1, an = sign joins the cells in columns 1 \
             and 2: they hold the same hand. The cell in column 1 holds scissors.",
            "Which in turn forces:",
            "  - Row 2, column 2 is scissors: in column 2, an = sign joins the cells in rows 1 \
             and 2: they hold the same hand. The cell in row 1 holds scissors.",
            "Which in turn forces:",
            "  - Row 2, column 1 is scissors: in row 2, an = sign joins the cells in columns 1 \
             and 2: they hold the same hand. The cell in column 2 holds scissors.",
            "Now column 1 holds scissors three times in a row, in rows 1 to 3.",
            "So row 1, column 1 cannot hold scissors.",
            "In the notes, write RP (rock or paper) for row 1, column 1.",
        ]
    );
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | .=. . . . . |
            |   ^         |
            | . . . . . R |
            |           ^ |
            | . . P>R>S>P |
            |           v |
            | S S<R P=P R |
            |         ^   |
            | . . . . S=S |
            |             |
            | .<.=. . . . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 2 deductions",
            "Suppose row 1, column 1 holds scissors. That forces at the same time:",
            "  - Row 1, column 2 is scissors: in row 1, an = sign joins the cells in columns 1 \
             and 2: they hold the same hand. The cell in column 1 holds scissors.",
            "  - Row 3, column 2 is scissors: row 3 holds scissors in 1 cell and needs it in 1 \
             more. The cell in column 1 cannot be scissors: column 1 already holds scissors in 2 \
             cells, as many as a column may hold. That leaves only the cell in column 2 for \
             scissors.",
            "Now column 2 holds scissors in 3 cells, but it may hold it in 2 only.",
            "So row 1, column 1 cannot hold scissors.",
            "In the notes, write RP (rock or paper) for row 1, column 1.",
        ]
    );
}

#[test]
fn a_broken_sign_says_what_it_joins_or_who_should_win() {
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | P . . .=. . |
            |             |
            | . S . . . . |
            | = v =       |
            | . P . .<. . |
            |             |
            | .=. . . . . |
            |             |
            | . .>. . .=. |
            |     =       |
            | . .>. . P . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 2 deductions",
            "Suppose row 6, column 2 holds paper. That forces at the same time:",
            "  - Row 6, column 3 is rock: in row 6, a > sign joins the cells in columns 2 and 3: \
             the one in column 2 wins. The cell in column 2 holds paper, and paper beats rock.",
            "  - Row 5, column 3 is scissors: it cannot be rock: if it were, the > sign to row \
             5, column 2 would ask for paper there, which beats rock; but column 2 already holds \
             paper in 2 cells, as many as a column may hold. It cannot be paper: if it were, the \
             = sign to row 6, column 3 would ask for paper there as well; but row 6 already \
             holds paper in 2 cells, as many as a row may hold.",
            "Now the = sign in column 3 joins two different hands, in rows 5 and 6.",
            "So row 6, column 2 cannot hold paper.",
            "In the notes, write RS (rock or scissors) for row 6, column 2.",
        ]
    );
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | . S . . . . |
            |         x   |
            | . R . . . . |
            |             |
            | . . . . R . |
            |             |
            | . . . R S . |
            |             |
            | . . . .<. . |
            |             |
            | . . . .<. . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 1 deduction",
            "Suppose row 1, column 4 holds rock. That forces:",
            "  - In column 5, the cells in rows 1 and 2 are paper: column 5 holds no paper yet and \
             needs it in 2 cells. The cell in row 5 cannot be paper: if it were, the < sign to row \
             5, column 4 would ask for rock there, which loses to paper; but column 4 already \
             holds rock in 2 cells, as many as a column may hold. The cell in row 6 cannot be \
             paper: if it were, the < sign to row 6, column 4 would ask for rock there, which \
             loses to paper; but column 4 already holds rock in 2 cells, as many as a column may \
             hold. That leaves only the cells in rows 1 and 2 for paper, as many as the column \
             needs.",
            "Now the x sign in column 5 joins two equal hands, in rows 1 and 2.",
            "So row 1, column 4 cannot hold rock.",
            "In the notes, write PS (paper or scissors) for row 1, column 4.",
        ]
    );
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | . .=. .>. . |
            | v           |
            | .>. . . . . |
            |             |
            | P R R>S S P |
            |   = =   v   |
            | S R=R P P S |
            |             |
            | . S . . .>. |
            |   v         |
            | . P S=S . . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 2 deductions",
            "Suppose row 1, column 1 holds paper. That forces at the same time:",
            "  - Row 2, column 1 is rock: in column 1, a v sign joins the cells in rows 1 and 2: \
             the one in row 1 wins. The cell in row 1 holds paper, and paper beats rock.",
            "  - Row 2, column 2 is paper: column 2 holds paper in 1 cell and needs it in 1 \
             more. The cell in row 1 cannot be paper: if it were, the = sign to row 1, column 3 \
             would ask for paper there as well; but row 1 has no room for two more: it holds \
             paper in 1 cell and may hold it in 2. That leaves only the cell in row 2 for paper.",
            "Now the > sign in row 2 is broken, in columns 1 and 2: the cell in column 1 should \
             win, but its rock does not beat the paper in column 2.",
            "So row 1, column 1 cannot hold paper.",
            "In the notes, write RS (rock or scissors) for row 1, column 1.",
        ]
    );
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | . . P<S R=R |
            |             |
            | . . S<R P=P |
            |           ^ |
            | . . . . . S |
            | ^         v |
            | . . .>.=. P |
            |   =         |
            | . . . . . R |
            |         ^ v |
            | . . . .<. S |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 1 deduction",
            "Suppose row 3, column 4 holds scissors. That forces:",
            "  - In column 5, the cells in rows 5 and 6 are scissors: column 5 holds no scissors \
             yet and needs it in 2 cells. The cell in row 3 cannot be scissors: row 3 already \
             holds scissors in 2 cells, as many as a row may hold. The cell in row 4 cannot be \
             scissors: if it were, the = sign to row 4, column 4 would ask for scissors there as \
             well; but column 4 already holds scissors in 2 cells, as many as a column may hold. \
             That leaves only the cells in rows 5 and 6 for scissors, as many as the column \
             needs.",
            "Now the ^ sign in column 5 is broken, in rows 5 and 6: the cell in row 6 should \
             win, but its scissors does not beat the scissors in row 5.",
            "So row 3, column 4 cannot hold scissors.",
            "In the notes, write RP (rock or paper) for row 3, column 4.",
        ]
    );
}

#[test]
fn a_deduction_says_what_the_chain_does_not_need() {
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | S . P>R<P . |
            |             |
            | P . P R>S . |
            |             |
            | .<. . . . . |
            |       =     |
            | R P .>. . . |
            | =         = |
            | R P . . . . |
            |             |
            | . R>S . . . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 2 deductions",
            "Suppose row 4, column 6 holds rock. That forces at the same time:",
            "  - Row 5, column 6 is rock: in column 6, an = sign joins the cells in rows 4 and \
             5: they hold the same hand. The cell in row 4 holds rock.",
            "  - Row 5, column 3 is rock: column 3 holds no rock yet and needs it in 2 cells. \
             The cell in row 4 cannot be rock: row 4 already holds rock in 2 cells, as many as a \
             row may hold. That leaves only the cells in rows 3 and 5 for rock, as many as the \
             column needs. The cell in row 3 takes rock as well, but the chain does not need it.",
            "Now row 5 holds rock in 3 cells, but it may hold it in 2 only.",
            "So row 4, column 6 cannot hold rock.",
            "In the notes, write PS (paper or scissors) for row 4, column 6.",
        ]
    );
    assert_eq!(
        told(
            "hands=3
            +-------------------+
            | . . . .>. . R . S |
            |                   |
            | . S . . . . . . . |
            | v                 |
            | . .<. S>P . . R . |
            | =   v             |
            | .=. . P<S . . . . |
            | ^   v       ^   ^ |
            | . . . P<S . . . . |
            |       ^           |
            | P . . S P . . . P |
            | ^     = = ^       |
            | S . . S P . . . . |
            |                   |
            | . R .<. .>.=. . . |
            |                   |
            | . . . . .=.>. . . |
            +-------------------+",
        ),
        [
            "what-if-short (master), a chain of 3 deductions",
            "Suppose row 2, column 4 holds paper. That forces at the same time:",
            "  - Row 9, column 4 is rock: it cannot be paper: column 4 already holds paper in 3 \
             cells, as many as a column may hold. It cannot be scissors: column 4 already holds \
             scissors in 3 cells, as many as a column may hold.",
            "  - Row 9, column 5 is rock: column 5 holds no rock yet and needs it in 3 cells. \
             The cell in row 1 cannot be rock: if it were, the > sign to row 1, column 4 would \
             ask for paper there, which beats rock; but column 4 already holds paper in 3 cells, \
             as many as a column may hold. That leaves only the cells in rows 2, 8 and 9 for \
             rock, as many as the column needs. The cells in rows 2 and 8 take rock as well, but \
             the chain does not need them.",
            "Which in turn forces:",
            "  - Row 9, column 6 is rock: in row 9, an = sign joins the cells in columns 5 and \
             6: they hold the same hand. The cell in column 5 holds rock.",
            "Now row 9 holds rock three times in a row, in columns 4 to 6.",
            "So row 2, column 4 cannot hold paper.",
            "In the notes, write RS (rock or scissors) for row 2, column 4.",
        ]
    );
}

#[test]
fn the_deductions_of_a_round_stand_side_by_side() {
    assert_eq!(
        told(
            "hands=3
            +-------------+
            | . . . . . . |
            |         =   |
            | . . . . .>. |
            |       v     |
            | .<. . . . . |
            |   =         |
            | .<.>. . . . |
            |       v     |
            | . . .<. .>. |
            |         v ^ |
            | .=. P . . . |
            +-------------+",
        ),
        [
            "what-if-short (master), a chain of 4 deductions",
            "Suppose row 3, column 1 holds scissors. That forces:",
            "  - Row 3, column 2 is rock: in row 3, a < sign joins the cells in columns 1 and 2: \
             the one in column 2 wins. The cell in column 1 holds scissors, and rock beats \
             scissors.",
            "Which in turn forces:",
            "  - Row 4, column 2 is rock: in column 2, an = sign joins the cells in rows 3 and \
             4: they hold the same hand. The cell in row 3 holds rock.",
            "Which in turn forces at the same time:",
            "  - Row 4, column 1 is scissors: in row 4, a < sign joins the cells in columns 1 \
             and 2: the one in column 2 wins. The cell in column 2 holds rock, and rock beats \
             scissors.",
            "  - Row 6, column 1 is scissors: it cannot be rock: if it were, the = sign to row \
             6, column 2 would ask for rock there as well; but column 2 already holds rock in 2 \
             cells, as many as a column may hold. It cannot be paper: if it were, the = sign to \
             row 6, column 2 would ask for paper there as well; but row 6 has no room for two \
             more: it holds paper in 1 cell and may hold it in 2.",
            "Now column 1 holds scissors in 3 cells, but it may hold it in 2 only.",
            "So row 3, column 1 cannot hold scissors.",
            "In the notes, write RP (rock or paper) for row 3, column 1.",
        ]
    );
}

#[test]
fn a_hand_that_breaks_a_rule_by_itself_needs_no_deduction() {
    // The solver never gives such a step: the sign comes first on the board.
    let cell = Cell::new(0, 1);
    let step = Step {
        technique: Technique::WhatIfShort,
        actions: vec![Action::Eliminate { cell, hand: S }],
        reason: Reason::WhatIf {
            cell,
            assumed: S,
            chain: vec![],
            contradiction: Contradiction::Rule {
                violation: Violation::Sign {
                    edge: Edge::new(Cell::new(0, 0), Dir::Right),
                },
            },
        },
    };
    assert_eq!(
        told_of(
            "hands=3
            +-------------+
            | R<. . . . . |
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
            +-------------+",
            step
        ),
        [
            "what-if-short (master), a chain without a deduction",
            "Suppose row 1, column 2 holds scissors.",
            "Now the < sign in row 1 is broken, in columns 1 and 2: the cell in column 2 should win, \
             but its scissors does not beat the rock in column 1.",
            "So row 1, column 2 cannot hold scissors.",
            "In the notes, write RP (rock or paper) for row 1, column 2.",
        ]
    );
}

#[test]
fn a_chain_beyond_the_limit_of_the_solver_is_told_to_its_end() {
    // A right entry of the player leaves only what-ifs that are longer than
    // those of a rating, and the hint shows the shortest of them.
    let puzzle = puzzle(
        "hands=3
        +-------------+
        | . . .>. S . |
        | = ^     ^   |
        | . . .=. . . |
        |             |
        | . . . .>. . |
        | v       ^   |
        | .>. . . . . |
        |           v |
        | . . . .>. . |
        | v         = |
        | . .>. . . . |
        +-------------+",
    );
    let mut board = Board::new(puzzle.givens().clone());
    board.set(Cell::new(1, 4), Some(R));
    let hint = LogicSolver::default().hint(&puzzle, &board).unwrap();
    let text = hint_text(&puzzle, &board, &hint);
    let Hint::Step(step) = &hint else {
        panic!("the board has a step: {hint:?}");
    };
    let read = Reader::default().read(&puzzle, &board, None, step, &text);
    read.unwrap_or_else(|error| panic!("{error}"));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "what-if-long (master), a chain of 14 deductions");
    let told = lines.iter().filter(|line| line.starts_with("  - "));
    assert_eq!(told.count(), 14);
}
