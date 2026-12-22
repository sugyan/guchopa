//! Steps: what the logic solver concludes, by which technique and why.

use std::fmt;

use guchopa_core::{Cell, Edge, Hand, Line, Sign, Violation};

use super::techniques::IN_CHAIN;

/// Every technique with its tier, in the order in which the solver tries
/// them: the ladder.
///
/// The tiers and the three limits below are the constants that a calibration
/// of the difficulty sets. They are defined here and nowhere else.
const TIERS: [(Technique, Difficulty); 14] = [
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
    (Technique::WhatIfShort, Difficulty::Expert),
    (Technique::WhatIfLong, Difficulty::Master),
];

/// The longest chain of a step of [`Technique::WhatIfShort`], in
/// [`deductions`], unless a configuration says otherwise.
pub(crate) const SHORT_CHAIN: u8 = 4;

/// The longest chain of a step of [`Technique::WhatIfLong`], in
/// [`deductions`], unless a configuration says otherwise.
pub(crate) const LONG_CHAIN: u8 = 12;

/// The largest number of completions of a line that
/// [`Technique::LineEnumeration`] lists, unless a configuration says
/// otherwise.
pub(crate) const MAX_COMPLETIONS: u8 = 3;

// The table is indexed by the technique, so it has to list the techniques in
// the order of their declaration.
const _: () = {
    let mut rung = 0;
    while rung < TIERS.len() {
        assert!(TIERS[rung].0 as usize == rung);
        rung += 1;
    }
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
    /// A hand has to be tried and followed for a few deductions.
    Expert,
    /// A hand has to be tried and followed for many deductions.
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
/// The techniques are declared, and ordered, as the solver tries them: from
/// the cheapest to the most demanding. [`Technique::LADDER`] lists them in
/// that order.
///
/// In the descriptions, A is one of the two hands and B is the other one. A
/// cell is *placed* when its hand is known and *empty* otherwise, and a line
/// holds each hand `h` times, where `h` is half the size of the board. Every
/// technique but the last two looks at a single row or column.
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
    /// each: the two ends of an `x`, two neighbouring cells next to a
    /// placed B, and three cells in a row. When the groups and the placed
    /// A add up to `h`, every other empty cell of the line holds B. At
    /// least one group is not the two ends of an `x`: such pairs alone are
    /// counted by [`Technique::CrossPairCount`].
    GroupCount,
    /// An `=` with two empty ends whose two neighbours in the line are empty
    /// as well spans a block of four cells that hold two A and two B. When
    /// the blocks, the `x` pairs of [`Technique::CrossPairCount`] and the
    /// placed A add up to `h`, every other empty cell of the line holds B.
    BalancedBlock,
    /// The ways to complete a line are few enough to list, and some empty
    /// cell holds the same hand in all of them.
    LineEnumeration,
    /// Assuming a hand in an empty cell forces a short chain of deductions
    /// that ends in a contradiction. The cell holds the other hand.
    WhatIfShort,
    /// Like [`Technique::WhatIfShort`], with a longer chain. The solver
    /// follows a chain up to a limit; a hint for a board on which the
    /// solver finds nothing shows a step of this technique with a chain of
    /// any length.
    WhatIfLong,
}

impl Technique {
    /// Every technique in the order in which the solver tries them, the
    /// cheapest first.
    pub const LADDER: [Technique; 14] = {
        let mut ladder = [Technique::Pair; 14];
        let mut rung = 0;
        while rung < TIERS.len() {
            ladder[rung] = TIERS[rung].0;
            rung += 1;
        }
        ladder
    };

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
    /// its chain can be of this technique. A what-if follows the techniques
    /// up to [`Technique::LastPair`]; it never lists the completions of a
    /// line, counts groups or blocks, or makes another assumption.
    pub fn is_followed(self) -> bool {
        IN_CHAIN.contains(&self)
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
    /// looks at one line are in the order of their positions in the line.
    pub actions: Vec<Action>,
    /// Why the actions are right.
    pub reason: Reason,
}

/// Why the actions of a step are right.
///
/// A reason is a certificate: together with the board that the step was
/// found on, its fields are enough to check that the actions follow. In the
/// descriptions, A is the hand of the field `hand` and B is the other hand;
/// a cell is *placed* when its hand is known and *empty* otherwise. Inside
/// the chain of a [`Reason::WhatIf`], the assumed cell and the cells that
/// earlier links of the chain filled count as placed.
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
        /// The pairs of empty neighbours next to a placed B. Both of them
        /// B would make three in a row.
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
    /// The hand `assumed` in `cell` forces the moves of `chain`, which end
    /// in `contradiction`. The action puts the other hand into `cell`.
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
        /// their positions in its line. The length of the chain is the
        /// number of its [`deductions`], not of its moves.
        chain: Vec<Implication>,
        /// What goes wrong at the end of the chain.
        contradiction: Contradiction,
    },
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

/// Two empty neighbours in a line and the placed cell next to them that
/// keeps them from both holding its hand, in a [`Reason::GroupCount`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CappedPair {
    /// The two empty cells, in the order of their positions.
    pub cells: [Cell; 2],
    /// The placed cell before or behind the two in the line. It holds B.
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
/// round and the same reason. The length of a chain, which the limits of a
/// [`LogicConfig`](crate::logic::LogicConfig) are about and which decides
/// between [`Technique::WhatIfShort`] and [`Technique::WhatIfLong`], is the
/// number of its deductions.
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

/// The dead end of the chain of a [`Reason::WhatIf`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
}

#[cfg(test)]
mod tests {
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
                "what-if-short",
                "what-if-long",
            ]
        );
        // The order of the ladder is the order of the type.
        assert!(Technique::LADDER.is_sorted_by(|a, b| a < b));
        for (rung, technique) in Technique::LADDER.into_iter().enumerate() {
            assert_eq!(technique as usize, rung);
            assert_eq!(technique.to_string(), technique.name());
        }
        assert_eq!(format!("{:<6}|", Technique::Pair), "pair  |");
    }

    #[test]
    fn every_technique_has_its_tier() {
        use Difficulty::{Easy, Expert, Hard, Master, Medium};
        let tiers = Technique::LADDER.map(Technique::difficulty);
        assert_eq!(
            tiers,
            [
                Easy, Easy, Easy, Easy, Medium, Medium, Medium, Medium, Medium, Hard, Hard, Hard,
                Expert, Master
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
        let followed: Vec<Technique> = Technique::LADDER
            .into_iter()
            .filter(|technique| technique.is_followed())
            .collect();
        assert_eq!(followed, Technique::LADDER[..9]);
        for technique in Technique::LADDER {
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
