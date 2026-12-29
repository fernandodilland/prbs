/// One of the usual test patterns.
///
/// All of them repeat after 2ⁿ − 1 bits, and in that time they have every group of n bits
/// except one. They are the ones of clause 5 of ITU-T O.150, except [`Pattern::PRBS7`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pattern {
    /// Each bit is the exclusive or of the ones that were this many bits before...
    pub(crate) stages: u32,
    /// ...and this many.
    pub(crate) tap: u32,
    pub(crate) inverted: bool,
}

impl Pattern {
    /// x⁷ + x⁶ + 1. It is not in ITU-T O.150, but nearly all the test equipment has it.
    pub const PRBS7: Self = Self::new(7, 6, false);
    /// x⁹ + x⁵ + 1.
    pub const PRBS9: Self = Self::new(9, 5, false);
    /// x¹¹ + x⁹ + 1.
    pub const PRBS11: Self = Self::new(11, 9, false);
    /// x¹⁵ + x¹⁴ + 1, inverted.
    pub const PRBS15: Self = Self::new(15, 14, true);
    /// x²⁰ + x³ + 1, of clause 5.4. That of clause 5.5, which has x²⁰ + x¹⁷ + 1 and never has
    /// more than 14 zeros together, is not here.
    pub const PRBS20: Self = Self::new(20, 3, false);
    /// x²³ + x¹⁸ + 1, inverted.
    pub const PRBS23: Self = Self::new(23, 18, true);
    /// x²⁹ + x²⁷ + 1, inverted.
    pub const PRBS29: Self = Self::new(29, 27, true);
    /// x³¹ + x²⁸ + 1, inverted.
    pub const PRBS31: Self = Self::new(31, 28, true);

    /// All the patterns, from the shortest to the longest.
    pub const ALL: [Self; 8] = [
        Self::PRBS7,
        Self::PRBS9,
        Self::PRBS11,
        Self::PRBS15,
        Self::PRBS20,
        Self::PRBS23,
        Self::PRBS29,
        Self::PRBS31,
    ];

    const fn new(stages: u32, tap: u32, inverted: bool) -> Self {
        Self {
            stages,
            tap,
            inverted,
        }
    }

    /// The same pattern with all the bits the other way round, for the equipment that does not
    /// invert those that the recommendation inverts.
    #[must_use]
    pub const fn inverse(self) -> Self {
        Self {
            inverted: !self.inverted,
            ..self
        }
    }

    /// After how many bits it repeats.
    #[must_use]
    pub const fn period(self) -> u64 {
        (1 << self.stages) - 1
    }

    /// The bits of a register, all of them one.
    pub(crate) const fn mask(self) -> u32 {
        (1 << self.stages) - 1
    }
}
