//! Helpers shared by the unit tests of this crate.

/// A linear congruential generator. It is good enough to scatter clues and
/// gives the same numbers on every platform.
pub(crate) struct Lcg(pub(crate) u64);

impl Lcg {
    /// A number below `bound`, which must not be zero.
    pub(crate) fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }
}
