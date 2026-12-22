//! The words for every kind of reason and of exclusion of the three-hand
//! game.

use guchopa_core::Hand::{Paper as P, Rock as R, Scissors as S};
use guchopa_solver::logic::{Exclusion, Technique};

use super::*;
use crate::explain::testing::{self, empty, place, told, told_by, told_of};

fn ruled_out(row: u8, col: u8, hand: Hand) -> Action {
    Action::Eliminate {
        cell: Cell::new(row, col),
        hand,
    }
}

#[test]
fn a_sign_is_told_with_what_it_asks_for() {
    let same = told(
        "hands=3
        +-------------+
        | . P . . .>. |
        |   v     v   |
        | P>R . S P . |
        |   v         |
        | P<S>P . . R |
        |         ^   |
        | S S . P . . |
        |       =     |
        | . . . . . . |
        |           v |
        | . . S . S . |
        +-------------+",
    );
    assert_eq!(
        same,
        [
            "sign (easy)",
            "In column 4, an = sign joins the cells in rows 4 and 5: they hold the same hand. \
             The cell in row 4 holds paper.",
            "So row 5, column 4 is paper.",
        ]
    );
}

#[test]
fn a_sign_that_names_the_winner_is_told_from_either_end() {
    let joined = |drawn: &str| {
        format!(
            "hands=3
            +-------------+
            | {drawn} |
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
            +-------------+"
        )
    };
    let reason = |text: &str| told(text)[1..].join("\n");
    // The placed cell wins and loses, on either side of the sign.
    assert_eq!(
        reason(&joined(". R>. . . .")),
        "In row 1, a > sign joins the cells in columns 2 and 3: the one in column 2 wins. \
         The cell in column 2 holds rock, and rock beats scissors.\n\
         So row 1, column 3 is scissors."
    );
    assert_eq!(
        reason(&joined(". .>R . . .")),
        "In row 1, a > sign joins the cells in columns 2 and 3: the one in column 2 wins. \
         The cell in column 3 holds rock, and paper beats rock.\n\
         So row 1, column 2 is paper."
    );
    assert_eq!(
        reason(&joined(". S<. . . .")),
        "In row 1, a < sign joins the cells in columns 2 and 3: the one in column 3 wins. \
         The cell in column 2 holds scissors, and rock beats scissors.\n\
         So row 1, column 3 is rock."
    );
    assert_eq!(
        reason(&joined(". .<S . . .")),
        "In row 1, a < sign joins the cells in columns 2 and 3: the one in column 3 wins. \
         The cell in column 3 holds scissors, and scissors beats paper.\n\
         So row 1, column 2 is paper."
    );
    // In a column the mark opens upwards or downwards.
    let upright = |mark: &str, second: &str| {
        joined("P . . . . .")
            .replacen("|             |", &format!("| {mark}           |"), 1)
            .replacen("| . . . . . . |", &format!("| {second} . . . . . |"), 1)
    };
    assert_eq!(
        reason(&upright("v", ".")),
        "In column 1, a v sign joins the cells in rows 1 and 2: the one in row 1 wins. \
         The cell in row 1 holds paper, and paper beats rock.\n\
         So row 2, column 1 is rock."
    );
    assert_eq!(
        reason(&upright("^", ".")),
        "In column 1, a ^ sign joins the cells in rows 1 and 2: the one in row 2 wins. \
         The cell in row 1 holds paper, and scissors beats paper.\n\
         So row 2, column 1 is scissors."
    );
}

#[test]
fn a_last_hand_names_what_stops_the_two_others() {
    let counts = told(
        "hands=3
        +-------------+
        | . . S . . . |
        |             |
        | . . .=. R . |
        |   ^     ^   |
        | P . S . P . |
        |         ^   |
        | P . . . S<R |
        | ^           |
        | S . . .<. . |
        |   v         |
        | . . . R=R>S |
        +-------------+",
    );
    assert_eq!(
        counts,
        [
            "last-hand (easy)",
            "Row 6, column 1 cannot be rock: row 6 already holds rock in 2 cells, as many as a \
             row may hold. It cannot be paper: column 1 already holds paper in 2 cells, as many \
             as a column may hold. That leaves scissors.",
            "So row 6, column 1 is scissors.",
        ]
    );
    let through_a_sign = told(
        "hands=3
        +-------------+
        | . . . . . . |
        |       v     |
        | . P .=. . . |
        |             |
        | . . . S . . |
        |             |
        | . . P P S . |
        |             |
        | . .=. .>. . |
        |             |
        | .>.=. S . . |
        +-------------+",
    );
    assert_eq!(
        through_a_sign,
        [
            "linked-last-hand (medium)",
            "Row 1, column 4 cannot be rock: if it were, the v sign to row 2, column 4 would \
             ask for scissors there, which loses to rock; but column 4 already holds scissors \
             in 2 cells, as many as a column may hold. It cannot be scissors: column 4 already \
             holds scissors in 2 cells, as many as a column may hold. That leaves paper.",
            "So row 1, column 4 is paper.",
        ]
    );
    let along_two_signs = told(
        "hands=3
        +-------------+
        | . R . . . . |
        |   v     ^ ^ |
        | . S .>. . . |
        |             |
        | . S>P .<. . |
        |             |
        | . P . .=. . |
        |     v v     |
        | S>P . . . . |
        |   v   v     |
        | R=R . . . . |
        +-------------+",
    );
    assert_eq!(
        along_two_signs,
        [
            "chained-last-hand (hard)",
            "Row 4, column 4 cannot be paper: if it were, the = sign to row 4, column 5 would \
             ask for paper there as well; but row 4 has no room for two more: it holds paper in \
             1 cell and may hold it in 2. It cannot be scissors: if it were, the v sign to row \
             5, column 4 would ask for paper there, which loses to scissors; then the v sign to \
             row 6, column 4 would ask for rock there, which loses to paper; but row 6 already \
             holds rock in 2 cells, as many as a row may hold. That leaves rock.",
            "So row 4, column 4 is rock.",
        ]
    );
}

#[test]
fn a_last_place_names_every_blocked_cell_and_what_is_left() {
    let two = told(
        "hands=3
        +-------------+
        | . S . . . . |
        |             |
        | P=P<S R S R |
        | =           |
        | P . S . . S |
        | ^         = |
        | S . . .=. S |
        |       ^     |
        | . R P .>. . |
        |           ^ |
        | . . . P<S . |
        +-------------+",
    );
    assert_eq!(
        two,
        [
            "last-place (easy)",
            "Row 5 holds no scissors yet and needs it in 2 cells. The cell in column 5 cannot \
             be scissors: column 5 already holds scissors in 2 cells, as many as a column may \
             hold. The cell in column 6 cannot be scissors: column 6 already holds scissors in \
             2 cells, as many as a column may hold. That leaves only the cells in columns 1 and \
             4 for scissors, as many as the row needs.",
            "So in row 5, the cells in columns 1 and 4 are scissors.",
        ]
    );
    let one = told(
        "hands=3
        +-------------+
        | . .<. R . . |
        |       v     |
        | . . R>S . P |
        |         = v |
        | . S<R P . R |
        |       v     |
        | P S P R R>S |
        |     ^       |
        | R . S P . S |
        | =           |
        | R . . S . . |
        +-------------+",
    );
    assert_eq!(
        one,
        [
            "linked-last-place (medium)",
            "Row 2 holds rock in 1 cell and needs it in 1 more. The cell in column 1 cannot be \
             rock: column 1 already holds rock in 2 cells, as many as a column may hold. The \
             cell in column 5 cannot be rock: if it were, the = sign to row 3, column 5 would \
             ask for rock there as well; but column 5 has no room for two more: it holds rock \
             in 1 cell and may hold it in 2. That leaves only the cell in column 2 for rock.",
            "So row 2, column 2 is rock.",
        ]
    );
    let column = told(
        "hands=3
        +-------------+
        | .>. R>S . . |
        |             |
        | R . S<R . . |
        |   v         |
        | . . . . . . |
        |             |
        | . P . . P<S |
        |   v   ^     |
        | . R .<. . . |
        |             |
        | . . . . . . |
        +-------------+",
    );
    assert_eq!(
        column,
        [
            "chained-last-place (hard)",
            "Column 3 holds no paper yet and needs it in 2 cells. The cell in row 4 cannot be \
             paper: row 4 already holds paper in 2 cells, as many as a row may hold. The cell \
             in row 5 cannot be paper: if it were, the < sign to row 5, column 4 would ask for \
             scissors there, which beats paper; then the ^ sign to row 4, column 4 would ask \
             for paper there, which loses to scissors; but row 4 already holds paper in 2 \
             cells, as many as a row may hold. That leaves only the cells in rows 3 and 6 for \
             paper, as many as the column needs.",
            "So in column 3, the cells in rows 3 and 6 are paper.",
        ]
    );
}

#[test]
fn a_last_place_without_a_blocked_cell_speaks_of_the_empty_ones() {
    // Such an instance is never the first one of a board, because the cells
    // are a `last-hand` each, but a what-if can take it.
    let row = |first: &str| {
        let blank = empty(6);
        format!("hands=3\n{}", blank.replacen("| . . . . . . |", first, 1))
    };
    let step = |placed: Vec<Cell>, actions: Vec<Action>| Step {
        technique: Technique::LastPlace,
        actions,
        reason: Reason::LastPlace {
            line: Line::Row(0),
            hand: S,
            cells: placed,
            blocked: vec![],
        },
    };
    let two = step(vec![], vec![place(0, 1, S), place(0, 4, S)]);
    assert_eq!(
        told_of(&row("| R . R P . P |"), two)[1..],
        [
            "Row 1 holds no scissors yet and needs it in 2 cells. Only the cells in columns 2 \
             and 5 are empty, as many as the row needs.",
            "So in row 1, the cells in columns 2 and 5 are scissors.",
        ]
    );
    let one = step(vec![Cell::new(0, 5)], vec![place(0, 3, S)]);
    assert_eq!(
        told_of(&row("| R P R . P S |"), one)[1],
        "Row 1 holds scissors in 1 cell and needs it in 1 more. Only the cell in column 4 is \
         empty."
    );
}

#[test]
fn three_in_a_row_names_the_two_cells() {
    // The two stand before the cell in one line and around it in the other.
    let two_lines = told(
        "hands=3
        +-------------------+
        | S P . R .<. . . . |
        |     v       v     |
        | .=. . . .>.<. . . |
        |     ^         ^   |
        | .=. . . .<. . . . |
        |         v     ^   |
        | .=. . . . .=. . . |
        |               ^   |
        | . . S . . . . . R |
        |             ^     |
        | P . . . P . . . . |
        |     ^ ^           |
        | R . . . . R . .>. |
        |           = ^     |
        | . . R R S R . . . |
        |       =           |
        | . . P>R>S . S P . |
        +-------------------+",
    );
    assert_eq!(
        two_lines,
        [
            "last-hand (easy)",
            "Row 9, column 6 cannot be rock: in column 6, the cells in rows 7 and 8 both hold \
             rock, and a third rock next to them would make three in a row. It cannot be \
             scissors: in row 9, the cells in columns 5 and 7 both hold scissors, and a third \
             scissors between them would make three in a row. That leaves paper.",
            "So row 9, column 6 is paper.",
        ]
    );

    // Behind a sign: next to the two, and between them.
    assert_eq!(
        told_by(
            Technique::LinkedLastHand,
            (0, 5),
            "hands=3
            +-------------------+
            | .=.>. . .=. . . . |
            |                   |
            | . P . S P R=R S . |
            |         =         |
            | . . . . P<S S . S |
            |     v       =     |
            | .=. . . .<. S . . |
            |                   |
            | . . .>. . S P . S |
            |   v         = ^   |
            | . . . . . . P . . |
            | ^       ^ v       |
            | . .>. . . . R . . |
            |       v     =     |
            | . .>. . . S<R .=. |
            | v                 |
            | . .<. . . . . . P |
            +-------------------+",
            "",
        ),
        [
            "linked-last-hand (medium)",
            "Row 1, column 6 cannot be paper: if it were, the = sign to row 1, column 5 would \
             ask for paper there as well; but in column 5, the cells in rows 2 and 3 both hold \
             paper, and a third paper next to them would make three in a row. It cannot be \
             scissors: column 6 already holds scissors in 3 cells, as many as a column may hold. \
             That leaves rock.",
            "So row 1, column 6 is rock.",
        ]
    );
    assert_eq!(
        told_by(
            Technique::LinkedLastHand,
            (5, 3),
            "hands=3
            +-------------------+
            | . S . . . .<.<. S |
            |                 ^ |
            | . P . P . . R . R |
            |                 = |
            | . S . . R . .>. R |
            |   =     =         |
            | P S S R R .<. . . |
            |     v             |
            | . R P R . . .=. . |
            |         v   ^     |
            | . R .<. . . . . . |
            |               ^   |
            | . P P S . R . . R |
            |   =             ^ |
            | . P . R . . P<S>P |
            |                   |
            | . R . . . S<R . . |
            +-------------------+",
            "",
        ),
        [
            "linked-last-hand (medium)",
            "Row 6, column 4 cannot be rock: column 4 already holds rock in 3 cells, as many as \
             a column may hold. It cannot be scissors: if it were, the < sign to row 6, column 3 \
             would ask for paper there, which loses to scissors; but in column 3, the cells in \
             rows 5 and 7 both hold paper, and a third paper between them would make three in a \
             row. That leaves paper.",
            "So row 6, column 4 is paper.",
        ]
    );
}

#[test]
fn a_neighbour_that_has_to_differ_is_named() {
    assert_eq!(
        told_by(
            Technique::LastPlace,
            (2, 5),
            "hands=3
            +-------------+
            | P S R S P R |
            |     v     x |
            | . R S>P . . |
            |             |
            | . S>P R . . |
            |             |
            | S R R P P S |
            |       ^     |
            | R P S S R P |
            |   = v       |
            | R<P=P R S S |
            +-------------+",
            "",
        ),
        [
            "last-place (easy)",
            "Column 6 holds rock in 1 cell and needs it in 1 more. The cell in row 2 cannot be \
             rock: the x sign to row 1, column 6 asks for different hands, and that cell already \
             holds rock. That leaves only the cell in row 3 for rock.",
            "So row 3, column 6 is rock.",
        ]
    );
    assert_eq!(
        told_by(
            Technique::LinkedLastHand,
            (4, 4),
            "hands=3
            +-------------+
            | P . . R . . |
            |   ^         |
            | . . P=P . . |
            |             |
            | R P . . .>. |
            |             |
            | . . . P .xR |
            |         ^   |
            | S . S<. . . |
            |     =       |
            | P . . . . . |
            +-------------+",
            "",
        ),
        [
            "linked-last-hand (medium)",
            "Row 5, column 5 cannot be paper: if it were, the ^ sign to row 4, column 5 would \
             ask for rock there, which loses to paper; but the x sign from there to row 4, \
             column 6 asks for different hands, and that cell already holds rock. It cannot be \
             scissors: row 5 already holds scissors in 2 cells, as many as a row may hold. That \
             leaves rock.",
            "So row 5, column 5 is rock.",
        ]
    );
}

#[test]
fn an_equal_pair_is_told_as_a_sign_and_what_stops_the_two() {
    // The filled cell stands behind the pair, and before it.
    assert_eq!(
        told_by(
            Technique::LinkedLastHand,
            (3, 2),
            "hands=3
            +-------------------+
            | P . . P . .=. . . |
            |     =   x     =   |
            | . . . . . . . . S |
            |         ^         |
            | . . . . . S . . P |
            |   v =     =       |
            | . .x. . S=S . S P |
            |                   |
            | . R=R . . . . . . |
            |                   |
            | . . . . P . P . . |
            |   =         =     |
            | . . . . . .<. . R |
            |                 v |
            | . . . . . . . P . |
            |       v   ^       |
            | . . . . P . . . . |
            +-------------------+",
            "",
        ),
        [
            "linked-last-hand (medium)",
            "Row 4, column 3 cannot be rock: if it were, the = sign to row 3, column 3 would ask \
             for rock there as well; but in column 3, rows 3 to 5 would then hold rock three \
             times in a row, because the cell in row 5 holds it already. It cannot be scissors: \
             row 4 already holds scissors in 3 cells, as many as a row may hold. That leaves \
             paper.",
            "So row 4, column 3 is paper.",
        ]
    );
    assert_eq!(
        told_by(
            Technique::ChainedLastHand,
            (3, 7),
            "hands=3
            +-------------------+
            | . .>. . .>.<. . . |
            | ^     ^           |
            | . . .=. R . . . . |
            |         =         |
            | . . . . R .=.>.<. |
            |     ^ v       ^   |
            | S . . . S S . . P |
            |         v         |
            | . . . P . . . R . |
            |                   |
            | . . . . . . . . . |
            |           =     ^ |
            | . . P . R . . R . |
            |                   |
            | R S<R . . . .=. . |
            |   ^           =   |
            | . R . . . . . . . |
            +-------------------+",
            "",
        ),
        [
            "chained-last-hand (hard)",
            "Row 4, column 8 cannot be rock: if it were, the ^ sign to row 3, column 8 would ask \
             for scissors there, which loses to rock; then the > sign to row 3, column 7 would \
             ask for rock there, which beats scissors; then the = sign to row 3, column 6 would \
             ask for rock there as well; but in row 3, columns 5 to 7 would then hold rock three \
             times in a row, because the cell in column 5 holds it already. It cannot be \
             scissors: row 4 already holds scissors in 3 cells, as many as a row may hold. That \
             leaves paper.",
            "So row 4, column 8 is paper.",
        ]
    );

    // No room for the two, behind another sign.
    assert_eq!(
        told_by(
            Technique::ChainedLastHand,
            (2, 4),
            "hands=3
            +-------------+
            | S>P=P R=R S |
            |           v |
            | . . . .=. P |
            |         =   |
            | R=R . . . . |
            | v     x     |
            | S . . . . . |
            |     v   x   |
            | . . . . . . |
            |             |
            | . . P<S . . |
            +-------------+",
            "",
        ),
        [
            "chained-last-hand (hard)",
            "Row 3, column 5 cannot be rock: row 3 already holds rock in 2 cells, as many as a \
             row may hold. It cannot be paper: if it were, the = sign to row 2, column 5 would \
             ask for paper there as well; then the = sign to row 2, column 4 would ask for paper \
             there as well; but row 2 has no room for two more: it holds paper in 1 cell and may \
             hold it in 2. That leaves scissors.",
            "So row 3, column 5 is scissors.",
        ]
    );
}

#[test]
fn a_longer_way_is_followed_sign_by_sign() {
    assert_eq!(
        told_by(
            Technique::ChainedLastHand,
            (3, 1),
            "hands=3
            +-------------+
            | . . .=. . . |
            |             |
            | . P . . . . |
            |       v     |
            | R . . . .>. |
            |             |
            | . . P=P . . |
            | v =         |
            | .>. . . S . |
            |       =     |
            | . P . . . . |
            +-------------+",
            "",
        ),
        [
            "chained-last-hand (hard)",
            "Row 4, column 2 cannot be paper: row 4 already holds paper in 2 cells, as many as a \
             row may hold. It cannot be scissors: if it were, the = sign to row 5, column 2 \
             would ask for scissors there as well; then the > sign to row 5, column 1 would ask \
             for rock there, which beats scissors; then the v sign to row 4, column 1 would ask \
             for paper there, which beats rock; but row 4 already holds paper in 2 cells, as \
             many as a row may hold. That leaves rock.",
            "So row 4, column 2 is rock.",
        ]
    );
}

#[test]
fn a_line_that_holds_too_many_is_not_called_full() {
    // Only the end of a what-if can see such a board. The first row holds
    // three rocks, and the first column two papers.
    let text = "hands=3
        +-------------+
        | . R R . R . |
        |             |
        | P . . . . . |
        |             |
        | . . . . . . |
        |             |
        | P . . . . . |
        |             |
        | . . . . . . |
        |             |
        | . . . . . . |
        +-------------+";
    let cell = Cell::new(0, 0);
    let full = |line, hand, cells: [(u8, u8); 2]| Excluded {
        cell,
        hand,
        why: Exclusion::Quota {
            line,
            cells: cells.map(|(row, col)| Cell::new(row, col)).to_vec(),
        },
    };
    let mut rock = full(Line::Row(0), R, [(0, 1), (0, 2)]);
    if let Exclusion::Quota { cells, .. } = &mut rock.why {
        cells.push(Cell::new(0, 4));
    }
    let step = Step {
        technique: Technique::LastHand,
        actions: vec![place(0, 0, S)],
        reason: Reason::LastHand {
            cell,
            hand: S,
            excluded: [rock, full(Line::Col(0), P, [(1, 0), (3, 0)])],
        },
    };
    assert_eq!(
        told_of(text, step)[1],
        "Row 1, column 1 cannot be rock: row 1 already holds rock in 3 cells, more than a row \
         may hold. It cannot be paper: column 1 already holds paper in 2 cells, as many as a \
         column may hold. That leaves scissors."
    );
}

#[test]
fn the_reasons_of_a_whole_line_are_told_in_short() {
    let count = told(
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
    );
    assert_eq!(
        count,
        [
            "line-count (hard)",
            "In column 5, rock has to go into exactly 1 more cell. Some of the ways to fill the \
             empty cells, with those that signs tie together filled as one, would put it into \
             more cells than that or into fewer.",
            "So row 2, column 5 cannot be rock.",
            "In the notes, write PS (paper or scissors) for row 2, column 5.",
        ]
    );
    let fit = told(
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
    );
    assert_eq!(
        fit,
        [
            "hand-fit (hard)",
            "In row 5, scissors has to go into exactly 2 more cells, and only this choice is \
             left for it: columns 1 and 2, or columns 3 and 4.",
            "So in row 5, the cells in columns 3 and 4 cannot be paper, and the cell in column \
             5 cannot be scissors.",
            "In the notes of row 5, write RS (rock or scissors) in columns 3 and 4, and RP (rock \
             or paper) in column 5.",
        ]
    );
    let line = told(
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
    );
    assert_eq!(
        line,
        [
            "line-fit (hard)",
            "Column 2 can only be completed like this: P R R S S P, or P S S R P R.",
            "So in column 2, the cell in row 4 cannot be paper, the cell in row 5 cannot be \
             rock, and the cell in row 6 cannot be scissors.",
            "In the notes of column 2, write RS (rock or scissors) in row 4, PS (paper or \
             scissors) in row 5, and RP (rock or paper) in row 6.",
        ]
    );
}

#[test]
fn a_step_that_fills_cells_and_rules_hands_out_says_both() {
    let blank = format!("hands=3\n{}", empty(6));
    let line = Line::Row(4);
    let cells = |cols: [u8; 2]| cols.map(|col| Cell::new(4, col)).to_vec();
    let step = Step {
        technique: Technique::HandFit,
        actions: vec![
            ruled_out(4, 2, P),
            ruled_out(4, 3, P),
            ruled_out(4, 4, S),
            place(4, 5, R),
        ],
        reason: Reason::HandFit {
            line,
            hand: S,
            need: 2,
            cells: vec![],
            units: vec![],
            fits: vec![cells([0, 1]), cells([2, 3])],
        },
    };
    assert_eq!(
        told_of(&blank, step)[2..],
        [
            "So in row 5, the cells in columns 3 and 4 cannot be paper, the cell in column 5 \
             cannot be scissors, and the cell in column 6 is rock.",
            "In the notes of row 5, write RS (rock or scissors) in columns 3 and 4, and RP (rock \
             or paper) in column 5.",
        ]
    );
}

#[test]
fn a_what_if_is_told_in_short() {
    let no_hand = told(
        "hands=3
        +-------------+
        | . . .>. .>. |
        | ^           |
        | . . . .=. . |
        |             |
        | . . . .>.<. |
        |   v         |
        | P . . . . . |
        |           ^ |
        | .=. . R=R . |
        |   v         |
        | . . P .>. . |
        +-------------+",
    );
    assert_eq!(
        no_hand,
        [
            "what-if-short (expert), a chain of 1 deduction",
            "Suppose row 6, column 1 holds paper. What that forces ends in a contradiction.",
            "So row 6, column 1 cannot be paper.",
            "In the notes, write RS (rock or scissors) for row 6, column 1.",
        ]
    );
}

/// A board on which the last two rows are nearly full.
const NOTED: &str = "hands=3
    +-------------+
    | . . . . . . |
    |   ^   ^     |
    | . .<. . .=. |
    |     v       |
    | . . . . .>. |
    |             |
    | . R>S . . . |
    |   v         |
    | R>S . .<. P |
    | =   v     ^ |
    | R P . . P<S |
    +-------------+";

#[test]
fn a_note_is_called_a_note() {
    assert_eq!(
        told_by(
            Technique::LinkedLastHand,
            (1, 5),
            NOTED,
            ". . . . . .
             . . . . PS RS
             . . . . . .
             . . . . . .
             . . . . . .
             . . . . . .",
        ),
        [
            "linked-last-hand (medium)",
            "Row 2, column 6 cannot be rock: if it were, the = sign to row 2, column 5 would ask \
             for rock there as well; but the note of that cell leaves rock out. It cannot be \
             paper: its note leaves paper out. That leaves scissors.",
            "So row 2, column 6 is scissors.",
        ]
    );
}

#[test]
fn the_notes_after_a_step_keep_what_they_leave_out() {
    let mut board = Board::new(testing::puzzle(NOTED).givens().clone());
    let cells = [Cell::new(0, 0), Cell::new(0, 1), Cell::new(0, 2)];
    let set = |hands: &[Hand]| hands.iter().copied().collect::<HandSet>();
    board.set_note(cells[1], set(&[P, S]));
    board.set_note(cells[2], set(&[P]));
    // Without a note every hand is possible. The note of the second cell
    // knows already that it is no rock. The one of the third held the hand
    // alone that goes, so it was wrong.
    let actions = [0, 1, 2].map(|col| ruled_out(0, col, P));
    assert_eq!(
        left_over(&board, &actions),
        [
            (cells[0], set(&[R, S])),
            (cells[1], set(&[S])),
            (cells[2], set(&[R, S])),
        ]
    );
    let line = Line::Row(0);
    assert_eq!(
        notes(&board, line, &actions).unwrap(),
        "In the notes of row 1, write RS (rock or scissors) in columns 1 and 3, and S (scissors) \
         in column 2."
    );
    // Two hands of one cell, and a step that rules nothing out.
    let both = [ruled_out(0, 2, P), ruled_out(0, 2, R)];
    assert_eq!(
        notes(&board, line, &both).unwrap(),
        "In the notes, write S (scissors) for row 1, column 3."
    );
    assert_eq!(notes(&board, line, &[place(0, 0, P)]), None);
}
