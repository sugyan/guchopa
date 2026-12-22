//! The random numbers of the generator.

use std::convert::Infallible;
use std::fmt;

use rand_chacha::ChaCha20Rng;
use rand_core::{Rng, SeedableRng, TryRng};

/// The random number generator behind a seed: ChaCha with 20 rounds.
///
/// The 256-bit key of the cipher holds the seed in its first eight bytes,
/// least significant byte first, and zeros in the rest. The numbers of a
/// seed are therefore the same on every platform and will stay the same: a
/// test of this crate compares the start of the stream with the published
/// test vector of the cipher.
///
/// The type implements the generator traits of `rand_core`, so it can be
/// passed to [`generate`](crate::generate) and to everything else that
/// takes a generator, and [`Draw`] adds the two ways in which this crate
/// uses random numbers.
///
/// ```
/// use guchopa_generator::{Draw, GameRng};
///
/// let mut rng = GameRng::new(2026);
/// let mut order = [1, 2, 3, 4, 5];
/// rng.shuffle(&mut order);
/// assert!(rng.below(6) < 6);
///
/// // The same seed gives the same numbers.
/// let mut again = GameRng::new(2026);
/// let mut same = [1, 2, 3, 4, 5];
/// again.shuffle(&mut same);
/// assert_eq!(order, same);
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct GameRng(ChaCha20Rng);

impl GameRng {
    /// The generator for `seed`, at the start of its stream.
    pub fn new(seed: u64) -> GameRng {
        let mut key = [0; 32];
        key[..8].copy_from_slice(&seed.to_le_bytes());
        GameRng(ChaCha20Rng::from_seed(key))
    }
}

impl TryRng for GameRng {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        self.0.try_next_u32()
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        self.0.try_next_u64()
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
        self.0.try_fill_bytes(dst)
    }
}

/// Writes the name of the type; the state of the cipher is not shown.
impl fmt::Debug for GameRng {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GameRng").finish_non_exhaustive()
    }
}

/// The two ways in which the generator uses random numbers. Every random
/// number generator has them.
///
/// Both are defined in terms of [`Rng::next_u32`] alone and by this crate
/// alone, so the result of a seed depends neither on the platform nor on
/// the sampling code of another crate.
pub trait Draw {
    /// A number below `n`, each with the same probability.
    ///
    /// A 32-bit random number `x` is multiplied by `n`; the upper 32 bits of
    /// the product are the result. The lower 32 bits tell whether `x` falls
    /// into the part of the range that would make some results more likely
    /// than others, and such an `x` is replaced by the next random number.
    /// A call therefore takes one random number in most cases and never
    /// more than a few: every number is rejected with a probability below
    /// one half.
    ///
    /// # Panics
    ///
    /// Panics if `n` is zero.
    fn below(&mut self, n: u32) -> u32;

    /// Brings `items` into a random order, each order with the same
    /// probability.
    ///
    /// This is the shuffle of Fisher and Yates from the back: the last item
    /// changes places with a random item up to and including itself, then
    /// the item before it, and so on down to the second. A slice of `len`
    /// items takes `len - 1` calls of [`Draw::below`], and none when it has
    /// fewer than two items.
    ///
    /// # Panics
    ///
    /// Panics if the slice has more than `u32::MAX` items.
    fn shuffle<T>(&mut self, items: &mut [T]);
}

impl<R: Rng + ?Sized> Draw for R {
    fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0, "there is no number below zero");
        // The products of the 2^32 random numbers fall into n ranges of
        // 2^32 values each, one range per result, and a range holds either
        // floor(2^32 / n) or one more of them. The extra ones are those
        // whose lower half is below 2^32 mod n.
        let surplus = n.wrapping_neg() % n;
        loop {
            let product = u64::from(self.next_u32()) * u64::from(n);
            // The lower half of the product; the cast cuts the upper half
            // off.
            if product as u32 >= surplus {
                return (product >> 32) as u32;
            }
        }
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            let choices = u32::try_from(last + 1).expect("at most u32::MAX items");
            let other = self.below(choices);
            // `other` is at most `last`, which is an index of the slice.
            items.swap(last, other as usize);
        }
    }
}

/// A number below `n`, each with the same probability, for a bound that may
/// be too large for [`Draw::below`].
///
/// A bound below 2^32 is a call of `below(n)`. For a larger one the number
/// has two parts, which are drawn in this order: an upper part below `h`,
/// where `h` is `n / 2^31` rounded up, and a lower part below 2^31. A number
/// that is not below `n` is replaced by a new one with new parts.
///
/// The parts are independent and each is uniform, so all the `h * 2^31`
/// numbers that they can form have the same probability. The numbers below
/// `n` are among them, and drawing again until one of them comes up keeps
/// their probabilities equal. Fewer than 2^31 of the numbers are too large,
/// so one is replaced with a probability below `1 / h`, which is at most one
/// half.
///
/// The upper part comes from this function as well. It is a single call of
/// `below` unless `n` is above `(2^32 - 1) * 2^31`.
///
/// # Panics
///
/// Panics if `n` is zero.
pub(crate) fn below_wide<R: Rng + ?Sized>(rng: &mut R, n: u64) -> u64 {
    const LOWER: u32 = 1 << 31;
    if let Ok(n) = u32::try_from(n) {
        return rng.below(n).into();
    }
    loop {
        let upper = below_wide(rng, n.div_ceil(LOWER.into()));
        let number = upper * u64::from(LOWER) + u64::from(rng.below(LOWER));
        if number < n {
            return number;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Scripted;

    /// The first four words of the stream of [`GameRng`] for the seeds 0
    /// and 1.
    const SEED_0: [u32; 4] = [0xade0_b876, 0x903d_f1a0, 0xe56a_5d40, 0x28bd_8653];
    const SEED_1: [u32; 4] = [0x7c0a_d3c5, 0x9311_ece1, 0x484f_c878, 0x855a_777d];

    #[test]
    fn the_stream_of_seed_0_starts_with_the_test_vector_of_the_cipher() {
        // The key and the nonce are zero, and the first block of that key
        // stream is published with the cipher: it starts with the bytes
        // 76 b8 e0 ad a0 f1 3d 90 40 5d 6a e5 53 86 bd 28.
        let mut rng = GameRng::new(0);
        let words: [u32; 4] = std::array::from_fn(|_| rng.next_u32());
        assert_eq!(words, SEED_0);
        let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        assert_eq!(
            bytes,
            [
                0x76, 0xb8, 0xe0, 0xad, 0xa0, 0xf1, 0x3d, 0x90, 0x40, 0x5d, 0x6a, 0xe5, 0x53, 0x86,
                0xbd, 0x28
            ]
        );
    }

    #[test]
    fn the_stream_of_seed_1_is_pinned() {
        let mut rng = GameRng::new(1);
        let words: [u32; 4] = std::array::from_fn(|_| rng.next_u32());
        assert_eq!(words, SEED_1);
    }

    #[test]
    fn the_seed_fills_the_key_from_its_lowest_byte() {
        // A seed above 2^32 differs from its lower half, and the highest
        // byte of the seed counts.
        let streams: Vec<u32> = [1, 1 << 32, (1 << 32) + 1, 1 << 56, u64::MAX]
            .into_iter()
            .map(|seed| GameRng::new(seed).next_u32())
            .collect();
        assert_eq!(
            streams,
            [
                SEED_1[0],
                0xb5b8_f3ce,
                0x2143_9f7d,
                0x50b0_a54e,
                0x6bee_a23f
            ]
        );
    }

    #[test]
    fn a_generator_continues_where_its_copy_stopped() {
        let mut rng = GameRng::new(7);
        let first = rng.next_u32();
        let mut copy = rng.clone();
        assert_eq!(rng, copy);
        let second = rng.next_u32();
        assert_ne!(first, second);
        assert_ne!(rng, copy);
        assert_eq!(copy.next_u32(), second);
        assert_eq!(format!("{rng:?}"), "GameRng { .. }");
    }

    #[test]
    fn wider_draws_come_from_the_same_stream() {
        let mut words = GameRng::new(3);
        let (low, high) = (words.next_u32(), words.next_u32());
        assert_eq!(
            GameRng::new(3).next_u64(),
            u64::from(high) << 32 | u64::from(low)
        );
        let mut bytes = [0; 8];
        GameRng::new(3).fill_bytes(&mut bytes);
        assert_eq!(bytes[..4], low.to_le_bytes());
        assert_eq!(bytes[4..], high.to_le_bytes());
    }

    #[test]
    fn below_takes_the_upper_half_of_the_product() {
        // The upper half of six times the number.
        let cases = [
            (0x0000_0001, 0),
            (0x2aaa_aaaa, 0),
            (0x2aaa_aaac, 1),
            (0x7fff_ffff, 2),
            (0x8000_0001, 3),
            (0xd555_5555, 4),
            (0xd555_5556, 5),
            (0xffff_ffff, 5),
        ];
        for (word, expected) in cases {
            let mut rng = Scripted::new([word]);
            assert_eq!(rng.below(6), expected, "{word:#x}");
            assert_eq!(rng.taken(), 1);
        }
    }

    #[test]
    fn below_rejects_the_numbers_that_would_favour_a_result() {
        // 2^32 = 6 * 715_827_882 + 4, so four of the six results would get
        // one number more than the others. The four numbers whose product
        // has a lower half below 4 are rejected: the lower half is 0 for
        // the first and the third of them and 2 for the others.
        for rejected in [0, 0x2aaa_aaab, 0x8000_0000, 0xaaaa_aaab] {
            let mut rng = Scripted::new([rejected, 0x8000_0001]);
            assert_eq!(rng.below(6), 3, "{rejected:#x}");
            assert_eq!(rng.taken(), 2);
        }
        let mut rng = Scripted::new([0, 0xaaaa_aaab, 0xffff_ffff]);
        assert_eq!(rng.below(6), 5);
        assert_eq!(rng.taken(), 3);
    }

    #[test]
    fn below_accepts_every_number_for_a_power_of_two() {
        for n in [1, 2, 4, 1 << 16, 1 << 31] {
            for word in [0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff] {
                let mut rng = Scripted::new([word]);
                let expected = (u64::from(word) * u64::from(n)) >> 32;
                assert_eq!(u64::from(rng.below(n)), expected);
                assert_eq!(rng.taken(), 1);
            }
        }
    }

    #[test]
    fn below_gives_every_result_equally_often_on_a_small_scale() {
        // The same computation with 8-bit numbers can be checked in full:
        // of the 256 numbers, those with a lower half below 256 mod n are
        // rejected, and every result keeps floor(256 / n) numbers.
        for n in 1..=255_u32 {
            let surplus = (256 - n) % n;
            let mut kept = vec![0; n as usize];
            for word in 0..256_u32 {
                let product = word * n;
                if product % 256 >= surplus {
                    kept[(product / 256) as usize] += 1;
                }
            }
            assert!(kept.iter().all(|&count| count == 256 / n), "n = {n}");
        }
    }

    #[test]
    fn below_stays_below_its_bound_and_reaches_every_number() {
        let mut rng = GameRng::new(11);
        for n in [1, 2, 3, 5, 6, 14, 34, 90, 1_000] {
            let mut seen = vec![false; n as usize];
            for _ in 0..n * 40 {
                seen[rng.below(n) as usize] = true;
            }
            assert!(seen.iter().all(|&seen| seen), "n = {n}");
        }
        assert!(rng.below(u32::MAX) < u32::MAX);
    }

    #[test]
    fn below_is_uniform_in_a_chi_square_test() {
        // 60,000 draws below 6: every result is expected 10,000 times. With
        // 5 degrees of freedom, a chi-square above 20.5 has a probability
        // of one in a thousand; the seed is fixed, so the test cannot
        // flicker.
        let mut rng = GameRng::new(5);
        let mut counts = [0_i64; 6];
        for _ in 0..60_000 {
            counts[rng.below(6) as usize] += 1;
        }
        let expected = 10_000;
        let squares: i64 = counts.iter().map(|count| (count - expected).pow(2)).sum();
        // chi-square = squares / expected
        assert!(squares * 10 <= 205 * expected, "{counts:?}");
    }

    #[test]
    #[should_panic(expected = "there is no number below zero")]
    fn below_zero_panics() {
        GameRng::new(0).below(0);
    }

    #[test]
    fn a_wide_bound_that_fits_is_a_single_draw() {
        for n in [1, 6, 1 << 31, u32::MAX] {
            let mut rng = GameRng::new(12);
            let mut same = rng.clone();
            for _ in 0..20 {
                assert_eq!(below_wide(&mut rng, n.into()), u64::from(same.below(n)));
            }
            assert_eq!(rng, same);
        }
    }

    #[test]
    fn a_wide_number_has_an_upper_and_a_lower_part() {
        // The bound is 5 * 2^31 - 3, so the upper part is below 5 and the
        // lower one is the upper 31 bits of a random number. The words
        // 0x3333_3334 and 0xcccc_cccd are the first that give 1 and 4.
        let n = (5 << 31) - 3;
        let mut rng = Scripted::new([0x3333_3334, 0x0000_000f]);
        assert_eq!(below_wide(&mut rng, n), (1 << 31) + 7);
        assert_eq!(rng.taken(), 2);
        // The largest number below the bound, and the one after it, which
        // is replaced in both parts.
        let mut rng = Scripted::new([0xcccc_cccd, 0xffff_fff8]);
        assert_eq!(below_wide(&mut rng, n), n - 1);
        let mut rng = Scripted::new([0xcccc_cccd, 0xffff_fffa, 0x3333_3334, 0x0000_0002]);
        assert_eq!(below_wide(&mut rng, n), (1 << 31) + 1);
        assert_eq!(rng.taken(), 4);
    }

    #[test]
    fn a_wide_number_can_be_as_large_as_64_bits() {
        // The upper part is below 2^33 here and has two parts itself.
        let mut rng = Scripted::new([0xffff_ffff, 0xffff_ffff, 0xffff_fffc]);
        assert_eq!(below_wide(&mut rng, u64::MAX), u64::MAX - 1);
        let mut rng = Scripted::new([u32::MAX, u32::MAX, u32::MAX, 0, 0, 0x0000_0002]);
        assert_eq!(below_wide(&mut rng, u64::MAX), 1);
        assert_eq!(rng.taken(), 6);
        assert_eq!(below_wide(&mut Scripted::new([0, 0]), 1 << 32), 0);
    }

    #[test]
    fn every_wide_number_comes_up_equally_often_on_a_small_scale() {
        // The same with a lower part below 8 instead of 2^31 can be checked
        // in full: every number below the bound is formed by one pair of
        // parts, and more than half of the pairs form one.
        for n in 9_u32..=200 {
            let upper = 0..n.div_ceil(8);
            let pairs = upper.flat_map(|upper| (0..8).map(move |lower| upper * 8 + lower));
            let kept: Vec<u32> = pairs.clone().filter(|&number| number < n).collect();
            assert!(kept.iter().copied().eq(0..n));
            assert!(2 * kept.len() > pairs.count());
        }
    }

    #[test]
    fn wide_numbers_are_uniform_in_a_chi_square_test() {
        // 65,000 numbers below 13 * 2^30, sorted by the thirteen ranges of
        // 2^30 numbers. The bound is 6.5 * 2^31, so one number in fourteen
        // is replaced. With 12 degrees of freedom, a chi-square
        // above 32.9 has a probability of one in a thousand.
        let mut rng = GameRng::new(13);
        let draws = 65_000;
        let mut counts = [0_i64; 13];
        for _ in 0..draws {
            counts[(below_wide(&mut rng, 13 << 30) >> 30) as usize] += 1;
        }
        let expected = draws / 13;
        let squares: i64 = counts.iter().map(|count| (count - expected).pow(2)).sum();
        assert!(squares * 10 <= 329 * expected, "{counts:?}");
    }

    #[test]
    fn shuffle_swaps_from_the_back() {
        // Four items take three numbers: below 4, below 3 and below 2. The
        // script gives 1, 2 and 0.
        let mut rng = Scripted::new([0x4000_0000, 0xc000_0000, 0x7fff_ffff]);
        let mut items = ['a', 'b', 'c', 'd'];
        rng.shuffle(&mut items);
        // d and b change places, then c stays, then b (now d) and a.
        assert_eq!(items, ['d', 'a', 'c', 'b']);
        assert_eq!(rng.taken(), 3);
    }

    #[test]
    fn shuffle_leaves_short_slices_alone() {
        let mut rng = Scripted::new([]);
        let mut none: [u8; 0] = [];
        rng.shuffle(&mut none);
        let mut one = [9];
        rng.shuffle(&mut one);
        assert_eq!(one, [9]);
        assert_eq!(rng.taken(), 0);
    }

    #[test]
    fn shuffle_gives_every_order_equally_often() {
        // The 24 orders of four items, 24,000 shuffles: 1,000 expected
        // each. With 23 degrees of freedom, a chi-square above 49.7 has a
        // probability of one in a thousand.
        let mut rng = GameRng::new(4);
        let mut counts = std::collections::BTreeMap::new();
        for _ in 0..24_000 {
            let mut items = [0, 1, 2, 3];
            rng.shuffle(&mut items);
            *counts.entry(items).or_insert(0_i64) += 1;
        }
        assert_eq!(counts.len(), 24);
        let expected = 1_000;
        let squares: i64 = counts.values().map(|count| (count - expected).pow(2)).sum();
        assert!(squares * 10 <= 497 * expected, "{counts:?}");
    }

    #[test]
    fn a_seed_gives_the_same_shuffle_every_time() {
        let mut items: Vec<u32> = (0..10).collect();
        GameRng::new(1).shuffle(&mut items);
        assert_eq!(items, [0, 8, 6, 7, 1, 9, 3, 2, 5, 4]);
    }

    #[test]
    fn the_helpers_work_through_a_reference_to_any_generator() {
        fn draw(rng: &mut dyn Rng) -> u32 {
            rng.below(10)
        }
        let mut rng = GameRng::new(8);
        let expected = rng.clone().below(10);
        assert_eq!(draw(&mut rng), expected);
    }
}
