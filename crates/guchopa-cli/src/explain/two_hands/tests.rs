//! The words for every kind of reason and contradiction of the two-hand game.

use guchopa_core::Hand::{Paper as P, Rock as R};
use guchopa_core::Hands;
use guchopa_solver::logic::Technique;

use super::*;
use crate::explain::testing::{
    empty, first_step, first_what_if, place, told, told_of, told_what_if,
};
use crate::explain::{step_line, technique_counts};

#[test]
fn a_pair_and_a_sandwich_are_told_with_their_line() {
    let pair = told(
        "
        +---------+
        | P P R=R |
        |         |
        | R R . . |
        |         |
        | RxP . . |
        |         |
        | P R R P |
        +---------+",
    );
    assert_eq!(
        pair,
        [
            "pair (easy)",
            "In row 2, the cells in columns 1 and 2 both hold rock. \
             A third rock next to them would make three in a row.",
            "So row 2, column 3 is paper.",
        ]
    );

    let sandwich = told(
        "
        +---------+
        | . P .=. |
        |         |
        | . . . . |
        |         |
        | RxP . . |
        |         |
        | . . R . |
        +---------+",
    );
    assert_eq!(
        sandwich,
        [
            "sandwich (easy)",
            "In column 2, the empty cell in row 2 lies between two cells that hold paper. \
             A third paper there would make three in a row.",
            "So row 2, column 2 is rock.",
        ]
    );
}

#[test]
fn a_sign_and_a_full_quota_are_told() {
    let sign = told(
        "
        +---------+
        | .x. P R |
        |         |
        | . . . P |
        |         |
        | . . . R |
        |   =     |
        | P R R P |
        +---------+",
    );
    assert_eq!(
        sign,
        [
            "sign (easy)",
            "In column 2, an = sign joins the cells in rows 3 and 4: \
             they hold the same hand. The cell in row 4 holds rock.",
            "So row 3, column 2 is rock.",
        ]
    );

    let quota = told(
        "
        +---------+
        | . P .=. |
        |         |
        | . R . . |
        |         |
        | RxP . . |
        |         |
        | . . R . |
        +---------+",
    );
    assert_eq!(
        quota,
        [
            "quota-full (easy)",
            "Column 2 already holds paper in 2 cells, as many as a column may hold.",
            "So row 4, column 2 is rock.",
        ]
    );
}

#[test]
fn the_equal_pairs_are_told_with_what_stops_them() {
    let capped = told(
        "
        +---------+
        | PxRxP R |
        | =       |
        | P . . . |
        |       = |
        | R . . . |
        |         |
        | R . . . |
        +---------+",
    );
    assert_eq!(
        capped,
        [
            "equal-pair-capped (medium)",
            "In column 4, an = sign joins the empty cells in rows 2 and 3: \
             they hold the same hand. Next to them, the cell in row 1 holds rock, \
             so rock in both would make three in a row.",
            "So in column 4, rows 2 and 3 are paper.",
        ]
    );

    let quota = told(
        "
        +---------+
        | R . . . |
        |         |
        | . . . . |
        |         |
        | .=. . . |
        | = =     |
        | . . . . |
        +---------+",
    );
    assert_eq!(
        quota,
        [
            "equal-pair-quota (medium)",
            "In column 1, an = sign joins the empty cells in rows 3 and 4: \
             they hold the same hand. The column may hold rock in 2 cells and \
             already does in 1, so there is no room for two more.",
            "So in column 1, rows 3 and 4 are paper.",
        ]
    );
}

#[test]
fn cross_pairs_are_counted_with_the_placed_cells() {
    let one = told(
        "
        +---------+
        | P R .x. |
        |       x |
        | R P . . |
        |       x |
        | P R . . |
        |         |
        | R PxR P |
        +---------+",
    );
    assert_eq!(
        one,
        [
            "cross-pair-count (medium)",
            "In column 4, an x sign joins the empty cells in rows 1 and 2: \
             exactly one of them is paper. With the 1 cell that already holds paper, \
             that makes 2, as many as the column may hold.",
            "So row 3, column 4 is rock.",
        ]
    );

    let two = told(
        "
        +-------------+
        | P R . . . . |
        |     x     = |
        | . P .x. . . |
        |             |
        | . R P . . . |
        |             |
        | R . .=. . P |
        |   x     =   |
        | P .x. . . R |
        |     x       |
        | RxP . . . . |
        +-------------+",
    );
    assert_eq!(
        two,
        [
            "cross-pair-count (medium)",
            "In column 3, x signs join the empty cells in rows 1 and 2, and rows 5 and 6: \
             each pair holds paper exactly once. With the 1 cell that already holds paper, \
             that makes 3, as many as the column may hold.",
            "So row 4, column 3 is rock.",
        ]
    );
}

#[test]
fn a_last_one_names_every_blocked_cell_and_what_is_left() {
    let one_left = told(
        "
        +-------------+
        | P R R P P R |
        |             |
        | . . P R P . |
        |             |
        | . . R P R . |
        |     = x     |
        | P P R R P R |
        |             |
        | . . PxR R P |
        |         =   |
        | . R P P R . |
        +-------------+",
    );
    assert_eq!(
        one_left,
        [
            "last-one (medium)",
            "Column 2 needs exactly one more rock; its other empty cells will be paper. \
             The rock cannot go into row 2: rows 3 to 5 would then hold paper three times \
             in a row. It cannot go into row 5: rows 2 to 4 would then hold paper three \
             times in a row. That leaves row 3 for it.",
            "So in column 2, rows 2 and 5 are paper and row 3 is rock.",
        ]
    );

    let two_left = told(
        "
        +-------------+
        | R . P . . . |
        |             |
        | R R P . . . |
        |             |
        | P . R . .=. |
        |             |
        | R P P R R P |
        |             |
        | P . R . . . |
        |     =       |
        | P R R P P R |
        +-------------+",
    );
    assert_eq!(
        two_left,
        [
            "last-one (medium)",
            "Row 2 needs exactly one more rock; its other empty cells will be paper. \
             The rock cannot go into column 6: columns 3 to 5 would then hold paper three \
             times in a row. That leaves columns 4 and 5 for it.",
            "So row 2, column 6 is paper.",
        ]
    );
}

/// The step of a `last-pair` for rock in the fifth row of a board of
/// six, with the `=` between the first two cells.
fn last_pair(cells: &[Cell], witness: Witness) -> Step {
    Step {
        technique: Technique::LastPair,
        actions: vec![place(4, 0, P), place(4, 1, P)],
        reason: Reason::LastPair {
            line: Line::Row(4),
            edge: Line::Row(4).edge(0),
            hand: R,
            cells: cells.to_vec(),
            witness,
        },
    }
}

#[test]
fn a_last_pair_is_told_with_what_breaks() {
    let row = |fifth: &str| {
        format!(
            "
            +-------------+
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | . . . . . . |
            |             |
            | {fifth} |
            |             |
            | . . . . . . |
            +-------------+"
        )
    };
    let cells = |from: u8| {
        [
            Cell::new(4, from),
            Cell::new(4, from + 1),
            Cell::new(4, from + 2),
        ]
    };

    // Three of the other hand behind the pair.
    let behind = Witness::Triple {
        cells: cells(2),
        hand: P,
    };
    assert_eq!(
        told_of(&row(".=. . . P R"), last_pair(&[Cell::new(4, 5)], behind)),
        [
            "last-pair (medium)",
            "Row 5 needs exactly two more rock. An = sign joins the empty cells in \
             columns 1 and 2: they hold the same hand. If both were rock, every other \
             empty cell of the row would be paper, and columns 3 to 5 would hold paper \
             three times in a row.",
            "So in row 5, columns 1 and 2 are paper.",
        ]
    );

    // A sign between two of the other cells.
    let sign = Witness::Sign {
        edge: Line::Row(4).edge(4),
    };
    assert_eq!(
        told_of(&row(".=. . R .x."), last_pair(&[Cell::new(4, 3)], sign))[1],
        "Row 5 needs exactly two more rock. An = sign joins the empty cells in \
         columns 1 and 2: they hold the same hand. If both were rock, every other \
         empty cell of the row would be paper, and that would break the x sign between \
         columns 5 and 6."
    );

    // Three of the hand itself: the pair and the cell beside it.
    let beside = Witness::Triple {
        cells: cells(0),
        hand: R,
    };
    assert_eq!(
        told_of(&row(".=. R . . P"), last_pair(&[Cell::new(4, 2)], beside))[1],
        "Row 5 needs exactly two more rock. An = sign joins the empty cells in \
         columns 1 and 2: they hold the same hand. If both were rock, columns 1 to 3 \
         would hold rock three times in a row."
    );
}

/// A step of a `group-count` for paper in `line`: the positions of the
/// cells that hold paper, of the `x` signs, of the first cell of every
/// capped pair with that of its cap, of the first cell of every run of
/// three, and of the cells that the step fills with rock. The second cell of a
/// capped pair is the one behind the first, or behind the cap where that is
/// the one behind the first.
fn group_count(
    line: Line,
    held: &[u8],
    pairs: &[u8],
    capped: &[(u8, u8)],
    triples: &[u8],
    filled: &[u8],
) -> Step {
    let actions = filled.iter().map(|&pos| Action::Place {
        cell: line.cell(pos),
        hand: R,
    });
    Step {
        technique: Technique::GroupCount,
        actions: actions.collect(),
        reason: Reason::GroupCount {
            line,
            hand: P,
            cells: held.iter().map(|&pos| line.cell(pos)).collect(),
            pairs: pairs.iter().map(|&pos| line.edge(pos)).collect(),
            capped: capped
                .iter()
                .map(|&(first, cap)| CappedPair {
                    cells: [
                        line.cell(first),
                        line.cell(first + if cap == first + 1 { 2 } else { 1 }),
                    ],
                    cap: line.cell(cap),
                })
                .collect(),
            triples: triples
                .iter()
                .map(|&first| [line.cell(first), line.cell(first + 1), line.cell(first + 2)])
                .collect(),
        },
    }
}

#[test]
fn a_group_count_names_every_kind_of_group_once() {
    // The fourth column holds `. . . P R . . P` with an `x` between
    // its first two cells.
    let column = group_count(Line::Col(3), &[3, 7], &[0], &[(5, 4)], &[], &[2]);
    assert_eq!(
        told_of(&empty(8), column),
        [
            "group-count (hard)",
            "In column 4, an x sign joins the empty cells in rows 1 and 2: exactly one \
             of them is paper. The empty cells in rows 6 and 7 lie next to the rock in \
             row 5: if both were rock, rows 5 to 7 would hold rock three times in a row, \
             so at least one of them is paper. Together these 2 groups hold at least 2 \
             paper. The column already holds paper in 2 cells and may hold it in 4, so \
             each group holds exactly one paper and no paper is left for the other empty \
             cells.",
            "So row 3, column 4 is rock.",
        ]
    );

    // The second row holds `P . . P . . . .` with an `x` between its
    // second and its third cell.
    let row = group_count(Line::Row(1), &[0, 3], &[1], &[], &[4], &[7]);
    assert_eq!(
        told_of(&empty(8), row),
        [
            "group-count (hard)",
            "In row 2, an x sign joins the empty cells in columns 2 and 3: exactly one \
             of them is paper. Columns 5 to 7 are empty: they cannot all three be rock, \
             so at least one of them is paper. Together these 2 groups hold at least 2 \
             paper. The row already holds paper in 2 cells and may hold it in 4, so each \
             group holds exactly one paper and no paper is left for the other empty \
             cells.",
            "So row 2, column 8 is rock.",
        ]
    );
}

#[test]
fn a_group_count_tells_several_groups_of_a_kind_in_one_sentence() {
    // The first row holds `P . . R . . P .`: both pairs lie next to
    // the same rock.
    let shared = group_count(Line::Row(0), &[0, 6], &[], &[(1, 3), (4, 3)], &[], &[7]);
    assert_eq!(
        told_of(&empty(8), shared)[1],
        "In row 1, the empty cells in columns 2 and 3 lie next to the rock in column 4, \
         and so do those in columns 5 and 6: two rock in such a pair would stand three \
         in a row with the rock next to it, so each of these pairs holds at least one \
         paper. Together these 2 groups hold at least 2 paper. The row already holds \
         paper in 2 cells and may hold it in 4, so each group holds exactly one paper \
         and no paper is left for the other empty cells."
    );

    // The first column of a board of ten holds `R . . P . . R P . P`:
    // each pair has its own rock.
    let apart = group_count(Line::Col(0), &[3, 7, 9], &[], &[(1, 0), (4, 6)], &[], &[8]);
    assert_eq!(
        told_of(&empty(10), apart)[1],
        "In column 1, the empty cells in rows 2 and 3 lie next to the rock in row 1, \
         and those in rows 5 and 6 next to the rock in row 7: two rock in such a pair \
         would stand three in a row with the rock next to it, so each of these pairs \
         holds at least one paper. Together these 2 groups hold at least 2 paper. The \
         column already holds paper in 3 cells and may hold it in 5, so each group \
         holds exactly one paper and no paper is left for the other empty cells."
    );

    // The first row of the board holds `. . . P . . . P P .`, and the
    // second `P . . . . P . . . .` with an `x` behind its second and
    // behind its fourth cell.
    let runs = group_count(Line::Row(0), &[3, 7, 8], &[], &[], &[0, 4], &[9]);
    assert_eq!(
        told_of(&empty(10), runs)[1],
        "In row 1, columns 1 to 3 and columns 5 to 7 are empty: no three rock may stand \
         in a row, so each of these runs of three holds at least one paper. Together \
         these 2 groups hold at least 2 paper. The row already holds paper in 3 cells \
         and may hold it in 5, so each group holds exactly one paper and no paper is \
         left for the other empty cells."
    );
    let mixed = group_count(Line::Row(1), &[0, 5], &[1, 3], &[], &[6], &[9]);
    assert_eq!(
        told_of(&empty(10), mixed)[1],
        "In row 2, x signs join the empty cells in columns 2 and 3, and columns 4 and \
         5: each pair holds paper exactly once. Columns 7 to 9 are empty: they cannot \
         all three be rock, so at least one of them is paper. Together these 3 groups \
         hold at least 3 paper. The row already holds paper in 2 cells and may hold it \
         in 5, so each group holds exactly one paper and no paper is left for the other \
         empty cells."
    );
}

#[test]
fn a_group_count_with_one_group_speaks_of_its_cells() {
    // The first row holds `R . . R P . P P`.
    let pair = group_count(Line::Row(0), &[4, 6, 7], &[], &[(1, 0)], &[], &[5]);
    assert_eq!(
        told_of(&empty(8), pair),
        [
            "group-count (hard)",
            "In row 1, the empty cells in columns 2 and 3 lie next to the rock in column \
             1: if both were rock, columns 1 to 3 would hold rock three times in a row, \
             so at least one of them is paper. The row already holds paper in 3 cells \
             and may hold it in 4, so exactly one of them is paper and no paper is left \
             for the other empty cells.",
            "So row 1, column 6 is rock.",
        ]
    );

    // The last column holds `. . . . P R P P`.
    let run = group_count(Line::Col(7), &[4, 6, 7], &[], &[], &[0], &[3]);
    assert_eq!(
        told_of(&empty(8), run)[1],
        "In column 8, rows 1 to 3 are empty: they cannot all three be rock, so at least \
         one of them is paper. The column already holds paper in 3 cells and may hold it \
         in 4, so exactly one of them is paper and no paper is left for the other empty \
         cells."
    );
}

#[test]
fn a_group_count_tells_a_pair_around_a_placed_cell() {
    let puzzle = "
        +-----------------+
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | .x. . P . R . P |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        +-----------------+";
    let around = group_count(Line::Row(2), &[3, 7], &[0], &[(4, 5)], &[], &[2]);
    assert_eq!(first_step(puzzle), around);
    assert_eq!(
        told_of(puzzle, around),
        [
            "group-count (hard)",
            "In row 3, an x sign joins the empty cells in columns 1 and 2: exactly one \
             of them is paper. The empty cells in columns 5 and 7 lie on both sides of \
             the rock in column 6: if both were rock, columns 5 to 7 would hold rock \
             three times in a row, so at least one of them is paper. Together these 2 \
             groups hold at least 2 paper. The row already holds paper in 2 cells and \
             may hold it in 4, so each group holds exactly one paper and no paper is \
             left for the other empty cells.",
            "So row 3, column 3 is rock.",
        ]
    );

    // The first column of a board of ten holds `. R . P . R . P P .`, and the
    // second `. R . P R . . P P .`.
    let both = [(0, 1), (4, 5)];
    let both = group_count(Line::Col(0), &[3, 7, 8], &[], &both, &[], &[9]);
    assert_eq!(
        told_of(&empty(10), both)[1],
        "In column 1, the empty cells in rows 1 and 3 lie on both sides of the rock in \
         row 2, and those in rows 5 and 7 on both sides of the rock in row 6: two rock \
         in such a pair would stand three in a row with the rock between them, so each \
         of these pairs holds at least one paper. Together these 2 groups hold at least \
         2 paper. The column already holds paper in 3 cells and may hold it in 5, so \
         each group holds exactly one paper and no paper is left for the other empty \
         cells."
    );
    let one = [(0, 1), (5, 4)];
    let one = group_count(Line::Col(1), &[3, 7, 8], &[], &one, &[], &[9]);
    assert_eq!(
        told_of(&empty(10), one)[1],
        "In column 2, the empty cells in rows 1 and 3 lie on both sides of the rock in \
         row 2, and those in rows 6 and 7 next to the rock in row 5: two rock in such a \
         pair would stand three in a row with the rock next to or between them, so each \
         of these pairs holds at least one paper. Together these 2 groups hold at least \
         2 paper. The column already holds paper in 3 cells and may hold it in 5, so \
         each group holds exactly one paper and no paper is left for the other empty \
         cells."
    );
}

#[test]
fn a_balanced_block_is_told_with_its_pairs() {
    let alone = told(
        "
        +-------------+
        | . . R . PxR |
        |         x   |
        | . RxP . R . |
        |     =       |
        | . . P . .x. |
        |           = |
        | . . R . . . |
        |             |
        | . . .=. .=. |
        |             |
        | . . . P . . |
        +-------------+",
    );
    assert_eq!(
        alone,
        [
            "balanced-block (hard)",
            "In column 6, rows 2 to 5 are empty and an = sign joins the middle two. \
             Whatever those two hold, the cells beside them hold the other hand, \
             so the four cells hold rock exactly twice. With the 1 cell that already \
             holds rock, that makes 3, as many as the column may hold.",
            "So row 6, column 6 is paper.",
        ]
    );

    let with_a_pair = told(
        "
        +-----------------+
        | . .x. PxR P R . |
        |                 |
        | . R . . . . P . |
        |           x     |
        | . P . . . . P . |
        |   =             |
        | . P . .x. . R . |
        |                 |
        | . R . . . . P . |
        |                 |
        | . . . P . . R . |
        |         x =     |
        | . . . R . . . . |
        | =               |
        | . . . . . . . . |
        +-----------------+",
    );
    assert_eq!(
        with_a_pair,
        [
            "balanced-block (hard)",
            "In column 6, rows 5 to 8 are empty and an = sign joins the middle two. \
             Whatever those two hold, the cells beside them hold the other hand, \
             so the four cells hold paper exactly twice. An x sign joins the empty cells \
             in rows 2 and 3: exactly one of them is paper. With the 1 cell that already \
             holds paper, that makes 4, as many as the column may hold.",
            "So row 4, column 6 is rock.",
        ]
    );
}

#[test]
fn a_line_enumeration_lists_the_completions() {
    let two = told(
        "
        +-------------+
        | . . . . . . |
        |       =     |
        | . . . . . . |
        |             |
        | .=. . . . . |
        |             |
        | . . R P . . |
        |             |
        | . . .=. . . |
        |   =         |
        | . . . .x. . |
        +-------------+",
    );
    assert_eq!(
        two,
        [
            "line-enumeration (hard)",
            "Column 4 can be completed in 2 ways, from top to bottom: \
             R R P P R P and P P R P R R. \
             These are all the ways to fill the column without breaking a rule: \
             the column needs 3 more rock and 2 more paper, an = sign joins the cells \
             in rows 1 and 2, and no three equal hands may stand in a row. \
             A cell that holds the same hand in all of them is certain.",
            "So row 5, column 4 is rock.",
        ]
    );

    // The most completions that a step lists.
    let three = told(
        "
        +-----------------+
        | R . . R . . .=. |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        +-----------------+",
    );
    assert_eq!(
        three,
        [
            "line-enumeration (hard)",
            "Row 1 can be completed in 3 ways, from left to right: \
             R R P R P R P P, R P R R P R P P and R P P R P P R R. \
             These are all the ways to fill the row without breaking a rule: \
             the row needs 2 more rock and 4 more paper, an = sign joins the cells \
             in columns 7 and 8, and no three equal hands may stand in a row. \
             A cell that holds the same hand in all of them is certain.",
            "So row 1, column 5 is paper.",
        ]
    );

    let one = told(
        "
        +-----------------+
        | R . .=. . .=. . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        |                 |
        | . . . . . . . . |
        +-----------------+",
    );
    assert_eq!(
        one,
        [
            "line-enumeration (hard)",
            "Row 1 can be completed in one way only, from left to right: R R P P R P P R. \
             Every other way to fill the row breaks a rule: the row needs 3 more rock \
             and 4 more paper, = signs join the cells in columns 3 and 4 and in columns \
             6 and 7, and no three equal hands may stand in a row.",
            "So in row 1, columns 2, 5 and 8 are rock and columns 3, 4, 6 and 7 are paper.",
        ]
    );
}

#[test]
fn a_line_enumeration_names_what_its_completions_have_to_respect() {
    // The third column needs three of each hand and has two signs of
    // different kinds between its empty cells. The sign between the
    // two hands at its top holds already and is not named.
    let signs = told(
        "
        +-----------------+
        | P P R . . . . . |
        |   x x           |
        | R=R P . . PxRxP |
        | x               |
        | P . . . . .=. . |
        | x               |
        | R . . .x. . . . |
        |                 |
        | . .=. . . .x. . |
        |     x           |
        | . . . . . . . . |
        | =         x =   |
        | . . . .x.x. . . |
        |     = =       x |
        | . . . . . . . . |
        +-----------------+",
    );
    assert_eq!(
        signs,
        [
            "line-enumeration (hard)",
            "Column 3 can be completed in one way only, from top to bottom: \
             R P R R P R P P. Every other way to fill the column breaks a rule: \
             the column needs 3 more rock and 3 more paper, an x sign joins the cells \
             in rows 5 and 6, an = sign joins the cells in rows 7 and 8, and no three \
             equal hands may stand in a row.",
            "So in column 3, rows 3, 4 and 6 are rock and rows 5, 7 and 8 are paper.",
        ]
    );

    // Without a sign at an empty cell, the count and the rule against
    // three in a row are all there is.
    let line = Line::Row(0);
    let step = Step {
        technique: Technique::LineEnumeration,
        actions: vec![place(0, 3, P)],
        reason: Reason::LineEnumeration {
            line,
            total: 2,
            completions: vec![vec![R, P, P, R, P, R], vec![R, R, P, P, R, P]],
        },
    };
    assert_eq!(
        told_of(&empty(6), step)[1],
        "Row 1 can be completed in 2 ways, from left to right: R P P R P R and \
         R R P P R P. These are all the ways to fill the row without breaking a rule: \
         the row needs 2 more rock and 2 more paper, and no three equal hands may stand \
         in a row. A cell that holds the same hand in all of them is certain."
    );
}

#[test]
fn a_what_if_is_told_round_by_round() {
    let conflict = told_what_if(
        "
        +---------+
        | . . . . |
        | x   x   |
        | . . .x. |
        |         |
        | .x. . . |
        |   =     |
        | . . . R |
        +---------+",
    );
    assert_eq!(
        conflict,
        [
            "what-if-short (master), a chain of 4 deductions",
            "Suppose row 3, column 1 holds paper. That forces at the same time:",
            "  - Row 3, column 2 is rock: in row 3, an x sign joins the cells in columns \
             1 and 2: they hold different hands. The cell in column 1 holds paper.",
            "  - Row 4, column 1 is rock: in column 1, an x sign joins the empty cells \
             in rows 1 and 2: exactly one of them is paper. With the 1 cell that already \
             holds paper, that makes 2, as many as the column may hold.",
            "Now row 4, column 2 would have to be rock and paper at once:",
            "  - rock, because in column 2, an = sign joins the cells in rows 3 and 4: \
             they hold the same hand. The cell in row 3 holds rock.",
            "  - paper, because row 4 already holds rock in 2 cells, as many as a row \
             may hold.",
            "So row 3, column 1 cannot hold paper: it is rock.",
        ]
    );
}

#[test]
fn two_hands_for_a_cell_are_one_statement_in_the_first_round_too() {
    // Both deductions rest on the assumed hand alone: nothing is
    // forced before the cell would have to take two hands.
    let board = "
        +---------+
        | .=. . R |
        |         |
        | . . . . |
        |         |
        | . . . . |
        |         |
        | . . . . |
        +---------+";
    let chain = vec![
        Implication {
            round: 1,
            action: place(0, 1, R),
            reason: Reason::Sign {
                edge: Line::Row(0).edge(0),
                sign: Sign::Same,
                from: Cell::new(0, 0),
                hand: R,
            },
        },
        Implication {
            round: 1,
            action: place(0, 1, P),
            reason: Reason::QuotaFull {
                line: Line::Row(0),
                hand: R,
                cells: vec![Cell::new(0, 0), Cell::new(0, 3)],
            },
        },
    ];
    let step = Step {
        technique: Technique::WhatIfShort,
        actions: vec![place(0, 0, P)],
        reason: Reason::WhatIf {
            cell: Cell::new(0, 0),
            assumed: R,
            chain,
            contradiction: Contradiction::Conflict {
                cell: Cell::new(0, 1),
            },
        },
    };
    assert_eq!(
        told_of(board, step),
        [
            "what-if-short (master), a chain of 2 deductions",
            "Suppose row 1, column 1 holds rock.",
            "Now row 1, column 2 would have to be rock and paper at once:",
            "  - rock, because in row 1, an = sign joins the cells in columns 1 and 2: \
             they hold the same hand. The cell in column 1 holds rock.",
            "  - paper, because row 1 already holds rock in 2 cells, as many as a row \
             may hold.",
            "So row 1, column 1 cannot hold rock: it is paper.",
        ]
    );
}

#[test]
fn the_moves_of_one_instance_stand_together() {
    // Both ends of the equal pair are moves of the chain.
    let triple = told_what_if(
        "
        +---------+
        | . . . . |
        |         |
        | . .=. . |
        |   =     |
        | . .=. . |
        |         |
        | . . R . |
        +---------+",
    );
    assert_eq!(
        triple,
        [
            "what-if-short (master), a chain of 3 deductions",
            "Suppose row 1, column 2 holds paper. That forces:",
            "  - In column 2, rows 2 and 3 are rock: in column 2, an = sign joins the \
             empty cells in rows 2 and 3: they hold the same hand. Next to them, the cell \
             in row 1 holds paper, so paper in both would make three in a row.",
            "Which in turn forces at the same time:",
            "  - Row 2, column 3 is rock: in row 2, an = sign joins the cells in columns \
             2 and 3: they hold the same hand. The cell in column 2 holds rock.",
            "  - Row 3, column 3 is rock: in row 3, an = sign joins the cells in columns \
             2 and 3: they hold the same hand. The cell in column 2 holds rock.",
            "Now column 3 holds rock three times in a row, in rows 2 to 4.",
            "So row 1, column 2 cannot hold paper: it is rock.",
        ]
    );
}

#[test]
fn a_hand_too_many_and_a_broken_sign_end_a_chain() {
    let quota = told_what_if(
        "
        +---------+
        | . . R . |
        |         |
        | . R . . |
        |       = |
        | P . . . |
        |         |
        | .x.x. . |
        +---------+",
    );
    assert_eq!(quota.len(), 8);
    assert_eq!(quota[1], "Suppose row 1, column 2 holds rock. That forces:");
    assert_eq!(quota[3], "Which in turn forces at the same time:");
    assert_eq!(
        quota[2],
        "  - In row 1, columns 1 and 4 are paper: in row 1, the cells in columns 2 and 3 \
         both hold rock. A third rock next to them would make three in a row."
    );
    assert_eq!(
        quota[6..],
        [
            "Now row 2 holds rock in 3 cells, but it may hold it in 2 only.",
            "So row 1, column 2 cannot hold rock: it is paper.",
        ]
    );

    let sign = told_what_if(
        "
        +---------+
        | . . .x. |
        | x   =   |
        | . .x.x. |
        |   x     |
        | P . . . |
        |         |
        | R . . . |
        +---------+",
    );
    assert_eq!(sign.len(), 8);
    assert_eq!(
        sign[2],
        "  - In row 3, columns 2 and 3 are rock: row 3 already holds paper in 2 cells, \
         as many as a row may hold."
    );
    assert_eq!(
        sign[6..],
        [
            "Now the x sign in row 2 joins two equal hands, in columns 2 and 3.",
            "So row 3, column 4 cannot hold paper: it is rock.",
        ]
    );
}

/// A puzzle whose what-if has two `last-one` of three cells, one of two and
/// one of a single cell.
const LAST_ONES: &str = "
    +---------+
    | . .=. . |
    | x       |
    | . . P . |
    |   =     |
    | . . . . |
    |         |
    | .=. . . |
    +---------+";

#[test]
fn a_witness_of_a_broken_sign_names_the_sign() {
    let long = told_what_if(LAST_ONES);
    assert_eq!(long.len(), 11);
    // Eight moves in five deductions.
    assert_eq!(long[0], "what-if-long (master), a chain of 5 deductions");
    assert_eq!(
        long[1..3],
        [
            "Suppose row 2, column 2 holds rock. That forces:",
            "  - In column 2, rows 1 and 4 are paper and row 3 is rock: column 2 needs \
             exactly one more rock; its other empty cells will be paper. The rock cannot \
             go into row 1: that would break the = sign between rows 2 and 3. It cannot \
             go into row 4: that would break the = sign between rows 2 and 3. That \
             leaves row 3 for it.",
        ]
    );
    assert_eq!(
        long[9],
        "Now row 3 holds rock three times in a row, in columns 1 to 3."
    );
}

#[test]
fn a_last_pair_in_a_chain_is_told_with_its_whole_reason() {
    // The chain needs one of the two cells of the equal pair: what
    // stops the paper in both is the reason for that cell too.
    let pair = told_what_if(
        "
        +-------------+
        | R . . P R P |
        |   =   =     |
        | . . RxP . R |
        |   x       = |
        | . . . R P R |
        |             |
        | R . . P RxP |
        |   x         |
        | .=. . R P . |
        |   x         |
        | P . . R . . |
        +-------------+",
    );
    assert_eq!(
        pair,
        [
            "what-if-short (master), a chain of 3 deductions",
            "Suppose row 6, column 3 holds rock. That forces:",
            "  - In row 6, columns 2 and 5 are paper: in row 6, the cells in columns 3 \
             and 4 both hold rock. A third rock next to them would make three in a row.",
            "Which in turn forces at the same time:",
            "  - Row 2, column 5 is rock: column 5 already holds paper in 3 cells, as \
             many as a column may hold.",
            "  - Row 2, column 2 is rock: column 2 needs exactly two more paper. An = \
             sign joins the empty cells in rows 1 and 2: they hold the same hand. If \
             both were paper, every other empty cell of the column would be rock, and \
             rows 3 to 5 would hold rock three times in a row. The cell in row 1 takes \
             rock as well, but the chain does not need it.",
            "Now row 2 holds rock in 4 cells, but it may hold it in 3 only.",
            "So row 6, column 3 cannot hold rock: it is paper.",
        ]
    );
}

/// The lines of `text` that say what becomes of the other cell of an
/// `=` pair.
fn remarks(text: &[String]) -> Vec<&str> {
    let remarked = |line: &&String| line.contains("the chain does not need it");
    text.iter().filter(remarked).map(String::as_str).collect()
}

#[test]
fn the_other_cell_of_an_equal_pair_is_told_where_no_move_fills_it() {
    // Both deductions of the last round fill one cell of their pair,
    // one because of the paper above it and one for the lack of room.
    let both = told_what_if(
        "
        +---------+
        | .=. . . |
        |         |
        | . . . . |
        |   =     |
        | . . . P |
        | =   x   |
        | . . . . |
        +---------+",
    );
    assert_eq!(
        both,
        [
            "what-if-short (master), a chain of 3 deductions",
            "Suppose row 1, column 3 holds paper. That forces:",
            "  - In row 1, columns 1 and 2 are rock: in row 1, an = sign joins the empty \
             cells in columns 1 and 2: they hold the same hand. Next to them, the cell in \
             column 3 holds paper, so paper in both would make three in a row.",
            "Which in turn forces at the same time:",
            "  - Row 3, column 2 is paper: in column 2, an = sign joins the empty cells \
             in rows 2 and 3: they hold the same hand. Next to them, the cell in row 1 \
             holds rock, so rock in both would make three in a row. The cell in row 2 \
             takes paper as well, but the chain does not need it.",
            "  - Row 3, column 1 is paper: in column 1, an = sign joins the empty cells \
             in rows 3 and 4: they hold the same hand. The column may hold rock in 2 \
             cells and already does in 1, so there is no room for two more. The cell in \
             row 4 takes paper as well, but the chain does not need it.",
            "Now row 3 holds paper in 3 cells, but it may hold it in 2 only.",
            "So row 1, column 3 cannot hold paper: it is rock.",
        ]
    );

    // The pair gives one of the two hands of the contradiction.
    let conflict = told_what_if(
        "
        +---------+
        | . . . . |
        |         |
        | . P . . |
        |     =   |
        | . . . P |
        | =       |
        | .x. . . |
        +---------+",
    );
    assert_eq!(
        remarks(&conflict),
        [
            "  - paper, because in column 1, an = sign joins the empty cells in rows 3 and \
          4: they hold the same hand. Next to them, the cell in row 2 holds rock, so \
          rock in both would make three in a row. The cell in row 4 takes paper as well, \
          but the chain does not need it."
        ]
    );
}

#[test]
fn the_other_cell_of_an_equal_pair_is_left_out_where_a_move_fills_it() {
    // The = pair of column 3 gives the paper in row 6. The chain takes
    // the paper in row 5 from the = pair of row 5, which gives the
    // cell next to it as well.
    let elsewhere = told_what_if(
        "
        +-------------+
        | . . . .=. . |
        |     =       |
        | . . . . . P |
        |             |
        | . . . . . R |
        |   =     x = |
        | P . . . . R |
        |             |
        | R . .=. . P |
        |   x =       |
        | . . . . . . |
        +-------------+",
    );
    assert_eq!(
        elsewhere[10..12],
        [
            "  - In row 5, columns 3 and 4 are paper: in row 5, an = sign joins the empty \
             cells in columns 3 and 4: they hold the same hand. Next to them, the cell in \
             column 2 holds rock, so rock in both would make three in a row.",
            "  - Row 6, column 3 is paper: in column 3, an = sign joins the empty cells in \
             rows 5 and 6: they hold the same hand. Next to them, the cell in row 4 holds \
             rock, so rock in both would make three in a row.",
        ]
    );
    assert_eq!(remarks(&elsewhere), [""; 0]);
}

#[test]
fn a_last_one_in_a_chain_is_told_with_the_cells_of_its_moves() {
    // The last move of this chain fills the one cell that is left for
    // the rock of column 1, which rests on what stops the rock in
    // every other cell.
    let left = told_what_if(LAST_ONES);
    assert_eq!(
        left[8],
        "  - Row 3, column 1 is rock: column 1 needs exactly one more rock; its other \
         empty cells will be paper. The rock cannot go into row 2: that would break the \
         x sign between rows 1 and 2. That leaves row 3 for it."
    );
    // Of the three cells that the `last-one` of row 1 fills, the
    // chain needs two.
    assert_eq!(
        left[5],
        "  - In row 1, column 1 is rock and column 3 is paper: row 1 needs exactly one \
         more paper; its other empty cells will be rock. The paper cannot go into \
         column 1: that would break the = sign between columns 2 and 3. It cannot go \
         into column 4: that would break the = sign between columns 2 and 3. That \
         leaves column 3 for it."
    );

    // No cell of row 2 can take its last paper. The chain needs the
    // rock in columns 3 and 4, which rests on these two cells alone,
    // so the text says nothing about the other empty cells of the row.
    let none = told_what_if(
        "
        +-----------------+
        | . . P R R P=P R |
        |                 |
        | P R . .=. . . . |
        |                 |
        | . . . . P R . P |
        |                 |
        | . . P . . . .=. |
        |                 |
        | . .x. . R P=P R |
        |                 |
        | . . . . P R R P |
        |   x             |
        | . . P R=R P R P |
        |   x             |
        | . .=. . PxR P R |
        +-----------------+",
    );
    assert_eq!(
        none,
        [
            "what-if-short (master), a chain of 4 deductions",
            "Suppose row 2, column 7 holds paper. That forces:",
            "  - Row 4, column 7 is rock: column 7 already holds paper in 4 cells, as \
             many as a column may hold.",
            "Which in turn forces:",
            "  - Row 4, column 8 is rock: in row 4, an = sign joins the cells in columns \
             7 and 8: they hold the same hand. The cell in column 7 holds rock.",
            "Which in turn forces:",
            "  - Row 2, column 8 is paper: column 8 already holds rock in 4 cells, as \
             many as a column may hold.",
            "Which in turn forces:",
            "  - In row 2, columns 3 and 4 are rock: row 2 needs exactly one more paper; \
             its other empty cells will be rock. The paper cannot go into column 3: \
             columns 4 to 6 would then hold rock three times in a row. It cannot go \
             into column 4: that would break the = sign between columns 4 and 5.",
            "Now row 2 holds rock three times in a row, in columns 2 to 4.",
            "So row 2, column 7 cannot hold paper: it is rock.",
        ]
    );
}

#[test]
fn a_line_beyond_help_is_called_so_only_where_every_cell_was_told() {
    // No cell of column 1 can take its last rock, and the chain ends
    // with a paper too many in that column: it needs all four cells.
    // The text has told what stops the rock in each of them, so it can
    // say that none is left.
    let all = told_what_if(
        "
        +-------------+
        | . . .x. R P |
        |             |
        | . . . . P . |
        | x       =   |
        | . R . . P . |
        | x   x       |
        | . . . . R P |
        |     x       |
        | . . . . . R |
        | x         = |
        | . . .x. . R |
        +-------------+",
    );
    assert_eq!(all.len(), 10);
    assert_eq!(
        all[7..],
        [
            "  - In column 1, rows 2, 3, 5 and 6 are paper: column 1 needs exactly one \
             more rock; its other empty cells will be paper. The rock cannot go into row \
             2: that would break the x sign between rows 5 and 6. It cannot go into row \
             3: that would break the x sign between rows 3 and 4. It cannot go into row \
             5: that would break the x sign between rows 2 and 3. It cannot go into row \
             6: that would break the x sign between rows 2 and 3. No cell is left for \
             it, so the column cannot be completed at all.",
            "Now column 1 holds paper in 4 cells, but it may hold it in 3 only.",
            "So row 2, column 2 cannot hold rock: it is paper.",
        ]
    );

    // Column 2 has no cell for its last paper either, but the chain
    // needs one of its cells only, as one of the two hands that the
    // cell would have to take. What stops the paper there is all that
    // the text says: a claim about the other cells would be one that
    // the reader cannot check, and the chain does not rest on it.
    let one = told_what_if(
        "
        +-------------+
        | . . . . . . |
        |       =   x |
        | . . . . . . |
        |           x |
        | . .=. . . . |
        |   =         |
        | P . . . . . |
        |           x |
        | . . . .x. . |
        |   = x       |
        | .x. . .x. . |
        +-------------+",
    );
    assert_eq!(one.len(), 10);
    assert_eq!(
        one[6..],
        [
            "Now row 4, column 2 would have to be paper and rock at once:",
            "  - paper, because in column 2, an = sign joins the cells in rows 3 and 4: \
             they hold the same hand. The cell in row 3 holds paper.",
            "  - rock, because column 2 needs exactly one more paper; its other empty \
             cells will be rock. The paper cannot go into row 4: that would break the = \
             sign between rows 5 and 6.",
            "So row 5, column 1 cannot hold paper: it is rock.",
        ]
    );
}

#[test]
fn a_step_fits_on_one_line_of_a_list() {
    let pair = first_step(
        "
        +---------+
        | P P R=R |
        |         |
        | R R . . |
        |         |
        | RxP . . |
        |         |
        | P R R P |
        +---------+",
    );
    assert_eq!(
        step_line(Hands::Two, 1, &pair),
        "  1  pair              r2c3=P"
    );
    let behind = Witness::Triple {
        cells: [Cell::new(4, 2), Cell::new(4, 3), Cell::new(4, 4)],
        hand: P,
    };
    assert_eq!(
        step_line(Hands::Two, 7, &last_pair(&[Cell::new(4, 5)], behind)),
        "  7  last-pair         r5c1=P r5c2=P"
    );
    let counted = group_count(Line::Col(3), &[3, 7], &[0], &[(5, 4)], &[], &[2]);
    assert_eq!(
        step_line(Hands::Two, 31, &counted),
        " 31  group-count       r3c4=R"
    );
    let capped = first_step(
        "
        +---------+
        | PxRxP R |
        | =       |
        | P . . . |
        |       = |
        | R . . . |
        |         |
        | R . . . |
        +---------+",
    );
    assert_eq!(
        step_line(Hands::Two, 12, &capped),
        " 12  equal-pair-capped r2c4=P r3c4=P"
    );
    let what_if = first_what_if(
        "
        +---------+
        | . .=. . |
        | x       |
        | . . P . |
        |   =     |
        | . . . . |
        |         |
        | .=. . . |
        +---------+",
    );
    assert_eq!(
        step_line(Hands::Two, 100, &what_if),
        "100  what-if-long      r2c2=P  (chain of 5)"
    );

    let steps = [pair.clone(), capped, pair, what_if];
    assert_eq!(
        technique_counts(Hands::Two, &steps),
        [
            (Technique::Pair, 2),
            (Technique::EqualPairCapped, 1),
            (Technique::WhatIfLong, 1),
        ]
    );
    assert_eq!(technique_counts(Hands::Two, &[]), []);
}
