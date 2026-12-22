//! Line tables: every way to fill one row or column.

use std::fmt;
use std::sync::OnceLock;

use guchopa_core::{Hand, HandSet, Hands, MAX_SIZE, Rules, RulesError, Sign};

/// The number of patterns that one word of a bit set covers.
const WORD_BITS: usize = u64::BITS as usize;

/// One slot per board size up to [`MAX_SIZE`], so that a size is its own
/// index.
const SLOTS: usize = MAX_SIZE as usize + 1;

/// The tables that were asked for so far, by the game and by the board size.
/// A table is built on first use and kept until the process ends.
static TABLES: [[OnceLock<LineTable>; SLOTS]; 2] =
    [const { [const { OnceLock::new() }; SLOTS] }; 2];

/// Every valid line of one game on one board size.
///
/// A *valid line*, called a pattern here, is a way to fill a whole row or
/// column that keeps the two rules about lines: it holds every hand in play
/// equally often and never three equal hands in a row. Rows and columns
/// share one table, because the rules do not tell them apart.
///
/// The patterns are numbered from zero in lexicographic order, where rock
/// comes before paper, paper before scissors, and position 0 counts most.
/// The numbering never changes, so a pattern can be drawn at random by
/// drawing its index below [`LineTable::len`].
///
/// Every rule of the game lives inside single lines: the quota and the ban
/// on three equal hands by definition, and a sign because both of its cells
/// lie in one line. A board is therefore a solution exactly when every row
/// and every column is a pattern that fits its signs, which is what the
/// solvers of this crate build on.
///
/// | Hands | Size | Patterns |
/// |---|---|---|
/// | 2 | 4, 6, 8, 10 | 6, 14, 34, 84 |
/// | 2 | 12, 14, 16 | 208, 518, 1,296 |
/// | 3 | 6, 9, 12 | 90, 1,314, 21,084 |
///
/// ```
/// use guchopa_core::{Hand, HandSet, Hands, Rules, Sign};
/// use guchopa_solver::LineTable;
///
/// let rules = Rules { hands: Hands::Two };
/// let table = LineTable::get(rules, 4).expect("the rules allow the size");
/// assert_eq!(table.len(), 6);
/// let first: String = table.hands(0).map(Hand::letter).collect();
/// assert_eq!(first, "RRPP");
///
/// // A line that starts with a rock and has `x` between its last two cells.
/// let any = HandSet::full(rules.hands);
/// let cells = [HandSet::only(Hand::Rock), any, any, any];
/// let signs = [None, None, Some(Sign::Differ)];
/// let fitting = table.matching(cells, signs);
/// let lines: Vec<String> = fitting
///     .iter()
///     .map(|index| table.hands(index).map(Hand::letter).collect())
///     .collect();
/// assert_eq!(lines, ["RPRP", "RPPR"]);
/// assert_eq!(fitting.candidates(1), HandSet::only(Hand::Paper));
/// ```
pub struct LineTable {
    rules: Rules,
    n: u8,
    /// For every pattern and every hand, the positions that hold the hand:
    /// bit `p` stands for position `p`.
    masks: Vec<[u16; 3]>,
    /// The number of words of a bit set over the patterns.
    words: usize,
    /// For every position and every hand, the set of the patterns that have
    /// the hand there, at `(pos * 3 + hand) * words`.
    cell_sets: Vec<u64>,
    /// For every position but the last and every sign, the set of the
    /// patterns that satisfy the sign between that position and the next,
    /// at `(pos * 4 + sign) * words`.
    sign_sets: Vec<u64>,
}

impl LineTable {
    /// The table for boards of size `n` under `rules`.
    ///
    /// The table is built when it is first asked for and shared afterwards:
    /// every later call returns the same table without any work.
    ///
    /// # Errors
    ///
    /// Returns [`RulesError::UnsupportedSize`] when the rules do not allow
    /// the size.
    pub fn get(rules: Rules, n: u8) -> Result<&'static LineTable, RulesError> {
        rules.check_size(n)?;
        let game = match rules.hands {
            Hands::Two => 0,
            Hands::Three => 1,
        };
        Ok(TABLES[game][usize::from(n)].get_or_init(|| LineTable::build(rules, n)))
    }

    fn build(rules: Rules, n: u8) -> LineTable {
        let size = usize::from(n);
        let mut masks = Vec::new();
        let mut line = [Hand::Rock; MAX_SIZE as usize];
        let mut counts = [0; 3];
        let quota = rules.quota(n);
        extend(
            rules.hands,
            quota,
            &mut line[..size],
            0,
            &mut counts,
            &mut masks,
        );

        let words = masks.len().div_ceil(WORD_BITS);
        let mut cell_sets = vec![0; size * 3 * words];
        let mut sign_sets = vec![0; (size - 1) * 4 * words];
        for (index, pattern) in masks.iter().enumerate() {
            let (word, bit) = (index / WORD_BITS, 1 << (index % WORD_BITS));
            let hand_at = |pos: usize| hand_in(pattern, pos);
            for pos in 0..size {
                cell_sets[(pos * 3 + hand_at(pos).index()) * words + word] |= bit;
            }
            for pos in 0..size - 1 {
                for sign in Sign::ALL {
                    if sign.allows(hand_at(pos), hand_at(pos + 1), rules.hands) {
                        sign_sets[(pos * 4 + sign_index(sign)) * words + word] |= bit;
                    }
                }
            }
        }
        LineTable {
            rules,
            n,
            masks,
            words,
            cell_sets,
            sign_sets,
        }
    }

    /// The rules that the patterns keep.
    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// The number of cells of every pattern: the size of the board.
    pub fn size(&self) -> u8 {
        self.n
    }

    /// The number of patterns.
    pub fn len(&self) -> usize {
        self.masks.len()
    }

    /// Whether the table holds no pattern. Every size that the rules allow
    /// has patterns, so this is never the case.
    pub fn is_empty(&self) -> bool {
        self.masks.is_empty()
    }

    /// The hand at position `pos` of the pattern with the given index.
    ///
    /// # Panics
    ///
    /// Panics if there is no pattern with this index or if the position is
    /// outside the line.
    pub fn hand(&self, index: usize, pos: u8) -> Hand {
        assert!(pos < self.n, "the position is outside the line");
        hand_in(&self.masks[index], usize::from(pos))
    }

    /// Iterates over the hands of the pattern with the given index, in the
    /// order of their positions.
    ///
    /// # Panics
    ///
    /// Panics if there is no pattern with this index.
    pub fn hands(
        &self,
        index: usize,
    ) -> impl DoubleEndedIterator<Item = Hand> + ExactSizeIterator + Clone + use<> {
        let pattern = self.masks[index];
        (0..usize::from(self.n)).map(move |pos| hand_in(&pattern, pos))
    }

    /// The positions of every hand in the pattern with the given index: bit
    /// `p` of the entry for a hand, at the index of the hand, is set when
    /// position `p` holds that hand. The entry of a hand that is not in play
    /// is zero.
    ///
    /// # Panics
    ///
    /// Panics if there is no pattern with this index.
    pub fn masks(&self, index: usize) -> [u16; 3] {
        self.masks[index]
    }

    /// The set of all patterns of the table.
    pub fn all(&'static self) -> PatternSet {
        let mut words = vec![0; self.words];
        self.fill(&mut words);
        PatternSet { table: self, words }
    }

    /// The set of the patterns that fit what is known about a line.
    ///
    /// `cells` gives the candidates of the cells in the order of their
    /// positions: [`HandSet::only`] for a cell whose hand is known and
    /// [`HandSet::full`] for a cell about which nothing is known. `signs`
    /// gives the signs inside the line as [`Signs::line`] lists them: the
    /// item at position `pos` sits between the cells at `pos` and `pos + 1`.
    /// A pattern fits when each of its hands is a candidate of its cell and
    /// every sign holds.
    ///
    /// [`Signs::line`]: guchopa_core::Signs::line
    ///
    /// # Panics
    ///
    /// Panics if `cells` does not yield one set per cell of the line, or if
    /// `signs` does not yield one item per pair of neighbouring cells.
    pub fn matching<C, S>(&'static self, cells: C, signs: S) -> PatternSet
    where
        C: IntoIterator<Item = HandSet>,
        S: IntoIterator<Item = Option<Sign>>,
    {
        let size = usize::from(self.n);
        let mut set = self.all();
        let mut cell_count = 0;
        for (pos, candidates) in cells.into_iter().enumerate() {
            assert!(pos < size, "more candidate sets than cells in the line");
            self.restrict(&mut set.words, pos, candidates);
            cell_count += 1;
        }
        assert_eq!(cell_count, size, "fewer candidate sets than cells");
        let mut sign_count = 0;
        for (pos, sign) in signs.into_iter().enumerate() {
            assert!(pos + 1 < size, "more signs than edges in the line");
            if let Some(sign) = sign {
                and_assign(&mut set.words, self.sign_set(pos, sign));
            }
            sign_count += 1;
        }
        assert_eq!(sign_count, size - 1, "fewer signs than edges in the line");
        set
    }

    /// The number of words of a bit set over the patterns of this table.
    pub(crate) fn words(&self) -> usize {
        self.words
    }

    /// Makes `set` the set of all patterns.
    pub(crate) fn fill(&self, set: &mut [u64]) {
        set.fill(u64::MAX);
        let last = self.words - 1;
        set[last] = self.word_of_all(last);
    }

    /// The word with the number `at` of the set of all patterns.
    fn word_of_all(&self, at: usize) -> u64 {
        // The last word may have bits behind the last pattern.
        let left = self.masks.len() - at * WORD_BITS;
        if left < WORD_BITS {
            (1 << left) - 1
        } else {
            u64::MAX
        }
    }

    /// Iterates over the patterns that are in every set of `within` and in
    /// none of `outside`, in ascending order. The sets are only read as far
    /// as the caller goes on asking.
    pub(crate) fn common(
        &self,
        within: &[&[u64]],
        outside: &[&[u64]],
    ) -> impl Iterator<Item = usize> {
        ones_of((0..self.words).map(move |at| {
            let all = self.word_of_all(at);
            let kept = within.iter().fold(all, |word, set| word & set[at]);
            outside.iter().fold(kept, |word, set| word & !set[at])
        }))
    }

    /// The patterns that have `hand` at position `pos`.
    pub(crate) fn cell_set(&self, pos: usize, hand: Hand) -> &[u64] {
        &self.cell_sets[(pos * 3 + hand.index()) * self.words..][..self.words]
    }

    /// The patterns that satisfy `sign` between the positions `pos` and
    /// `pos + 1`.
    pub(crate) fn sign_set(&self, pos: usize, sign: Sign) -> &[u64] {
        &self.sign_sets[(pos * 4 + sign_index(sign)) * self.words..][..self.words]
    }

    /// Removes from `set` every pattern whose hand at position `pos` is not
    /// one of `candidates`.
    pub(crate) fn restrict(&self, set: &mut [u64], pos: usize, candidates: HandSet) {
        // Every pattern holds one of the hands in play at every position.
        if HandSet::full(self.rules.hands).is_subset(candidates) {
            return;
        }
        let mut hands = candidates.iter();
        match (hands.next(), hands.next()) {
            (None, _) => set.fill(0),
            (Some(hand), None) => and_assign(set, self.cell_set(pos, hand)),
            // A third hand would have made the candidates complete.
            (Some(first), Some(second)) => {
                let (first, second) = (self.cell_set(pos, first), self.cell_set(pos, second));
                for ((word, first), second) in set.iter_mut().zip(first).zip(second) {
                    *word &= first | second;
                }
            }
        }
    }

    /// The positions at which each hand occurs in at least one pattern of
    /// `set`, in the layout of [`LineTable::masks`].
    pub(crate) fn occurring(&self, set: &[u64]) -> [u16; 3] {
        let mut seen = [0; 3];
        for index in ones(set) {
            for (seen, mask) in seen.iter_mut().zip(self.masks[index]) {
                *seen |= mask;
            }
        }
        seen
    }
}

/// Writes the rules, the size and the number of patterns, not the patterns.
impl fmt::Debug for LineTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LineTable")
            .field("rules", &self.rules)
            .field("size", &self.n)
            .field("len", &self.masks.len())
            .finish_non_exhaustive()
    }
}

/// A set of patterns of one [`LineTable`], such as the patterns that a line
/// of a board can still become.
///
/// [`LineTable::matching`] and [`LineTable::all`] build the sets.
#[derive(Clone)]
pub struct PatternSet {
    table: &'static LineTable,
    words: Vec<u64>,
}

impl PatternSet {
    /// The table whose patterns the set holds.
    pub fn table(&self) -> &'static LineTable {
        self.table
    }

    /// The number of patterns in the set.
    pub fn len(&self) -> usize {
        count(&self.words)
    }

    /// Whether the set holds no pattern.
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&word| word == 0)
    }

    /// Whether the set holds the pattern with the given index. An index
    /// beyond the table belongs to no set.
    pub fn contains(&self, index: usize) -> bool {
        self.words
            .get(index / WORD_BITS)
            .is_some_and(|word| word >> (index % WORD_BITS) & 1 != 0)
    }

    /// Iterates over the indices of the patterns in the set, in ascending
    /// order.
    pub fn iter(&self) -> impl Iterator<Item = usize> + Clone + '_ {
        ones(&self.words)
    }

    /// The index of the pattern that comes at place `rank` when the patterns
    /// of the set are listed in ascending order, or `None` when the set
    /// holds no more than `rank` patterns.
    ///
    /// Drawing `rank` uniformly below [`PatternSet::len`] draws a pattern of
    /// the set uniformly.
    pub fn nth(&self, rank: usize) -> Option<usize> {
        let mut rank = rank;
        for (at, &word) in self.words.iter().enumerate() {
            let ones = word.count_ones() as usize;
            if rank < ones {
                let mut word = word;
                for _ in 0..rank {
                    word &= word - 1;
                }
                return Some(at * WORD_BITS + word.trailing_zeros() as usize);
            }
            rank -= ones;
        }
        None
    }

    /// The hands that the patterns of the set have at position `pos`. A
    /// single hand means that every pattern of the set agrees on the cell.
    ///
    /// # Panics
    ///
    /// Panics if the position is outside the line.
    pub fn candidates(&self, pos: u8) -> HandSet {
        assert!(pos < self.table.n, "the position is outside the line");
        let pos = usize::from(pos);
        self.table
            .rules
            .hands
            .iter()
            .filter(|&hand| intersects(&self.words, self.table.cell_set(pos, hand)))
            .collect()
    }
}

/// Formats the set as the list of the indices of its patterns.
impl fmt::Debug for PatternSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

/// Appends every valid line that starts with the hands in `line[..pos]` to
/// `out`, in lexicographic order. `counts` holds how often each hand occurs
/// among those first hands, and `quota` how often it occurs in a full line.
fn extend(
    hands: Hands,
    quota: u8,
    line: &mut [Hand],
    pos: usize,
    counts: &mut [u8; 3],
    out: &mut Vec<[u16; 3]>,
) {
    if pos == line.len() {
        let mut masks = [0; 3];
        for (pos, hand) in line.iter().enumerate() {
            masks[hand.index()] |= 1 << pos;
        }
        out.push(masks);
        return;
    }
    for hand in hands {
        let third_in_a_row = pos >= 2 && line[pos - 1] == hand && line[pos - 2] == hand;
        if counts[hand.index()] == quota || third_in_a_row {
            continue;
        }
        line[pos] = hand;
        counts[hand.index()] += 1;
        extend(hands, quota, line, pos + 1, counts, out);
        counts[hand.index()] -= 1;
    }
}

/// The hand at position `pos` of a pattern that is given by its masks.
fn hand_in(pattern: &[u16; 3], pos: usize) -> Hand {
    if pattern[0] >> pos & 1 != 0 {
        Hand::Rock
    } else if pattern[1] >> pos & 1 != 0 {
        Hand::Paper
    } else {
        Hand::Scissors
    }
}

/// The place of a sign in the sign sets of a table.
fn sign_index(sign: Sign) -> usize {
    match sign {
        Sign::Same => 0,
        Sign::Differ => 1,
        Sign::FirstWins => 2,
        Sign::SecondWins => 3,
    }
}

/// Keeps in `set` only what is in `other` as well.
pub(crate) fn and_assign(set: &mut [u64], other: &[u64]) {
    for (word, other) in set.iter_mut().zip(other) {
        *word &= other;
    }
}

/// Whether the two sets share an element.
pub(crate) fn intersects(a: &[u64], b: &[u64]) -> bool {
    a.iter().zip(b).any(|(a, b)| a & b != 0)
}

/// The number of elements of a set.
pub(crate) fn count(set: &[u64]) -> usize {
    set.iter().map(|word| word.count_ones() as usize).sum()
}

/// Iterates over the elements of a set in ascending order.
pub(crate) fn ones(set: &[u64]) -> impl Iterator<Item = usize> + Clone + '_ {
    ones_of(set.iter().copied())
}

/// Iterates over the elements of the set with the given words, in ascending
/// order.
fn ones_of<W>(words: W) -> impl Iterator<Item = usize> + Clone + use<W>
where
    W: Iterator<Item = u64> + Clone,
{
    words.enumerate().flat_map(|(at, word)| {
        let mut word = word;
        std::iter::from_fn(move || {
            (word != 0).then(|| {
                let bit = word.trailing_zeros() as usize;
                word &= word - 1;
                at * WORD_BITS + bit
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use guchopa_core::{Grid, Line, Puzzle, Signs, violations};

    use super::*;
    use crate::testing::Lcg;

    const TWO: Rules = Rules { hands: Hands::Two };
    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    /// Every game and board size, with the number of valid lines.
    const SIZES: [(Rules, u8, usize); 10] = [
        (TWO, 4, 6),
        (TWO, 6, 14),
        (TWO, 8, 34),
        (TWO, 10, 84),
        (TWO, 12, 208),
        (TWO, 14, 518),
        (TWO, 16, 1_296),
        (THREE, 6, 90),
        (THREE, 9, 1_314),
        (THREE, 12, 21_084),
    ];

    /// The tables that are small enough to look at every pattern in detail.
    const SMALL: [(Rules, u8); 6] = [
        (TWO, 4),
        (TWO, 6),
        (TWO, 8),
        (TWO, 10),
        (THREE, 6),
        (THREE, 9),
    ];

    fn table(rules: Rules, n: u8) -> &'static LineTable {
        LineTable::get(rules, n).unwrap()
    }

    /// Whether `guchopa_core` finds no broken rule in a board that holds
    /// `hands` in `line` and nothing else.
    fn keeps_the_rules(rules: Rules, line: Line, hands: &[Hand]) -> bool {
        let n = u8::try_from(hands.len()).unwrap();
        let puzzle = Puzzle::new(rules, Grid::new(n), Signs::new(n)).unwrap();
        let mut cells = Grid::new(n);
        for (cell, &hand) in line.cells(n).zip(hands) {
            cells.set(cell, Some(hand));
        }
        violations(&puzzle, &cells).is_empty()
    }

    #[test]
    fn every_table_has_the_known_number_of_patterns() {
        assert_eq!(
            SIZES
                .iter()
                .map(|&(rules, n, _)| (rules, n))
                .collect::<Vec<_>>(),
            Hands::ALL
                .into_iter()
                .map(|hands| Rules { hands })
                .flat_map(|rules| rules.sizes().iter().map(move |&n| (rules, n)))
                .collect::<Vec<_>>(),
            "the list covers every size that the rules allow"
        );
        for (rules, n, len) in SIZES {
            let table = table(rules, n);
            assert_eq!(table.len(), len, "{rules:?} {n}");
            assert!(!table.is_empty());
            assert_eq!(table.rules(), rules);
            assert_eq!(table.size(), n);
            assert_eq!(table.all().len(), len);
        }
    }

    #[test]
    fn every_pattern_keeps_the_rules_as_a_row_and_as_a_column() {
        for (rules, n, _) in SIZES {
            let table = table(rules, n);
            for index in 0..table.len() {
                let hands: Vec<Hand> = table.hands(index).collect();
                assert_eq!(hands.len(), usize::from(n));
                // The far row and the near column, in turns.
                let line = if index % 2 == 0 {
                    Line::Row(n - 1)
                } else {
                    Line::Col(0)
                };
                assert!(
                    keeps_the_rules(rules, line, &hands),
                    "{rules:?} {n} {hands:?}"
                );
            }
        }
    }

    #[test]
    fn a_small_table_lists_exactly_the_valid_lines_in_lexicographic_order() {
        for (rules, n) in SMALL {
            let k = rules.hands.count();
            let size = usize::from(n);
            // Every sequence of hands, counted up with position 0 as the
            // most significant digit.
            let mut expected = Vec::new();
            for number in 0..k.pow(u32::from(n)) {
                let hands: Vec<Hand> = (0..size)
                    .map(|pos| number / k.pow((size - 1 - pos) as u32) % k)
                    .map(|index| Hand::from_index(index).unwrap())
                    .collect();
                if keeps_the_rules(rules, Line::Row(0), &hands) {
                    expected.push(hands);
                }
            }
            let table = table(rules, n);
            let listed: Vec<Vec<Hand>> = (0..table.len())
                .map(|index| table.hands(index).collect())
                .collect();
            assert_eq!(listed, expected, "{rules:?} {n}");
        }
    }

    #[test]
    fn every_table_is_in_strictly_ascending_order() {
        for (rules, n, _) in SIZES {
            let table = table(rules, n);
            for index in 1..table.len() {
                assert!(
                    table.hands(index - 1).lt(table.hands(index)),
                    "{rules:?} {n} {index}"
                );
            }
        }
    }

    #[test]
    fn the_first_and_the_last_pattern_are_the_extremes() {
        let letters =
            |table: &LineTable, index| -> String { table.hands(index).map(Hand::letter).collect() };
        let two = table(TWO, 6);
        assert_eq!(letters(two, 0), "RRPRPP");
        assert_eq!(letters(two, 13), "PPRPRR");
        let three = table(THREE, 6);
        assert_eq!(letters(three, 0), "RRPPSS");
        assert_eq!(letters(three, 89), "SSPPRR");
    }

    #[test]
    fn the_masks_and_the_hands_of_a_pattern_agree() {
        for (rules, n, _) in SIZES {
            let table = table(rules, n);
            let quota = u32::from(rules.quota(n));
            for index in (0..table.len()).step_by(7) {
                let masks = table.masks(index);
                for pos in 0..n {
                    let hand = table.hand(index, pos);
                    assert_eq!(table.hands(index).nth(usize::from(pos)), Some(hand));
                    for other in Hand::ALL {
                        let set = masks[other.index()] >> pos & 1 != 0;
                        assert_eq!(set, other == hand, "{rules:?} {n} {index} {pos}");
                    }
                }
                for hand in Hand::ALL {
                    let expected = if rules.hands.contains(hand) { quota } else { 0 };
                    assert_eq!(masks[hand.index()].count_ones(), expected);
                }
            }
        }
    }

    #[test]
    fn a_table_is_built_once_and_shared() {
        for (rules, n, _) in SIZES {
            assert!(std::ptr::eq(table(rules, n), table(rules, n)));
        }
        assert!(!std::ptr::eq(table(TWO, 6), table(THREE, 6)));
        assert!(!std::ptr::eq(table(TWO, 6), table(TWO, 8)));
    }

    #[test]
    fn a_size_that_the_rules_do_not_allow_has_no_table() {
        for (rules, n) in [
            (TWO, 0),
            (TWO, 2),
            (TWO, 5),
            (TWO, 18),
            (THREE, 3),
            (THREE, 8),
        ] {
            assert_eq!(
                LineTable::get(rules, n).unwrap_err(),
                RulesError::UnsupportedSize { rules, size: n }
            );
        }
        assert_eq!(
            LineTable::get(THREE, 15).unwrap_err(),
            RulesError::UnsupportedSize {
                rules: THREE,
                size: 15
            }
        );
    }

    #[test]
    fn the_patterns_with_a_hand_in_a_cell_are_those_that_hold_it_there() {
        for (rules, n) in SMALL {
            let table = table(rules, n);
            let any = HandSet::full(rules.hands);
            for pos in 0..n {
                for hand in rules.hands {
                    let cells = (0..n).map(|at| if at == pos { HandSet::only(hand) } else { any });
                    let set = table.matching(cells, (1..n).map(|_| None));
                    let expected: Vec<usize> = (0..table.len())
                        .filter(|&index| table.hand(index, pos) == hand)
                        .collect();
                    assert_eq!(set.iter().collect::<Vec<_>>(), expected);
                }
            }
        }
    }

    #[test]
    fn the_patterns_with_a_sign_are_those_that_satisfy_it() {
        for (rules, n) in SMALL {
            let table = table(rules, n);
            let any = HandSet::full(rules.hands);
            for pos in 0..n - 1 {
                for sign in Sign::ALL {
                    let signs = (0..n - 1).map(|at| (at == pos).then_some(sign));
                    let set = table.matching((0..n).map(|_| any), signs);
                    let expected: Vec<usize> = (0..table.len())
                        .filter(|&index| {
                            let (first, second) =
                                (table.hand(index, pos), table.hand(index, pos + 1));
                            sign.allows(first, second, rules.hands)
                        })
                        .collect();
                    assert_eq!(set.iter().collect::<Vec<_>>(), expected, "{sign} at {pos}");
                    // A sign that the game does not have fits nothing.
                    assert_eq!(set.is_empty(), !sign.valid_for(rules.hands));
                }
            }
        }
    }

    #[test]
    fn matching_agrees_with_a_filter_over_all_patterns() {
        let mut rng = Lcg(2);
        for (rules, n, _) in SIZES {
            let table = table(rules, n);
            let hands = rules.hands;
            let signs_in_play: Vec<Sign> = Sign::ALL
                .into_iter()
                .filter(|sign| sign.valid_for(hands))
                .collect();
            let rounds = if table.len() > 2_000 { 20 } else { 200 };
            let mut seen_empty = false;
            let mut seen_several = false;
            for round in 0..rounds {
                // Start from a pattern so that most rounds have a match, and
                // loosen or spoil it more and more.
                let model = rng.below(table.len());
                let cells: Vec<HandSet> = (0..n)
                    .map(|pos| match rng.below(4 + round % 4) {
                        0 => HandSet::only(table.hand(model, pos)),
                        1 => HandSet::from_bits(1 + rng.below((1 << hands.count()) - 1) as u8)
                            .unwrap(),
                        _ => HandSet::full(hands),
                    })
                    .collect();
                let signs: Vec<Option<Sign>> = (0..n - 1)
                    .map(|pos| match rng.below(6 + round % 4) {
                        0 => Some(Sign::exact(
                            table.hand(model, pos),
                            table.hand(model, pos + 1),
                            hands,
                        )),
                        1 => Some(signs_in_play[rng.below(signs_in_play.len())]),
                        _ => None,
                    })
                    .collect();
                let fits = |index: usize| {
                    (0..n).all(|pos| cells[usize::from(pos)].contains(table.hand(index, pos)))
                        && (0..n - 1).all(|pos| {
                            signs[usize::from(pos)].is_none_or(|sign| {
                                let (first, second) =
                                    (table.hand(index, pos), table.hand(index, pos + 1));
                                sign.allows(first, second, hands)
                            })
                        })
                };
                let expected: Vec<usize> = (0..table.len()).filter(|&index| fits(index)).collect();

                let set = table.matching(cells.iter().copied(), signs.iter().copied());
                assert!(std::ptr::eq(set.table(), table));
                assert_eq!(set.iter().collect::<Vec<_>>(), expected);
                assert_eq!(set.len(), expected.len());
                assert_eq!(set.is_empty(), expected.is_empty());
                for (rank, &index) in expected.iter().enumerate() {
                    assert_eq!(set.nth(rank), Some(index));
                    assert!(set.contains(index));
                }
                assert_eq!(set.nth(expected.len()), None);
                let outsider = rng.below(table.len());
                assert_eq!(set.contains(outsider), expected.contains(&outsider));
                for pos in 0..n {
                    let candidates: HandSet = expected
                        .iter()
                        .map(|&index| table.hand(index, pos))
                        .collect();
                    assert_eq!(set.candidates(pos), candidates);
                }
                seen_empty |= expected.is_empty();
                seen_several |= expected.len() > 1;
            }
            assert!(seen_empty && seen_several, "{rules:?} {n}");
        }
    }

    #[test]
    fn what_sets_have_in_common_is_in_all_of_them() {
        let mut rng = Lcg(11);
        for (rules, n, _) in SIZES {
            let table = table(rules, n);
            assert!(table.common(&[], &[]).eq(0..table.len()));
            for _ in 0..10 {
                // Up to three sets, each with a share of the patterns.
                let mut drawn = |percent: usize| -> Vec<Vec<u64>> {
                    let mut sets = vec![vec![0; table.words()]; rng.below(4)];
                    for set in &mut sets {
                        for index in (0..table.len()).filter(|_| rng.chance(percent)) {
                            set[index / WORD_BITS] |= 1 << (index % WORD_BITS);
                        }
                    }
                    sets
                };
                let (within, outside) = (drawn(80), drawn(20));
                let has = |set: &Vec<u64>, index: usize| {
                    set[index / WORD_BITS] >> (index % WORD_BITS) & 1 != 0
                };
                let expected = (0..table.len()).filter(|&index| {
                    within.iter().all(|set| has(set, index))
                        && !outside.iter().any(|set| has(set, index))
                });
                let within: Vec<&[u64]> = within.iter().map(Vec::as_slice).collect();
                let outside: Vec<&[u64]> = outside.iter().map(Vec::as_slice).collect();
                let found = table.common(&within, &outside);
                assert!(found.eq(expected), "{rules:?} {n}");
            }
        }
    }

    #[test]
    fn the_set_of_all_patterns_holds_every_index_and_no_other() {
        for (rules, n, len) in SIZES {
            let all = table(rules, n).all();
            assert_eq!(all.len(), len);
            assert!(all.iter().eq(0..len));
            assert!(all.contains(len - 1));
            assert!(!all.contains(len));
            assert!(!all.contains(len + 1_000_000));
            assert_eq!(all.nth(len - 1), Some(len - 1));
            assert_eq!(all.nth(len), None);
            for pos in 0..n {
                assert_eq!(all.candidates(pos), HandSet::full(rules.hands));
            }
        }
    }

    #[test]
    fn an_empty_candidate_set_fits_no_pattern() {
        let table = table(TWO, 4);
        let any = HandSet::full(Hands::Two);
        let set = table.matching([any, HandSet::EMPTY, any, any], [None; 3]);
        assert!(set.is_empty());
        assert_eq!(set.len(), 0);
        assert_eq!(set.nth(0), None);
        assert_eq!(set.candidates(0), HandSet::EMPTY);
    }

    #[test]
    fn a_candidate_that_is_not_in_play_fits_no_pattern() {
        let table = table(TWO, 4);
        let any = HandSet::full(Hands::Two);
        let rock_or_scissors: HandSet = [Hand::Rock, Hand::Scissors].into_iter().collect();
        let with_stranger = table.matching([rock_or_scissors, any, any, any], [None; 3]);
        let rock = table.matching([HandSet::only(Hand::Rock), any, any, any], [None; 3]);
        assert!(with_stranger.iter().eq(rock.iter()));
        assert_eq!(rock.len(), 3);

        let scissors = HandSet::only(Hand::Scissors);
        assert!(
            table
                .matching([scissors, any, any, any], [None; 3])
                .is_empty()
        );
        let all = table.matching([HandSet::full(Hands::Three); 4], [None; 3]);
        assert_eq!(all.len(), 6);
    }

    #[test]
    fn the_debug_output_of_a_set_lists_its_indices() {
        let any = HandSet::full(Hands::Two);
        let cells = [HandSet::only(Hand::Rock), any, any, any];
        let set = table(TWO, 4).matching(cells, [None, None, Some(Sign::Differ)]);
        assert_eq!(format!("{set:?}"), "{1, 2}");
    }

    #[test]
    fn the_debug_output_names_the_table_without_its_patterns() {
        assert_eq!(
            format!("{:?}", table(TWO, 4)),
            "LineTable { rules: Rules { hands: Two }, size: 4, len: 6, .. }"
        );
    }

    #[test]
    #[should_panic(expected = "fewer candidate sets than cells")]
    fn matching_rejects_too_few_cells() {
        let any = HandSet::full(Hands::Two);
        table(TWO, 4).matching([any; 3], [None; 3]);
    }

    #[test]
    #[should_panic(expected = "more candidate sets than cells")]
    fn matching_rejects_too_many_cells() {
        let any = HandSet::full(Hands::Two);
        table(TWO, 4).matching([any; 5], [None; 3]);
    }

    #[test]
    #[should_panic(expected = "fewer signs than edges")]
    fn matching_rejects_too_few_signs() {
        let any = HandSet::full(Hands::Two);
        table(TWO, 4).matching([any; 4], [None; 2]);
    }

    #[test]
    #[should_panic(expected = "more signs than edges")]
    fn matching_rejects_too_many_signs() {
        let any = HandSet::full(Hands::Two);
        table(TWO, 4).matching([any; 4], [None; 4]);
    }

    #[test]
    #[should_panic(expected = "the position is outside the line")]
    fn a_position_beyond_the_line_has_no_hand() {
        table(TWO, 4).hand(0, 4);
    }

    #[test]
    #[should_panic(expected = "the position is outside the line")]
    fn a_position_beyond_the_line_has_no_candidates() {
        table(TWO, 4).all().candidates(4);
    }
}
