//! Steps: what the logic solver concludes, by which technique and why.

use std::fmt;

use guchopa_core::{Cell, Edge, Hand, Line, Sign, Violation};

use super::{techniques, three};

/// Every technique with its tier, in the order of the type, which is the
/// order of the ladder of either game.
///
/// The tiers and the limits below are the constants that a calibration of
/// the difficulty sets. They are defined here and nowhere else.
const TIERS: [(Technique, Difficulty); 25] = [
    (Technique::Pair, Difficulty::Easy),
    (Technique::Sandwich, Difficulty::Easy),
    (Technique::Sign, Difficulty::Easy),
    (Technique::QuotaFull, Difficulty::Easy),
    (Technique::EqualPairCapped, Difficulty::Medium),
    (Technique::EqualPairQuota, Difficulty::Medium),
    (Technique::CrossPairCount, Difficulty::Medium),
    (Technique::LastOne, Difficulty::Medium),
    (Technique::LastPair, Difficulty::Medium),
    (Technique::GroupCount, Difficulty::Hard),
    (Technique::BalancedBlock, Difficulty::Hard),
    (Technique::LineEnumeration, Difficulty::Hard),
    (Technique::Rectangle, Difficulty::Expert),
    (Technique::LastHand, Difficulty::Easy),
    (Technique::LastPlace, Difficulty::Easy),
    (Technique::LinkedLastHand, Difficulty::Medium),
    (Technique::LinkedLastPlace, Difficulty::Medium),
    (Technique::ChainedLastHand, Difficulty::Hard),
    (Technique::ChainedLastPlace, Difficulty::Hard),
    (Technique::LineCount, Difficulty::Hard),
    (Technique::HandFit, Difficulty::Hard),
    (Technique::LineFit, Difficulty::Hard),
    (Technique::LongLineFit, Difficulty::Expert),
    (Technique::WhatIfShort, Difficulty::Master),
    (Technique::WhatIfLong, Difficulty::Master),
];

/// The largest [`chain_length`] of a step of [`Technique::WhatIfShort`],
/// unless a configuration says otherwise.
pub(crate) const SHORT_CHAIN: u8 = 4;

/// The largest [`chain_length`] of a step of [`Technique::WhatIfLong`],
/// unless a configuration says otherwise.
pub(crate) const LONG_CHAIN: u8 = 12;

/// The largest number of completions of a line that
/// [`Technique::LineEnumeration`], [`Technique::Rectangle`] and
/// [`Technique::LineFit`] list, unless a configuration says otherwise.
pub(crate) const MAX_COMPLETIONS: u8 = 3;

/// The largest number of completions of a line that
/// [`Technique::LongLineFit`] lists, unless a configuration says otherwise.
pub(crate) const MAX_LONG_COMPLETIONS: u8 = 6;

/// The largest number of fits of a hand in a line that
/// [`Technique::HandFit`] lists, unless a configuration says otherwise.
pub(crate) const MAX_FITS: u8 = 3;

/// The largest reach of an [`Exclusion`] that a technique of the medium tier
/// and a what-if of the three-hand game look at. It is no setting: the
/// names of the techniques depend on it.
pub(crate) const NEAR_REACH: usize = 1;

// The table is indexed by the technique, so it has to list the techniques in
// the order of their declaration. A solver tries the techniques of its game
// from the cheapest on, and the type is ordered in the same way, so both
// ladders have to ascend as well.
const _: () = {
    let mut rung = 0;
    while rung < TIERS.len() {
        assert!(TIERS[rung].0 as usize == rung);
        rung += 1;
    }
    let mut rung = 1;
    while rung < Technique::LADDER.len() {
        assert!((Technique::LADDER[rung - 1] as usize) < Technique::LADDER[rung] as usize);
        rung += 1;
    }
    let mut rung = 1;
    while rung < Technique::THREE_HAND_LADDER.len() {
        let [lower, upper] = [
            Technique::THREE_HAND_LADDER[rung - 1],
            Technique::THREE_HAND_LADDER[rung],
        ];
        assert!((lower as usize) < upper as usize);
        rung += 1;
    }
    // A cap on the tier allows both what-if techniques or neither of them.
    let short = TIERS[Technique::WhatIfShort as usize].1;
    let long = TIERS[Technique::WhatIfLong as usize].1;
    assert!(short as usize == long as usize);
};

/// How hard a puzzle is: the hardest kind of reasoning that it asks for.
///
/// The tiers are ordered from the easiest to the hardest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Difficulty {
    /// One look at a pair of cells, a sign or a full line is enough.
    Easy,
    /// Signs have to be combined with the count of a line.
    Medium,
    /// A whole line has to be thought through.
    Hard,
    /// A line has to be thought through with more to keep in view than for
    /// [`Difficulty::Hard`]: with what three other lines say of two of its
    /// cells, or with a longer list of the ways to complete it. Still no hand
    /// has to be tried: every conclusion is drawn from the board as it is.
    Expert,
    /// A hand has to be tried in a cell and followed until it fails.
    Master,
}

impl Difficulty {
    /// Every tier, from the easiest to the hardest.
    pub const ALL: [Difficulty; 5] = [
        Difficulty::Easy,
        Difficulty::Medium,
        Difficulty::Hard,
        Difficulty::Expert,
        Difficulty::Master,
    ];

    /// The name of the tier: `easy`, `medium`, `hard`, `expert` or
    /// `master`.
    pub const fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "easy",
            Difficulty::Medium => "medium",
            Difficulty::Hard => "hard",
            Difficulty::Expert => "expert",
            Difficulty::Master => "master",
        }
    }
}

/// Writes the name of the tier, as [`Difficulty::name`] gives it.
impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.name())
    }
}

/// A technique of the logic solver: one way to conclude what cells hold.
///
/// Each of the two games has a ladder of its own, which lists its
/// techniques as the solver tries them, from the cheapest to the most
/// demanding: [`Technique::LADDER`] for two hands and
/// [`Technique::THREE_HAND_LADDER`] for three. [`Technique::Sign`] and the
/// two what-if techniques are on both. The techniques are declared, and
/// ordered, so that both ladders ascend: a technique that a game tries
/// later is the greater one.
///
/// A cell is *placed* when its hand is known and *empty* otherwise.
///
/// In the descriptions of the techniques up to
/// [`Technique::LineEnumeration`], A is one of the two hands and B is the
/// other one, and a line holds each hand `h` times, where `h` is half the
/// size of the board. Each of them looks at a single row or column.
/// [`Technique::Rectangle`], which only the two-hand game has as well, puts
/// four of them together.
///
/// The techniques from [`Technique::LastHand`] to
/// [`Technique::LongLineFit`] belong to the three-hand game, where knowing
/// that a cell does not hold a hand still leaves two. They read what each
/// empty cell cannot hold off an [`Exclusion`], which looks at the row, the
/// column and the signs of the cell and has a *reach*: the number of signs
/// that it looks through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Technique {
    /// Two neighbouring cells of a line hold A. The empty cells next to the
    /// two in the line hold B, because three A in a row are not allowed.
    Pair,
    /// Two cells of a line hold A and the one cell between them is empty.
    /// That cell holds B.
    Sandwich,
    /// One end of a sign is placed and the other end is empty. The empty
    /// end holds the same hand under `=` and the other hand under `x`.
    Sign,
    /// A line holds A `h` times already. Its empty cells hold B.
    QuotaFull,
    /// Both ends of an `=` are empty, and a cell next to them in their line
    /// holds A. Both ends hold B, or there would be three A in a row.
    EqualPairCapped,
    /// Both ends of an `=` are empty in a line that lacks a single A. Both
    /// ends hold B, because the two of them would need two A.
    EqualPairQuota,
    /// The `x` signs of a line with two empty ends are paired off without
    /// sharing a cell, and each pair holds exactly one A. When there is such
    /// a pair and the pairs and the placed A add up to `h`, every other
    /// empty cell of the line holds B.
    CrossPairCount,
    /// A line lacks a single A. An empty cell is *blocked* when A in it and
    /// B in every other empty cell of the line breaks a rule. Every blocked
    /// cell holds B, and if exactly one cell is not blocked, it holds A.
    LastOne,
    /// A line lacks exactly two A, and both ends of an `=` are empty. If
    /// the two A went into them, every other empty cell of the line would
    /// hold B, and that breaks a rule. Both ends hold B.
    LastPair,
    /// *Groups* of empty cells that share no cell hold A at least once
    /// each: the two ends of an `x`; two cells that make three in a row
    /// together with a placed B before them, behind them or between them; and
    /// three cells in a row. When the groups and the placed A add up to `h`,
    /// every other empty cell of the line holds B. At least one group is not
    /// the two ends of an `x`: such pairs alone are counted by
    /// [`Technique::CrossPairCount`].
    GroupCount,
    /// An `=` with two empty ends whose two neighbours in the line are empty
    /// as well spans a block of four cells that hold two A and two B. When
    /// the blocks, the `x` pairs of [`Technique::CrossPairCount`] and the
    /// placed A add up to `h`, every other empty cell of the line holds B.
    BalancedBlock,
    /// The ways to complete a line are few enough to list, and some empty
    /// cell holds the same hand in all of them.
    LineEnumeration,
    /// Two hands: four empty cells are the corners of a rectangle, and each
    /// of three of its sides has a [`Link`], which says whether its two
    /// cells hold the same hand or different hands. That settles the fourth
    /// side, which lies in the line of the step, and rules out a way to
    /// complete this line. The ways that are left are few enough to list, and
    /// some empty cell holds the same hand in all of them.
    Rectangle,
    /// Three hands: an empty cell cannot hold two of the hands, each for a
    /// reason that the placed cells of its lines or a placed neighbour show
    /// (reach 0). It holds the third.
    LastHand,
    /// Three hands: a line needs a hand as many times more as it has empty
    /// cells that can still hold it, and what keeps the hand out of the
    /// other empty cells has reach 0. All of the former hold the hand.
    LastPlace,
    /// Like [`Technique::LastHand`], with a look through one sign at an
    /// empty neighbour (reach 1) for at least one of the two hands.
    LinkedLastHand,
    /// Like [`Technique::LastPlace`], with a look through one sign at an
    /// empty neighbour (reach 1) for at least one of the cells.
    LinkedLastPlace,
    /// Like [`Technique::LastHand`], with a look through a path of two or
    /// more signs for at least one of the two hands.
    ChainedLastHand,
    /// Like [`Technique::LastPlace`], with a look through a path of two or
    /// more signs for at least one of the cells.
    ChainedLastPlace,
    /// Three hands: the empty cells of a line that signs tie together have
    /// three states at most. A state in which they hold a hand more often
    /// than the line can still take beside the least that the other empty
    /// cells hold, or less often than it still needs beside the most that
    /// they hold, is impossible.
    LineCount,
    /// Three hands: like [`Technique::LineCount`], but with every way to
    /// put the missing hands of one kind into the line written down, which
    /// also have to leave no three of them in a row.
    HandFit,
    /// Three hands: the ways to complete a line are few enough to list. A
    /// cell that holds the same hand in all of them holds it, and a hand
    /// that a cell has in none of them is ruled out there.
    LineFit,
    /// Like [`Technique::LineFit`], for a line that can be completed in more
    /// ways than that technique lists, with a longer list.
    LongLineFit,
    /// Assuming a hand in an empty cell forces a short chain of deductions
    /// that ends in a contradiction. The cell does not hold the hand: with
    /// two hands it holds the other one.
    WhatIfShort,
    /// Like [`Technique::WhatIfShort`], with a longer chain. The solver
    /// follows a chain up to a limit; a hint for a board on which the
    /// solver finds nothing shows a step of this technique with a chain of
    /// any length.
    WhatIfLong,
}

impl Technique {
    /// Every technique of either game, in the order of the type.
    pub const ALL: [Technique; 25] = {
        let mut all = [Technique::Pair; 25];
        let mut index = 0;
        while index < TIERS.len() {
            all[index] = TIERS[index].0;
            index += 1;
        }
        all
    };

    /// The ladder of the two-hand game: its techniques in the order in
    /// which the solver tries them, the cheapest first.
    pub const LADDER: [Technique; 15] = [
        Technique::Pair,
        Technique::Sandwich,
        Technique::Sign,
        Technique::QuotaFull,
        Technique::EqualPairCapped,
        Technique::EqualPairQuota,
        Technique::CrossPairCount,
        Technique::LastOne,
        Technique::LastPair,
        Technique::GroupCount,
        Technique::BalancedBlock,
        Technique::LineEnumeration,
        Technique::Rectangle,
        Technique::WhatIfShort,
        Technique::WhatIfLong,
    ];

    /// The ladder of the three-hand game: its techniques in the order in
    /// which the solver tries them, the cheapest first.
    pub const THREE_HAND_LADDER: [Technique; 13] = [
        Technique::Sign,
        Technique::LastHand,
        Technique::LastPlace,
        Technique::LinkedLastHand,
        Technique::LinkedLastPlace,
        Technique::ChainedLastHand,
        Technique::ChainedLastPlace,
        Technique::LineCount,
        Technique::HandFit,
        Technique::LineFit,
        Technique::LongLineFit,
        Technique::WhatIfShort,
        Technique::WhatIfLong,
    ];

    /// The name of the technique in kebab case, such as `quota-full`. It
    /// identifies the technique in every data format.
    pub const fn name(self) -> &'static str {
        match self {
            Technique::Pair => "pair",
            Technique::Sandwich => "sandwich",
            Technique::Sign => "sign",
            Technique::QuotaFull => "quota-full",
            Technique::EqualPairCapped => "equal-pair-capped",
            Technique::EqualPairQuota => "equal-pair-quota",
            Technique::CrossPairCount => "cross-pair-count",
            Technique::LastOne => "last-one",
            Technique::LastPair => "last-pair",
            Technique::GroupCount => "group-count",
            Technique::BalancedBlock => "balanced-block",
            Technique::LineEnumeration => "line-enumeration",
            Technique::Rectangle => "rectangle",
            Technique::LastHand => "last-hand",
            Technique::LastPlace => "last-place",
            Technique::LinkedLastHand => "linked-last-hand",
            Technique::LinkedLastPlace => "linked-last-place",
            Technique::ChainedLastHand => "chained-last-hand",
            Technique::ChainedLastPlace => "chained-last-place",
            Technique::LineCount => "line-count",
            Technique::HandFit => "hand-fit",
            Technique::LineFit => "line-fit",
            Technique::LongLineFit => "long-line-fit",
            Technique::WhatIfShort => "what-if-short",
            Technique::WhatIfLong => "what-if-long",
        }
    }

    /// The tier of the technique. A puzzle is as hard as the hardest
    /// technique that its solution needs.
    pub const fn difficulty(self) -> Difficulty {
        TIERS[self as usize].1
    }

    /// Whether a what-if follows the technique: whether the deductions of
    /// its chain can be of this technique. In the two-hand game a what-if
    /// follows the techniques of the ladder up to [`Technique::LastPair`];
    /// it never lists the completions of a line, counts groups or blocks,
    /// looks for a rectangle or makes another assumption. In the three-hand
    /// game it follows those up to [`Technique::LinkedLastPlace`]; it never
    /// looks through more than one sign, reasons about the units of a line,
    /// lists its completions or makes another assumption.
    /// [`Technique::Sign`], which is on both ladders, is followed in both
    /// games.
    pub fn is_followed(self) -> bool {
        techniques::IN_CHAIN.contains(&self) || three::techniques::IN_CHAIN.contains(&self)
    }
}

/// Writes the name of the technique, as [`Technique::name`] gives it.
impl fmt::Display for Technique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.name())
    }
}

/// One thing that a step does to the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// The cell holds the hand.
    Place {
        /// The cell that is filled.
        cell: Cell,
        /// The hand that goes into the cell.
        hand: Hand,
    },
    /// The cell does not hold the hand. Only the three-hand game, where a
    /// cell has more than one other hand left, has such steps.
    Eliminate {
        /// The cell that loses a candidate.
        cell: Cell,
        /// The hand that the cell cannot hold.
        hand: Hand,
    },
}

impl Action {
    /// The cell that the action is about.
    pub const fn cell(self) -> Cell {
        match self {
            Action::Place { cell, .. } | Action::Eliminate { cell, .. } => cell,
        }
    }

    /// The hand that the action puts into its cell or rules out there.
    pub const fn hand(self) -> Hand {
        match self {
            Action::Place { hand, .. } | Action::Eliminate { hand, .. } => hand,
        }
    }
}

/// One step of a solution: what a technique concludes, and from what.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Step {
    /// The technique that found the step.
    pub technique: Technique,
    /// What the step does. There is at least one action, and none of them
    /// states what the board already shows. The actions of a step that
    /// looks at one line are in the order of their positions in the line,
    /// and two hands that one cell loses are in the order of the hands.
    pub actions: Vec<Action>,
    /// Why the actions are right.
    pub reason: Reason,
}

/// Why the actions of a step are right.
///
/// A reason is a certificate: together with the board that the step was
/// found on, its fields are enough to check that the actions follow. In the
/// descriptions, A is the hand of the field `hand` and B is the other hand
/// of the two-hand game; a cell is *placed* when its hand is known and
/// *empty* otherwise. Inside the chain of a [`Reason::WhatIf`], the assumed
/// cell and the cells that earlier links of the chain filled count as
/// placed.
///
/// [`Reason::Rectangle`] belongs to the two-hand game, and the reasons from
/// [`Reason::LastHand`] to [`Reason::LineFit`] to the three-hand game.
/// [`Reason::LastHand`] and [`Reason::LastPlace`] serve three techniques
/// each, which differ only in how far the [`Exclusion`]s of the reason
/// reach: 0 for the technique with the name of the reason, 1 at most and at
/// least once for its `linked-` form, and 2 or more at least once for its
/// `chained-` form. [`Reason::LineFit`] serves two, which
/// differ only in the number of completions that the reason lists: a
/// [`LogicConfig`](crate::logic::LogicConfig) says how many a step of
/// [`Technique::LineFit`] has at most, and one with more of them is a step
/// of [`Technique::LongLineFit`].
///
/// Lists of cells are in the order of their positions in the line, and lists
/// of edges, of capped pairs and of triples in the order of their first
/// cells.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Reason {
    /// Two neighbouring placed cells hold A. The actions put B into every
    /// empty cell next to the two in the line.
    Pair {
        /// The line of the cells.
        line: Line,
        /// The two cells that hold A.
        cells: [Cell; 2],
        /// The hand A.
        hand: Hand,
    },
    /// Two placed cells hold A, with exactly one cell between them, which
    /// is empty. The action puts B into it.
    Sandwich {
        /// The line of the cells.
        line: Line,
        /// The two cells that hold A.
        cells: [Cell; 2],
        /// The hand A.
        hand: Hand,
    },
    /// One end of a signed edge is placed. The action fills the other end.
    Sign {
        /// The edge that carries the sign.
        edge: Edge,
        /// The sign on the edge.
        sign: Sign,
        /// The placed end of the edge.
        from: Cell,
        /// The hand in `from`.
        hand: Hand,
    },
    /// The line holds as many A as it may. The actions put B into every
    /// empty cell of the line.
    QuotaFull {
        /// The line that is full of A.
        line: Line,
        /// The hand A.
        hand: Hand,
        /// The cells of the line that hold A.
        cells: Vec<Cell>,
    },
    /// Both ends of an `=` are empty and a placed cell next to them in the
    /// line holds A. The actions put B into both ends, since two more A
    /// would make three in a row.
    EqualPairCapped {
        /// The line of the cells.
        line: Line,
        /// The edge with the `=`.
        edge: Edge,
        /// The placed neighbour of the two ends that holds A.
        cap: Cell,
        /// The hand A.
        hand: Hand,
    },
    /// The line has room for one more A only, and both ends of an `=` are
    /// empty. The actions put B into both ends, since they would need two
    /// A.
    EqualPairQuota {
        /// The line of the cells.
        line: Line,
        /// The edge with the `=`.
        edge: Edge,
        /// The hand A.
        hand: Hand,
        /// The cells of the line that hold A.
        cells: Vec<Cell>,
    },
    /// Every edge in `pairs` carries an `x` and has two empty ends, no two
    /// of them share a cell, and each holds exactly one A. Together with
    /// the placed A in `cells` they use up the A of the line. The actions
    /// put B into every other empty cell of the line.
    CrossPairCount {
        /// The line of the cells.
        line: Line,
        /// The edges with an `x` that hold one A each. There is at least
        /// one: without a pair the reason would be a
        /// [`Reason::QuotaFull`].
        pairs: Vec<Edge>,
        /// The hand A.
        hand: Hand,
        /// The cells of the line that hold A.
        cells: Vec<Cell>,
    },
    /// The line lacks exactly one A. `blocked` lists the empty cells that
    /// cannot take it, and `free` the other empty cells. The actions put B
    /// into every blocked cell and A into the free cell, if there is only
    /// one.
    LastOne {
        /// The line that lacks one A.
        line: Line,
        /// The hand A.
        hand: Hand,
        /// The cells of the line that hold A.
        cells: Vec<Cell>,
        /// The empty cells that cannot hold A, each with what would break.
        blocked: Vec<Blocked>,
        /// The empty cells that are not blocked.
        free: Vec<Cell>,
    },
    /// The line lacks exactly two A, and `edge` carries an `=` between two
    /// empty cells. With A in both of them, every other empty cell of the
    /// line would hold B, and the line would break a rule, which `witness`
    /// names. The actions put B into both ends.
    LastPair {
        /// The line that lacks two A.
        line: Line,
        /// The edge with the `=`.
        edge: Edge,
        /// The hand A.
        hand: Hand,
        /// The cells of the line that hold A.
        cells: Vec<Cell>,
        /// What breaks when both ends hold A and every other empty cell of
        /// the line holds B: the first flaw of that line, where three equal
        /// hands in a row come before a broken sign and each kind is in the
        /// order of the positions.
        witness: Witness,
    },
    /// The groups in `pairs`, `capped` and `triples` are made of empty
    /// cells of the line, share no cell and hold A at least once each.
    /// Together with the placed A in `cells` they use up the A of the line,
    /// so every group holds A exactly once. The actions put B into every
    /// empty cell outside the groups.
    GroupCount {
        /// The line of the cells.
        line: Line,
        /// The hand A.
        hand: Hand,
        /// The cells of the line that hold A.
        cells: Vec<Cell>,
        /// The edges with an `x` and two empty ends, which hold one A each.
        pairs: Vec<Edge>,
        /// The pairs of empty cells that make three in a row together with
        /// a placed B, in the order of their first cells. Both of them B would
        /// be three B in a row.
        capped: Vec<CappedPair>,
        /// The runs of three empty cells, which cannot all hold B. With
        /// `capped`, the list has at least one entry.
        triples: Vec<[Cell; 3]>,
    },
    /// Every edge in `blocks` carries an `=`, has two empty ends and lies
    /// between two more empty cells of the line: the four cells hold two A
    /// and two B. The edges in `pairs` are those of
    /// [`Reason::CrossPairCount`]. Together with the placed A in `cells`,
    /// the blocks and the pairs use up the A of the line. The actions put B
    /// into every empty cell outside the blocks and the pairs.
    BalancedBlock {
        /// The line of the cells.
        line: Line,
        /// The edges with an `=` in the middle of four empty cells.
        blocks: Vec<Edge>,
        /// The edges with an `x` that hold one A each.
        pairs: Vec<Edge>,
        /// The hand A.
        hand: Hand,
        /// The cells of the line that hold A.
        cells: Vec<Cell>,
    },
    /// `completions` lists every way to fill the line that keeps its placed
    /// cells, the quota, the ban on three equal hands in a row and the
    /// signs inside the line. The actions fill every empty cell that holds
    /// the same hand in all of them.
    LineEnumeration {
        /// The line that is completed.
        line: Line,
        /// The number of completions.
        total: u16,
        /// The completions in lexicographic order, rock before paper. Each
        /// lists the hands of the line in the order of their positions.
        completions: Vec<Vec<Hand>>,
    },
    /// Two empty cells of the line hold the same hand or different hands,
    /// because of what three other lines say.
    ///
    /// `cells` are the two, u and v. Another line that is parallel to `line`
    /// crosses the line that goes through u at the cell a, and the one that
    /// goes through v at the cell b; a and b are empty as well. The way from
    /// u to v over a and b has three `sides`, and each of them has a
    /// [`Link`], which gives the relation of its two cells. u and v hold the
    /// same hand when none or two of the three sides are
    /// [`Relation::Differ`], and different hands when one or all three are.
    ///
    /// `completions` lists every way to fill the line, as a
    /// [`Reason::LineEnumeration`] describes them, in which u and v are in
    /// `relation`. The line has more ways to fill it than these: the relation
    /// of u and v rules the others out. The actions fill every empty cell that
    /// holds the same hand in all of them, and there is at least one.
    Rectangle {
        /// The line that is completed.
        line: Line,
        /// The cells u and v, in the order of their positions in the line.
        cells: [Cell; 2],
        /// Whether u and v hold the same hand or different hands.
        relation: Relation,
        /// The sides of the rectangle in the order of the way from u to v:
        /// u and a, a and b, b and v.
        sides: [Side; 3],
        /// The number of completions in which u and v are in `relation`.
        total: u16,
        /// These completions in lexicographic order, rock before paper. Each
        /// lists the hands of the line in the order of their positions.
        completions: Vec<Vec<Hand>>,
    },
    /// The empty `cell` cannot hold either of the two hands other than
    /// `hand`. The action puts `hand` into it.
    LastHand {
        /// The cell that is left with one hand.
        cell: Cell,
        /// The hand that is left.
        hand: Hand,
        /// The two other hands, the lower one first, each with what rules
        /// it out in the cell.
        excluded: [Excluded; 2],
    },
    /// The line needs `hand` as many times more as it has empty cells that
    /// `blocked` does not list. The actions put the hand into each of
    /// these.
    LastPlace {
        /// The line that still needs the hand.
        line: Line,
        /// The hand that it needs.
        hand: Hand,
        /// The cells of the line that hold the hand.
        cells: Vec<Cell>,
        /// The empty cells of the line that cannot hold the hand, each
        /// with what rules it out there.
        blocked: Vec<Excluded>,
    },
    /// The line needs `hand` exactly `need` times more. A state of a unit is
    /// [refuted](UnitStatus::Refuted) when it holds the hand too often
    /// beside the least that the other units hold, or not often enough
    /// beside the most that they hold: its `count` and the smallest counts
    /// of the other units come to more than `need`, or its `count` and
    /// their largest counts to less. The smallest and the largest count of
    /// a unit are taken over its states that are not dead.
    ///
    /// The actions go through the units with a refuted state. A unit that
    /// is left with one state that is neither dead nor refuted takes the
    /// hands of that state. A unit that is left with two loses, in each of
    /// its cells, the hand of its refuted state.
    LineCount {
        /// The line that still needs the hand.
        line: Line,
        /// The hand that it needs.
        hand: Hand,
        /// How many times more the line needs the hand.
        need: u8,
        /// The cells of the line that hold the hand.
        cells: Vec<Cell>,
        /// All units of the line, in the order of their positions.
        units: Vec<Unit>,
    },
    /// The line needs `hand` exactly `need` times more, and `fits` lists
    /// every way to choose the cells for it: `need` empty cells of the line
    /// that are, inside every unit, the cells with the hand under one of
    /// its states that are not dead, and that make no three in a row with
    /// each other and the placed `cells`. A state of a unit is
    /// [refuted](UnitStatus::Refuted) when no fit agrees with it inside the
    /// unit. The actions follow as for [`Reason::LineCount`].
    HandFit {
        /// The line that still needs the hand.
        line: Line,
        /// The hand that it needs.
        hand: Hand,
        /// How many times more the line needs the hand.
        need: u8,
        /// The cells of the line that hold the hand.
        cells: Vec<Cell>,
        /// All units of the line, in the order of their positions.
        units: Vec<Unit>,
        /// The ways to choose the cells, in the lexicographic order of the
        /// lists of their positions.
        fits: Vec<Vec<Cell>>,
    },
    /// `completions` lists every way to fill the line that keeps its placed
    /// cells, gives no empty cell a hand that `excluded` lists for it, and
    /// keeps the quota, the ban on three equal hands in a row and the signs
    /// inside the line. The actions go through the empty cells: one that
    /// holds the same hand in all completions takes it, and any other loses
    /// every hand that it holds in none of them and that `excluded` does
    /// not list.
    LineFit {
        /// The line that is completed.
        line: Line,
        /// The number of completions.
        total: u16,
        /// The completions in lexicographic order, rock before paper before
        /// scissors. Each lists the hands of the line in the order of their
        /// positions.
        completions: Vec<Vec<Hand>>,
        /// Every hand that is excluded in an empty cell of the line, by the
        /// position of the cell and then by the hand.
        excluded: Vec<Excluded>,
    },
    /// The hand `assumed` in `cell` forces the moves of `chain`, which end
    /// in `contradiction`. The action puts the other hand into `cell` in the
    /// two-hand game, and rules `assumed` out there in the three-hand game.
    WhatIf {
        /// The cell that the assumption is about.
        cell: Cell,
        /// The hand that the cell cannot hold.
        assumed: Hand,
        /// The forced moves that lead to the contradiction: one for every
        /// cell that the chain fills, or two for the cell of a
        /// [`Contradiction::Conflict`]. They are sorted by their rounds,
        /// within a round by the order in which the solver finds the
        /// deductions that give them, and the moves of one deduction by
        /// their positions in its line. The length of the what-if is its
        /// [`chain_length`], which counts deductions and not moves.
        ///
        /// In the three-hand game the chain is empty when the assumed hand
        /// alone leaves a cell without a hand or a hand without a place.
        chain: Vec<Implication>,
        /// What goes wrong at the end of the chain.
        contradiction: Contradiction,
    },
}

/// What two empty cells of the two-hand game have to do with each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Relation {
    /// The two cells hold the same hand.
    Same,
    /// The two cells hold different hands.
    Differ,
}

impl Relation {
    /// The name of the relation: `same` or `differ`.
    pub const fn name(self) -> &'static str {
        match self {
            Relation::Same => "same",
            Relation::Differ => "differ",
        }
    }
}

/// Writes the name of the relation, as [`Relation::name`] gives it.
impl fmt::Display for Relation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.name())
    }
}

/// One of the three sides of a [`Reason::Rectangle`] that show what the
/// fourth one is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Side {
    /// The two cells of the side in the order of the way from u to v, so the
    /// second cell of a side is the first cell of the next one. Both are
    /// empty, and they share a line.
    pub cells: [Cell; 2],
    /// Whether the two cells hold the same hand or different hands: what
    /// `why` says.
    pub relation: Relation,
    /// Why the two cells are in this relation.
    pub why: Link,
}

/// Why two empty cells that share a line hold the same hand or different
/// hands: a certificate that a reader can check on the board.
///
/// Two cells can be linked in more than one way. The solver tries the kinds
/// in the order in which they are declared here and gives the first one that
/// joins the two cells.
///
/// In the descriptions, "the line" is the one that the two cells share, and
/// it holds each hand `h` times, where `h` is half the size of the board.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Link {
    /// The two cells are neighbours, and the edge between them carries a
    /// sign. `=` gives [`Relation::Same`] and `x` gives
    /// [`Relation::Differ`].
    Sign {
        /// The edge between the two cells.
        edge: Edge,
    },
    /// Two empty neighbours of the line are joined by an `=`. One of the two
    /// cells is an end of this pair, and the other one is the cell of the
    /// line next to the pair. With the same hand in both, the three would be
    /// three in a row: [`Relation::Differ`].
    EqualPair {
        /// The edge with the `=`. Of two such pairs, the solver gives the one
        /// that comes first in the line.
        edge: Edge,
    },
    /// The two cells are the only empty cells of the line outside the pairs
    /// that a [`Reason::CrossPairCount`] counts, and beside these pairs the
    /// line lacks each hand once. Every pair takes one of each hand, and so do
    /// the two cells: [`Relation::Differ`].
    Count {
        /// The line of the two cells.
        line: Line,
        /// The pairs: edges with an `x` and two empty ends, chosen from the
        /// start of the line, each as soon as it shares no cell with the one
        /// before it. They are in the order of their first cells. Without a
        /// pair, the two cells are the last two empty cells of the line.
        pairs: Vec<Edge>,
    },
    /// The ways to fill the line, as a [`Reason::LineEnumeration`] describes
    /// them, are few enough to list. The two cells hold the same hand in all
    /// of them, [`Relation::Same`], or different hands in all of them,
    /// [`Relation::Differ`].
    List {
        /// The line of the two cells.
        line: Line,
        /// The number of completions of the line.
        total: u16,
        /// The completions in lexicographic order, rock before paper. Each
        /// lists the hands of the line in the order of their positions.
        completions: Vec<Vec<Hand>>,
    },
}

/// A hand that an empty cell cannot hold, with the certificate for it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Excluded {
    /// The empty cell.
    pub cell: Cell,
    /// The hand that the cell cannot hold.
    pub hand: Hand,
    /// What rules the hand out.
    pub why: Exclusion,
}

/// Why an empty cell of the three-hand game cannot hold a hand: a
/// certificate that a reader can check on the board.
///
/// In the descriptions, "the cell" and "the hand" are those of the
/// [`Excluded`] or, inside an [`Exclusion::Linked`], its `via` and its
/// `hand`. A line holds each hand `q` times, where `q` is a third of the
/// size of the board. Lists of cells are in the order of their positions in
/// their line.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Exclusion {
    /// An earlier step ruled the hand out in the cell: a mark, as
    /// [`Marks`](crate::logic::Marks) holds them.
    Noted,
    /// A line of the cell holds the hand `q` times already.
    Quota {
        /// The row or the column of the cell.
        line: Line,
        /// The cells of the line that hold the hand.
        cells: Vec<Cell>,
    },
    /// Two placed cells hold the hand and lie next to the cell in one of
    /// its lines so that the three would be three in a row.
    Triple {
        /// The two cells.
        cells: [Cell; 2],
    },
    /// The sign `differ` joins the cell to a placed cell with the hand.
    Differ {
        /// The edge with the sign.
        edge: Edge,
    },
    /// An `=` joins the cell to an empty cell, so both would hold the hand,
    /// but their line needs it only once more.
    PairQuota {
        /// The edge with the `=`.
        edge: Edge,
        /// The line of the edge.
        line: Line,
        /// The cells of the line that hold the hand.
        cells: Vec<Cell>,
    },
    /// An `=` joins the cell to an empty cell, so both would hold the hand
    /// and make three in a row with the cell next to the two.
    PairCapped {
        /// The edge with the `=`.
        edge: Edge,
        /// The placed cell before or behind the pair in the line of the
        /// edge. It holds the hand.
        cap: Cell,
    },
    /// A sign that ties two cells together, `=` or one that names the
    /// winner, joins the cell to an empty cell. With the hand in the cell,
    /// that one would have to hold a hand that it cannot hold.
    Linked {
        /// The edge with the sign.
        edge: Edge,
        /// The empty cell at the other end of the edge.
        via: Cell,
        /// The hand that `via` would have to hold.
        hand: Hand,
        /// What rules that hand out in `via`.
        why: Box<Exclusion>,
    },
}

impl Exclusion {
    /// The number of signs that the certificate looks through: 0 when the
    /// placed cells or an earlier step say that the cell cannot hold the
    /// hand, 1 when they say so of the pair that an `=` makes of the cell
    /// and its neighbour, and one more than the certificate that it rests
    /// on for an [`Exclusion::Linked`].
    pub fn reach(&self) -> usize {
        match self {
            Exclusion::Noted
            | Exclusion::Quota { .. }
            | Exclusion::Triple { .. }
            | Exclusion::Differ { .. } => 0,
            Exclusion::PairQuota { .. } | Exclusion::PairCapped { .. } => 1,
            Exclusion::Linked { why, .. } => 1 + why.reach(),
        }
    }
}

/// Empty cells of a line that signs tie together, in a [`Reason::LineCount`]
/// or a [`Reason::HandFit`].
///
/// A unit is a run of consecutive empty cells, as long as possible, in which
/// every two neighbours are joined by an `=` or by a sign that names the
/// winner. The hand of one of them fixes all others, so a unit has three
/// *states*, one for each hand in its first cell. Every empty cell of a line
/// belongs to one unit, and an empty cell without such a sign to an empty
/// neighbour is a unit of its own.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unit {
    /// The cells of the unit.
    pub cells: Vec<Cell>,
    /// The states of the unit: the first has rock in the first cell, the
    /// second paper and the third scissors.
    pub states: [UnitState; 3],
}

/// One of the three ways to fill a [`Unit`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnitState {
    /// The hands of the cells of the unit, in the order of the cells.
    pub hands: Vec<Hand>,
    /// How many of the cells hold the hand of the reason.
    pub count: u8,
    /// Whether the unit can be in this state.
    pub status: UnitStatus,
}

/// Whether a [`Unit`] can be in one of its states.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UnitStatus {
    /// The state is possible as far as the step shows.
    Kept,
    /// The step shows that the state is impossible.
    Refuted,
    /// The state was impossible before the step: it puts a hand into a cell
    /// that cannot hold it. The entry is the first such cell of the unit,
    /// with that hand and what rules it out.
    Dead(Excluded),
}

/// An empty cell that cannot take the missing hand of a line, in a
/// [`Reason::LastOne`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Blocked {
    /// The cell that cannot hold A.
    pub cell: Cell,
    /// What breaks when the cell holds A and every other empty cell of the
    /// line holds B.
    pub witness: Witness,
}

/// Two empty cells in a line and the placed cell that makes three in a row
/// with them, which keeps them from both holding its hand, in a
/// [`Reason::GroupCount`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CappedPair {
    /// The two empty cells, in the order of their positions: neighbours, or
    /// the two cells on both sides of the cap.
    pub cells: [Cell; 2],
    /// The placed cell before the two in the line, behind them or between them.
    /// It holds B.
    pub cap: Cell,
}

/// What breaks in a line that is completed in a certain way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Witness {
    /// Three neighbouring cells hold the same hand.
    Triple {
        /// The three cells.
        cells: [Cell; 3],
        /// The hand in the three cells.
        hand: Hand,
    },
    /// The two ends of a signed edge break the sign.
    Sign {
        /// The edge whose sign is broken.
        edge: Edge,
    },
}

/// One forced move of the chain of a [`Reason::WhatIf`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Implication {
    /// The round of the propagation in which the move is found, starting
    /// at 1. A move relies on the assumption and on moves of earlier rounds
    /// only.
    pub round: u16,
    /// The move.
    pub action: Action,
    /// Why the move is forced: what the deduction that gives the move
    /// found, which is the same for every move of that deduction. The
    /// chain takes one deduction for as many of its cells as it can, so
    /// this need not be the cheapest technique that fills the cell. It is
    /// never a [`Reason::WhatIf`].
    pub reason: Reason,
}

/// The deductions of the chain of a [`Reason::WhatIf`]: each is one look at
/// one line by one technique, with every move that the chain takes from it.
///
/// A deduction is a run of consecutive moves of the chain with the same
/// round and the same reason. The length of a what-if is their number, with
/// one more for some contradictions of the three-hand game; see
/// [`chain_length`].
///
/// # Examples
///
/// ```
/// use guchopa_solver::logic::{LogicSolver, Reason, deductions};
///
/// let puzzle: guchopa_core::Puzzle = "
///     +-------------+
///     | . . . R . . |
///     |   = =       |
///     | P . . P . . |
///     |             |
///     | . . . . . . |
///     |             |
///     | . . . . . . |
///     |             |
///     | . . . . . . |
///     |             |
///     | . . . . . . |
///     +-------------+"
///     .parse()?;
/// let step = LogicSolver::default()
///     .next_step(&puzzle, puzzle.givens())?
///     .expect("a paper in the fifth cell of the second row fails");
/// let Reason::WhatIf { chain, .. } = &step.reason else {
///     panic!("the puzzle starts with a what-if");
/// };
/// // The second row is full of paper then, which makes its second and
/// // third cell rock in one deduction. Each of the two signs passes a
/// // rock on to the first row, where three rocks meet.
/// assert_eq!(chain.len(), 4);
/// assert_eq!(deductions(chain).count(), 3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn deductions(chain: &[Implication]) -> impl Iterator<Item = &[Implication]> {
    chain.chunk_by(|a, b| a.round == b.round && a.reason == b.reason)
}

/// The length of a [`Reason::WhatIf`] with this chain and this
/// contradiction, which the limits of a
/// [`LogicConfig`](crate::logic::LogicConfig) are about and which decides
/// between [`Technique::WhatIfShort`] and [`Technique::WhatIfLong`].
///
/// It is the number of [`deductions`] of the chain. A
/// [`Contradiction::NoHand`] and a [`Contradiction::NoPlace`] count as one
/// more: they do not stand on the board like two hands for one cell or a
/// broken rule, so a reader still has to see that nothing is left. They
/// exist in the three-hand game only.
pub fn chain_length(chain: &[Implication], contradiction: &Contradiction) -> usize {
    let last = match contradiction {
        Contradiction::Conflict { .. } | Contradiction::Rule { .. } => 0,
        Contradiction::NoHand { .. } | Contradiction::NoPlace { .. } => 1,
    };
    deductions(chain).count() + last
}

/// The dead end of the chain of a [`Reason::WhatIf`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Contradiction {
    /// Two moves of the last round of the chain put different hands into
    /// the same cell.
    Conflict {
        /// The cell that would need two hands.
        cell: Cell,
    },
    /// The placed cells break a rule.
    Rule {
        /// The broken rule.
        violation: Violation,
    },
    /// An empty cell of the three-hand game cannot hold any of the three
    /// hands. The certificates look through one sign at most.
    NoHand {
        /// The cell that has no hand left.
        cell: Cell,
        /// Rock, paper and scissors, in this order, each with what rules it
        /// out in the cell.
        excluded: [Excluded; 3],
    },
    /// A line of the three-hand game cannot take a hand as often as it has
    /// to: the cells that hold it and the empty cells that `blocked` does
    /// not list are fewer than the line needs in all. The certificates look
    /// through one sign at most.
    NoPlace {
        /// The line that would stay short of the hand.
        line: Line,
        /// The hand.
        hand: Hand,
        /// The cells of the line that hold the hand.
        cells: Vec<Cell>,
        /// The empty cells of the line that cannot hold the hand, each
        /// with what rules it out there.
        blocked: Vec<Excluded>,
    },
}

#[cfg(test)]
mod tests {
    use guchopa_core::Dir;

    use super::*;

    #[test]
    fn the_tiers_are_ordered_and_named() {
        assert!(Difficulty::ALL.is_sorted_by(|a, b| a < b));
        let names: Vec<&str> = Difficulty::ALL.into_iter().map(Difficulty::name).collect();
        assert_eq!(names, ["easy", "medium", "hard", "expert", "master"]);
        for tier in Difficulty::ALL {
            assert_eq!(tier.to_string(), tier.name());
        }
        assert_eq!(format!("{:>8}|", Difficulty::Hard), "    hard|");
    }

    #[test]
    fn the_ladder_lists_every_technique_in_order() {
        let names: Vec<&str> = Technique::LADDER.into_iter().map(Technique::name).collect();
        assert_eq!(
            names,
            [
                "pair",
                "sandwich",
                "sign",
                "quota-full",
                "equal-pair-capped",
                "equal-pair-quota",
                "cross-pair-count",
                "last-one",
                "last-pair",
                "group-count",
                "balanced-block",
                "line-enumeration",
                "rectangle",
                "what-if-short",
                "what-if-long",
            ]
        );
        // The order of the ladder is the order of the type.
        assert!(Technique::LADDER.is_sorted_by(|a, b| a < b));
        for technique in Technique::LADDER {
            assert_eq!(technique.to_string(), technique.name());
        }
        assert_eq!(format!("{:<6}|", Technique::Pair), "pair  |");
    }

    #[test]
    fn a_contradiction_that_a_reader_has_to_see_counts_as_a_deduction() {
        let cell = Cell::new(0, 0);
        let implication = |round, col, hand| Implication {
            round,
            action: Action::Place {
                cell: Cell::new(0, col),
                hand,
            },
            reason: Reason::LastPlace {
                line: Line::Row(0),
                hand,
                cells: vec![],
                blocked: vec![],
            },
        };
        // The first two moves are one deduction, and the same reason in
        // another round is another one.
        let chain = [
            implication(1, 1, Hand::Rock),
            implication(1, 2, Hand::Rock),
            implication(1, 3, Hand::Paper),
            implication(2, 4, Hand::Paper),
        ];
        assert_eq!(deductions(&chain).count(), 3);
        let excluded = |hand| Excluded {
            cell,
            hand,
            why: Exclusion::Noted,
        };
        let conflict = Contradiction::Conflict { cell };
        let rule = Contradiction::Rule {
            violation: Violation::Sign {
                edge: Edge::new(cell, Dir::Right),
            },
        };
        let no_hand = Contradiction::NoHand {
            cell,
            excluded: Hand::ALL.map(excluded),
        };
        let no_place = Contradiction::NoPlace {
            line: Line::Row(0),
            hand: Hand::Rock,
            cells: vec![],
            blocked: vec![],
        };
        for (contradiction, more) in [(conflict, 0), (rule, 0), (no_hand, 1), (no_place, 1)] {
            assert_eq!(chain_length(&chain, &contradiction), 3 + more);
            assert_eq!(chain_length(&[], &contradiction), more);
        }
    }

    #[test]
    fn the_ladder_of_the_three_hand_game_has_names_and_tiers() {
        use Difficulty::{Easy, Expert, Hard, Master, Medium};
        let ladder = Technique::THREE_HAND_LADDER;
        let rungs = ladder.map(|technique| (technique.name(), technique.difficulty()));
        assert_eq!(
            rungs,
            [
                ("sign", Easy),
                ("last-hand", Easy),
                ("last-place", Easy),
                ("linked-last-hand", Medium),
                ("linked-last-place", Medium),
                ("chained-last-hand", Hard),
                ("chained-last-place", Hard),
                ("line-count", Hard),
                ("hand-fit", Hard),
                ("line-fit", Hard),
                ("long-line-fit", Expert),
                ("what-if-short", Master),
                ("what-if-long", Master),
            ]
        );
        assert!(ladder.is_sorted_by(|a, b| a < b));
        assert!(ladder.map(Technique::difficulty).is_sorted());
    }

    #[test]
    fn the_two_ladders_hold_every_technique() {
        assert!(Technique::ALL.is_sorted_by(|a, b| a < b));
        let on = |ladder: &[Technique], technique| ladder.contains(&technique);
        let shared = Technique::ALL.into_iter().filter(|&technique| {
            let two = on(&Technique::LADDER, technique);
            let three = on(&Technique::THREE_HAND_LADDER, technique);
            assert!(two || three, "{technique}");
            two && three
        });
        let shared: Vec<Technique> = shared.collect();
        assert_eq!(
            shared,
            [
                Technique::Sign,
                Technique::WhatIfShort,
                Technique::WhatIfLong
            ]
        );
        // No two techniques share a name.
        let mut names = Technique::ALL.map(Technique::name);
        names.sort_unstable();
        assert!(names.is_sorted_by(|a, b| a < b), "{names:?}");
    }

    #[test]
    fn the_reach_of_an_exclusion_counts_the_signs_on_its_way() {
        let cell = Cell::new(0, 0);
        let edge = Edge::new(cell, Dir::Right);
        let line = Line::Row(0);
        let direct = [
            Exclusion::Noted,
            Exclusion::Quota {
                line,
                cells: vec![cell; 2],
            },
            Exclusion::Triple { cells: [cell; 2] },
            Exclusion::Differ { edge },
        ];
        let pairs = [
            Exclusion::PairQuota {
                edge,
                line,
                cells: vec![cell],
            },
            Exclusion::PairCapped { edge, cap: cell },
        ];
        let linked = |why: &Exclusion| Exclusion::Linked {
            edge,
            via: cell,
            hand: Hand::Rock,
            why: Box::new(why.clone()),
        };
        for why in &direct {
            assert_eq!(why.reach(), 0, "{why:?}");
            assert_eq!(linked(why).reach(), 1, "{why:?}");
        }
        for why in &pairs {
            assert_eq!(why.reach(), 1, "{why:?}");
            assert_eq!(linked(&linked(why)).reach(), 3, "{why:?}");
        }
    }

    #[test]
    fn every_technique_has_its_tier() {
        use Difficulty::{Easy, Expert, Hard, Master, Medium};
        let tiers = Technique::LADDER.map(Technique::difficulty);
        assert_eq!(
            tiers,
            [
                Easy, Easy, Easy, Easy, Medium, Medium, Medium, Medium, Medium, Hard, Hard, Hard,
                Expert, Master, Master
            ]
        );
        // A technique further up the ladder is never easier.
        assert!(tiers.is_sorted());
        // Every tier has a technique.
        for tier in Difficulty::ALL {
            assert!(tiers.contains(&tier), "{tier}");
        }
    }

    #[test]
    fn a_what_if_follows_the_techniques_of_the_two_lowest_tiers() {
        let followed = |ladder: &[Technique]| -> Vec<Technique> {
            let followed = ladder.iter().filter(|technique| technique.is_followed());
            followed.copied().collect()
        };
        assert_eq!(followed(&Technique::LADDER), Technique::LADDER[..9]);
        assert_eq!(
            followed(&Technique::THREE_HAND_LADDER),
            Technique::THREE_HAND_LADDER[..5]
        );
        assert_eq!(Technique::LADDER[..9], *techniques::IN_CHAIN);
        assert_eq!(
            Technique::THREE_HAND_LADDER[..5],
            three::techniques::IN_CHAIN
        );
        for technique in Technique::ALL {
            let low = technique.difficulty() <= Difficulty::Medium;
            assert_eq!(technique.is_followed(), low, "{technique}");
        }
    }

    #[test]
    fn an_action_names_its_cell_and_its_hand() {
        let cell = Cell::new(2, 5);
        let place = Action::Place {
            cell,
            hand: Hand::Paper,
        };
        let eliminate = Action::Eliminate {
            cell,
            hand: Hand::Scissors,
        };
        assert_eq!((place.cell(), place.hand()), (cell, Hand::Paper));
        assert_eq!((eliminate.cell(), eliminate.hand()), (cell, Hand::Scissors));
        assert_ne!(
            place,
            Action::Eliminate {
                cell,
                hand: Hand::Paper
            }
        );
    }
}
