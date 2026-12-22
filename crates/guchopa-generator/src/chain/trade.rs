//! The trade move and the proposals of the three-hand game.

use rand_core::Rng;

use super::{LINES, PAIRS, SwitchChain, TRIPLES, holds_three};
use crate::rng::Draw;

/// With three hands, the kind of a proposal is one of this many equally
/// likely numbers. Zero is a trade of two rows, one a trade of two columns,
/// and the others are switch moves.
///
/// The trades connect the boards: without them the diagonal board, where the
/// sampler starts, could not be left. The switch moves are accepted about
/// three times as often at 9x9, and with more of them the chain forgets a
/// late board faster, while it takes longer to get away from the start. One
/// proposal in four is a trade; the README of the crate compares this share
/// with others.
const KINDS: u32 = 8;

impl SwitchChain {
    /// Makes the trade of the rows `rows` in the columns `cols` and tells
    /// whether it was accepted. The board is unchanged when it was not;
    /// that is always so when two of the rows or two of the columns are the
    /// same, and in the two-hand game, where no row holds three different
    /// hands.
    ///
    /// # Panics
    ///
    /// Panics if a row or a column is not on the board.
    pub fn trade_rows(&mut self, rows: [u8; 2], cols: [u8; 3]) -> bool {
        self.check(&rows, &cols);
        trade(
            &mut self.rows,
            &mut self.cols,
            rows.map(usize::from),
            cols.map(usize::from),
        )
    }

    /// Makes the trade of the columns `cols` in the rows `rows` and tells
    /// whether it was accepted, as [`trade_rows`](SwitchChain::trade_rows)
    /// does for two rows.
    ///
    /// # Panics
    ///
    /// Panics if a row or a column is not on the board.
    pub fn trade_cols(&mut self, rows: [u8; 3], cols: [u8; 2]) -> bool {
        self.check(&rows, &cols);
        trade(
            &mut self.cols,
            &mut self.rows,
            cols.map(usize::from),
            rows.map(usize::from),
        )
    }

    /// The proposal of the three-hand game.
    pub(super) fn propose_switch_or_trade<R: Rng + ?Sized>(&mut self, rng: &mut R) -> bool {
        let n = u32::from(self.size);
        let pairs = n * (n - 1) / 2;
        let triples = n * (n - 1) * (n - 2) / 6;
        let kind = rng.below(KINDS);
        let first = PAIRS[rng.below(pairs) as usize].map(usize::from);
        if kind >= 2 {
            let cols = PAIRS[rng.below(pairs) as usize].map(usize::from);
            return self.cycle_at(&first, &cols);
        }
        let places = TRIPLES[rng.below(triples) as usize].map(usize::from);
        if kind == 0 {
            trade(&mut self.rows, &mut self.cols, first, places)
        } else {
            trade(&mut self.cols, &mut self.rows, first, places)
        }
    }
}

/// Exchanges the contents of the two lines `pair` in the three places
/// `places`, which are known to be on the board, if the move is accepted;
/// tells whether it was. `lines` holds the lines of the pair as
/// [`SwitchChain`] stores its rows or its columns, and `crossing` the lines
/// of the other kind.
fn trade(
    lines: &mut [[u16; LINES]; 3],
    crossing: &mut [[u16; LINES]; 3],
    pair: [usize; 2],
    places: [usize; 3],
) -> bool {
    let in_line = places.iter().fold(0_u16, |mask, place| mask | 1 << place);
    let in_crossing: u16 = 1 << pair[0] | 1 << pair[1];
    // For every hand: the place of the first line that holds it and the
    // one of the second line, which the exchange turns round.
    let mut turned = [0_u16; 3];
    for (turned, hand) in turned.iter_mut().zip(&*lines) {
        let [first, second] = pair.map(|line| hand[line] & in_line);
        if !first.is_power_of_two() || !second.is_power_of_two() || first == second {
            return false;
        }
        *turned = first | second;
    }
    // Two equal places leave no room for three hands, and two equal lines
    // hold every hand in the same place, so the lines are all different
    // here. In a crossing line the two hands of the pair change places.
    for ((hand, crossing), turned) in lines.iter().zip(&*crossing).zip(turned) {
        if pair.iter().any(|&line| holds_three(hand[line] ^ turned))
            || places.iter().any(|&place| {
                turned >> place & 1 == 1 && holds_three(crossing[place] ^ in_crossing)
            })
        {
            return false;
        }
    }
    for ((hand, crossing), turned) in lines.iter_mut().zip(crossing).zip(turned) {
        for line in pair {
            hand[line] ^= turned;
        }
        for place in places {
            if turned >> place & 1 == 1 {
                crossing[place] ^= in_crossing;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use guchopa_core::{Cell, Grid, Hand, Hands, Rules, Solution};

    use super::*;
    use crate::chain::diagonal_board;
    use crate::rng::GameRng;
    use crate::testing::{Scripted, board, fit, pairs, rows, word};

    const THREE: Rules = Rules {
        hands: Hands::Three,
    };

    /// The chain at the diagonal board of the three-hand game.
    fn start(size: u8) -> SwitchChain {
        SwitchChain::new(&diagonal_board(THREE, size).unwrap())
    }

    /// A board of size 9 with 73 switch moves and 130 trades.
    fn board_of_nine() -> Solution {
        board(
            THREE,
            &[
                "PSRRPRSSP",
                "SSPPRRPRS",
                "RPRSSPRPS",
                "PRSPRSPSR",
                "PRSSPPRSR",
                "SPRSPSRRP",
                "RPPRSRSPS",
                "SRPRSSPPR",
                "RSSPRPSRP",
            ],
        )
    }

    /// Every set of three different lines of a board, in ascending order.
    fn triples(size: u8) -> impl Iterator<Item = [u8; 3]> + Clone {
        pairs(size).flat_map(move |[i, j]| (j + 1..size).map(move |k| [i, j, k]))
    }

    #[test]
    fn an_accepted_trade_exchanges_two_rows_in_three_columns() {
        let first = start(9).solution();
        let mut chain = SwitchChain::new(&first);
        assert!(chain.trade_rows([0, 1], [0, 1, 2]));
        assert_eq!(
            rows(&chain.solution()),
            [
                "PSRRPSRPS", // was RPS RPSRPS
                "RPSPSRPSR", // was PSR PSRPSR
                "SRPSRPSRP",
                "RPSRPSRPS",
                "PSRPSRPSR",
                "SRPSRPSRP",
                "RPSRPSRPS",
                "PSRPSRPSR",
                "SRPSRPSRP",
            ]
        );
        // The same move in another order of its lines takes it back.
        assert!(chain.trade_rows([1, 0], [2, 0, 1]));
        assert_eq!(chain.solution(), first);
    }

    #[test]
    fn an_accepted_trade_exchanges_two_columns_in_three_rows() {
        // Exchanging rows and columns turns a trade of two rows into a
        // trade of two columns.
        let transposed = |solution: &Solution| {
            let rows = rows(solution);
            let columns: Vec<String> = (0..9)
                .map(|col| rows.iter().map(|row| &row[col..=col]).collect())
                .collect();
            let columns: Vec<&str> = columns.iter().map(String::as_str).collect();
            board(THREE, &columns)
        };
        let first = board_of_nine();
        let mut by_rows = SwitchChain::new(&first);
        let mut by_cols = SwitchChain::new(&transposed(&first));
        assert!(by_rows.trade_rows([0, 2], [4, 5, 6]));
        assert!(by_cols.trade_cols([4, 5, 6], [0, 2]));
        assert_eq!(transposed(&by_rows.solution()), by_cols.solution());
        assert_ne!(by_rows.solution(), first);
        assert!(by_cols.trade_cols([6, 4, 5], [2, 0]));
        assert_eq!(by_cols.solution(), transposed(&first));
    }

    #[test]
    fn a_trade_that_does_not_fit_or_breaks_a_line_is_refused() {
        let first = board_of_nine();
        let mut chain = SwitchChain::new(&first);
        for (rows, cols, why) in [
            ([0, 1], [0, 1, 2], "the row 1 holds a hand twice"),
            ([0, 1], [2, 4, 5], "the row 0 holds a hand twice"),
            ([4, 6], [0, 1, 2], "only two hands in the row 6"),
            ([0, 4], [0, 1, 6], "the rows hold a hand in the same place"),
            ([2, 2], [0, 1, 3], "a row twice"),
            ([0, 1], [0, 2, 0], "a column twice"),
            // The row 0 would become SSRPPRSRP and the row 1 PSPRRRPSS.
            ([0, 1], [0, 3, 7], "three equal hands in the row 1"),
            // The rows would stay valid, but the column 0 would become
            // RSPPPSRSR.
            ([0, 2], [0, 1, 3], "three equal hands in the column 0"),
        ] {
            assert!(!chain.trade_rows(rows, cols), "{why}");
            assert_eq!(chain.solution(), first, "{why}");
        }
        // Next to them, the same rows do have accepted trades.
        for (rows, cols) in [([0, 1], [0, 2, 7]), ([0, 2], [4, 5, 6])] {
            assert!(chain.clone().trade_rows(rows, cols));
        }
    }

    #[test]
    fn a_board_of_two_hands_has_no_trade() {
        let first = diagonal_board(Rules { hands: Hands::Two }, 6).unwrap();
        let mut chain = SwitchChain::new(&first);
        for pair in pairs(6) {
            for places in triples(6) {
                assert!(!chain.trade_rows(pair, places));
                assert!(!chain.trade_cols(places, pair));
            }
        }
        assert_eq!(chain.solution(), first);
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn a_trade_of_rows_outside_the_board_panics() {
        start(6).trade_rows([0, 1], [0, 1, 6]);
    }

    #[test]
    #[should_panic(expected = "the line is outside the board")]
    fn a_trade_of_columns_outside_the_board_panics() {
        start(6).trade_cols([0, 1, 2], [0, 6]);
    }

    /// The board after the trade of the lines `pair` in `places`, by the
    /// definition of the move: a check of every cell and of every rule.
    fn traded(first: &Solution, pair: [u8; 2], places: [u8; 3], by_rows: bool) -> Option<Solution> {
        let cell = |line: usize, place: usize| {
            if by_rows {
                Cell::new(pair[line], places[place])
            } else {
                Cell::new(places[place], pair[line])
            }
        };
        let hands = [0, 1].map(|line| [0, 1, 2].map(|place| first.get(cell(line, place))));
        let all_three = |mut hands: [Hand; 3]| {
            hands.sort_unstable();
            hands == [Hand::Rock, Hand::Paper, Hand::Scissors]
        };
        let differ = (0..3).all(|place| hands[0][place] != hands[1][place]);
        if !(all_three(hands[0]) && all_three(hands[1]) && differ) {
            return None;
        }
        let mut grid = Grid::new(first.size());
        for (cell, hand) in first.iter() {
            grid.set(cell, Some(hand));
        }
        for (line, hands) in [1, 0].into_iter().zip(hands) {
            for (place, hand) in hands.into_iter().enumerate() {
                grid.set(cell(line, place), Some(hand));
            }
        }
        Solution::new(THREE, &grid).ok()
    }

    #[test]
    fn the_trades_of_a_board_are_those_of_the_definition() {
        for first in [diagonal_board(THREE, 6).unwrap(), board_of_nine()] {
            let chain = SwitchChain::new(&first);
            let size = first.size();
            let mut accepted = 0;
            for pair in pairs(size) {
                for places in triples(size) {
                    let mut by_rows = chain.clone();
                    let made = by_rows.trade_rows(pair, places);
                    let expected = traded(&first, pair, places, true);
                    assert_eq!(made.then(|| by_rows.solution()), expected);
                    let mut by_cols = chain.clone();
                    let made = by_cols.trade_cols(places, pair);
                    let expected = traded(&first, pair, places, false);
                    assert_eq!(made.then(|| by_cols.solution()), expected);
                    accepted += u32::from(by_rows != chain) + u32::from(by_cols != chain);
                }
            }
            assert_eq!(accepted, if size == 6 { 192 } else { 130 });
        }
    }

    #[test]
    fn the_diagonal_board_has_trades_and_no_switch_move() {
        for (&size, trades) in THREE.sizes().iter().zip([96, 729, 3_072]) {
            let chain = start(size);
            for rows in pairs(size) {
                for cols in pairs(size) {
                    assert!(!chain.clone().switch(rows, cols), "{rows:?}, {cols:?}");
                }
            }
            let sets = || pairs(size).flat_map(|pair| triples(size).map(move |set| (pair, set)));
            let of_rows = sets().filter(|&(pair, set)| chain.clone().trade_rows(pair, set));
            let of_cols = sets().filter(|&(pair, set)| chain.clone().trade_cols(set, pair));
            assert_eq!((of_rows.count(), of_cols.count()), (trades, trades));
        }
    }

    #[test]
    fn a_proposal_of_three_hands_draws_its_kind_and_then_its_lines() {
        // A board of size 9 has 36 pairs and 84 sets of three lines.
        assert_eq!((PAIRS[1], PAIRS[14]), ([0, 2], [4, 5]));
        assert_eq!(TRIPLES[34], [4, 5, 6]);
        let first = SwitchChain::new(&board_of_nine());

        // Zero is a trade of rows: the rows 0 and 2, the columns 4 to 6.
        let mut rng = Scripted::new([word(0, 8), word(1, 36), word(34, 84)]);
        let mut chain = first.clone();
        assert!(chain.propose(&mut rng));
        assert_eq!(rng.taken(), 3);
        let mut expected = first.clone();
        assert!(expected.trade_rows([0, 2], [4, 5, 6]));
        assert_eq!(chain, expected);

        // One is a trade of columns, whose pair is drawn first as well.
        let diagonal = start(9);
        let mut rng = Scripted::new([word(1, 8), word(1, 36), word(34, 84)]);
        let mut chain = diagonal.clone();
        assert!(chain.propose(&mut rng));
        assert_eq!(rng.taken(), 3);
        let mut expected = diagonal.clone();
        assert!(expected.trade_cols([4, 5, 6], [0, 2]));
        assert_eq!(chain, expected);

        // Every other number is a switch move: the rows 0 and 2 and the
        // columns 4 and 5 hold `P R` above `S P`, which is refused, and a
        // refused proposal takes its three numbers as well.
        let switches: Vec<_> = pairs(9)
            .flat_map(|rows| pairs(9).map(move |cols| (rows, cols)))
            .filter(|&(rows, cols)| first.clone().switch(rows, cols))
            .collect();
        assert_eq!(switches.len(), 73);
        let number = |pair| PAIRS.iter().position(|&other| other == pair).unwrap() as u32;
        for kind in 2..8 {
            let mut rng = Scripted::new([word(kind, 8), word(1, 36), word(14, 36)]);
            let mut chain = first.clone();
            assert!(!chain.propose(&mut rng));
            assert_eq!((rng.taken(), &chain), (3, &first));
            let (rows, cols) = switches[kind as usize];
            let draws = [
                word(kind, 8),
                word(number(rows), 36),
                word(number(cols), 36),
            ];
            assert!(chain.propose(&mut Scripted::new(draws)));
            let mut expected = first.clone();
            assert!(expected.switch(rows, cols));
            assert_eq!(chain, expected);
        }
    }

    /// What tells two boards of one size apart: the places of two hands in
    /// every row.
    type Key = [[u16; LINES]; 2];

    fn key(chain: &SwitchChain) -> Key {
        [chain.rows[0], chain.rows[1]]
    }

    /// The boards that the accepted switch moves of a board lead to, and
    /// those that its accepted trades lead to, once for every move.
    fn neighbours(mut chain: SwitchChain) -> [Vec<SwitchChain>; 2] {
        let size = chain.size();
        let mut found = [Vec::new(), Vec::new()];
        // Every accepted move is taken back by making it again.
        for pair in pairs(size) {
            for cols in pairs(size) {
                if chain.switch(pair, cols) {
                    found[0].push(chain.clone());
                    assert!(chain.switch(pair, cols));
                }
            }
            for places in triples(size) {
                if chain.trade_rows(pair, places) {
                    found[1].push(chain.clone());
                    assert!(chain.trade_rows(pair, places));
                }
                if chain.trade_cols(places, pair) {
                    found[1].push(chain.clone());
                    assert!(chain.trade_cols(places, pair));
                }
            }
        }
        found
    }

    /// The exact distribution of a chain, from the probabilities that
    /// [`SwitchChain::propose`] documents and without calling it.
    struct Exact {
        first: SwitchChain,
        /// The [`neighbours`] of every board that was looked at.
        moves: BTreeMap<Key, [Vec<SwitchChain>; 2]>,
    }

    impl Exact {
        /// The probability of every board that a chain can hold after
        /// `proposals` proposals from the first board, if one proposal in
        /// `trade_one_in` is a trade.
        ///
        /// A proposal makes each of the `p * p` switch moves with the
        /// probability `(c - 1) / (c * p * p)` and each of the `2 * p * t`
        /// trades with `1 / (2 * c * p * t)`, where `c` is `trade_one_in`;
        /// the board stays when the move is not accepted.
        fn after(&mut self, proposals: u32, trade_one_in: u32) -> BTreeMap<Key, f64> {
            let n = f64::from(self.first.size());
            let p = n * (n - 1.0) / 2.0;
            let t = p * (n - 2.0) / 3.0;
            let c = f64::from(trade_one_in);
            let each = [(c - 1.0) / (c * p * p), 1.0 / (2.0 * c * p * t)];
            let mut now = BTreeMap::from([(key(&self.first), (self.first.clone(), 1.0))]);
            for _ in 0..proposals {
                let mut next = BTreeMap::new();
                for (board, (chain, probability)) in now {
                    let moves = self
                        .moves
                        .entry(board)
                        .or_insert_with(|| neighbours(chain.clone()));
                    let mut stays = probability;
                    for (others, each) in moves.iter().zip(each) {
                        for other in others {
                            let entry = next.entry(key(other)).or_insert((other.clone(), 0.0));
                            entry.1 += probability * each;
                            stays -= probability * each;
                        }
                    }
                    next.entry(board).or_insert((chain, 0.0)).1 += stays;
                }
                now = next;
            }
            now.into_iter()
                .map(|(board, (_, probability))| (board, probability))
                .collect()
        }
    }

    // As for two hands, short chains are compared with the probabilities
    // that the documentation promises, which are the same from a board to
    // another as back.

    /// Holds the boards of `draws` chains of two proposals from `first` to
    /// the documented probabilities, and to others that they must not fit.
    fn two_proposals_fit(first: &Solution, draws: u32) {
        let first = SwitchChain::new(first);
        let mut rng = GameRng::new(u64::from(first.size()));
        let mut counts = BTreeMap::new();
        for _ in 0..draws {
            let mut chain = first.clone();
            chain.run(&mut rng, 2);
            *counts.entry(key(&chain)).or_insert(0) += 1;
        }
        let moves = neighbours(first.clone()).map(|others| others.len());
        let mut exact = Exact {
            first,
            moves: BTreeMap::new(),
        };
        let expected = exact.after(2, 4);
        assert!((expected.values().sum::<f64>() - 1.0).abs() < 1e-12);
        let (z, freedom) = fit(&counts, &expected);
        // The first board, those one move away, and all others together.
        assert_eq!(freedom, moves[0] + moves[1] + 1);
        assert!(z.abs() < 4.0, "{z}");
        // One proposal less, and more or fewer trades.
        for (proposals, trade_one_in) in [(1, 4), (2, 3), (2, 5)] {
            let (z, _) = fit(&counts, &exact.after(proposals, trade_one_in));
            assert!(z > 8.0, "{proposals} proposals, one in {trade_one_in}: {z}");
        }
    }

    #[test]
    fn two_proposals_give_the_boards_of_size_6_as_often_as_computed() {
        let first = board(
            THREE,
            &["PRSPRS", "RSRSPP", "RPPSSR", "SPRRPS", "PRSRSP", "SSPPRR"],
        );
        two_proposals_fit(&first, 100_000);
    }

    #[test]
    fn two_proposals_give_the_boards_of_size_9_as_often_as_computed() {
        // Here a move can also be refused because it would put three equal
        // hands into a line, which cannot happen at size 6.
        two_proposals_fit(&board_of_nine(), 300_000);
    }

    /// The rows of a board of size 6, with two bits for every hand and the
    /// column 0 in the lowest bits.
    type Packed = [u16; 6];

    /// The least of the images of a board of size 6 under the 2,304
    /// symmetries that keep the diagonal board, and how many of them give
    /// this image.
    ///
    /// No line of this size can hold three equal hands, so exchanging two
    /// rows or two columns gives a board, as do exchanging rows with columns
    /// and renaming the hands. The diagonal board has the hand `r + c mod 3`
    /// in the row `r` and the column `c`. So it stays the same when `r`
    /// becomes `e * r + a`, `c` becomes `e * c + b` and the hand `h` becomes
    /// `e * h + a + b`, all modulo 3 and with `e` one or minus one; when the
    /// rows and the columns are exchanged, before that; and when two rows or
    /// two columns with the same remainder change places.
    fn least_image(chain: &SwitchChain) -> (Packed, u32) {
        let mut least = ([u16::MAX; 6], 0);
        for symmetry in 0..36 {
            let (transposed, e) = (symmetry % 2 == 1, 1 + symmetry / 2 % 2);
            let (a, b) = (symmetry / 4 % 3, symmetry / 12);
            let mut image = [0; 6];
            for row in 0..6 {
                for col in 0..6 {
                    let hand = if transposed {
                        chain.hand(col, row)
                    } else {
                        chain.hand(row, col)
                    };
                    let to = |line: usize, by: usize| (e * line + by) % 3 + line / 3 * 3;
                    let hand = (e * hand + a + b) % 3;
                    image[to(row, a)] |= (hand as u16) << (2 * to(col, b));
                }
            }
            for exchanged in 0..8 {
                let mut image = image;
                for row in &mut image {
                    for col in (0..3).filter(|col| exchanged >> col & 1 == 1) {
                        // Exchanges the hands of the columns `col` and
                        // `col + 3`.
                        let differ = (*row >> (2 * col) ^ *row >> (2 * col + 6)) & 3;
                        *row ^= differ << (2 * col) | differ << (2 * col + 6);
                    }
                }
                let mut same = 1;
                for row in 0..3 {
                    if image[row] > image[row + 3] {
                        image.swap(row, row + 3);
                    } else if image[row] == image[row + 3] {
                        same *= 2;
                    }
                }
                if image < least.0 {
                    least = (image, 0);
                }
                if image == least.0 {
                    least.1 += same;
                }
            }
        }
        least
    }

    #[test]
    #[ignore = "makes a million moves on boards of size 6, which takes minutes without optimisation"]
    fn the_trades_alone_reach_every_board_of_size_6() {
        // A symmetry that keeps the diagonal board turns a way from there
        // to a board into a way from there to the image of the board. So
        // it is enough to reach one board of every class of images, and a
        // class has as many boards as there are symmetries for each of its
        // images. `guchopa-solver` counts the boards of this size by
        // another method.
        const SYMMETRIES: u32 = 2_304;
        let first = start(6);
        let (image, same) = least_image(&first);
        assert_eq!(same, SYMMETRIES);
        let mut seen = BTreeSet::from([image]);
        let mut open = vec![first];
        let mut boards = 0;
        let mut without_switch = 0;
        while let Some(chain) = open.pop() {
            let class = SYMMETRIES / least_image(&chain).1;
            boards += class;
            let [switches, trades] = neighbours(chain);
            if switches.is_empty() {
                without_switch += class;
            }
            assert!((24..=192).contains(&trades.len()));
            for other in trades {
                if seen.insert(least_image(&other).0) {
                    open.push(other);
                }
            }
        }
        assert_eq!((seen.len(), boards), (16_347, 35_599_500));
        // The switch moves alone do not even leave the diagonal board and
        // its images under all exchanges of rows, of columns and of hands.
        assert_eq!(without_switch, 2_700);
    }
}
