use crate::Pattern;

/// Makes the bits of a [`Pattern`], without end.
///
/// It is an iterator of bits, and [`Generator::fill`] makes whole bytes.
///
/// ```
/// use prbs::{Generator, Pattern};
///
/// let mut bytes = [0; 4];
/// Generator::new(Pattern::PRBS9).fill(&mut bytes);
///
/// // ITU-T O.150 says that this one starts with nine ones.
/// assert_eq!(bytes, [0b1111_1111, 0b1000_0011, 0b1101_1111, 0b0001_0111]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generator {
    pattern: Pattern,
    /// The next bits, before inverting them. The first one is the highest.
    next: u32,
}

impl Generator {
    /// Starts with a register full of ones, so the first bits are ones, or zeros if the
    /// pattern is inverted.
    #[must_use]
    pub const fn new(pattern: Pattern) -> Self {
        Self {
            pattern,
            next: pattern.mask(),
        }
    }

    pub(crate) const fn pattern(&self) -> &Pattern {
        &self.pattern
    }

    /// Continues from these bits, which cannot be all zeros.
    pub(crate) fn after(pattern: Pattern, last: u32) -> Self {
        let mut generator = Self {
            pattern,
            next: last,
        };
        generator.bits(pattern.stages);
        generator
    }

    /// Fills the bytes with the next bits. The first bit is the highest of the first byte.
    pub fn fill(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            *byte = self.bits(8).to_be_bytes()[3];
        }
    }

    /// Jumps over this many bits, which takes the same time for one as for a billion.
    ///
    /// ```
    /// use prbs::{Generator, Pattern};
    ///
    /// let mut generator = Generator::new(Pattern::PRBS31);
    /// generator.advance(Pattern::PRBS31.period());
    /// assert_eq!(generator, Generator::new(Pattern::PRBS31));
    /// ```
    pub fn advance(&mut self, bits: u64) {
        // The register after `i` bits is xⁱ, so it is a sum of the first ones.
        let mut power = power_of_x(bits, self.pattern);
        let (mut step, mut sum) = (self.clone(), 0);
        while power != 0 {
            if power & 1 == 1 {
                sum ^= step.next;
            }
            step.bits(1);
            power >>= 1;
        }
        self.next = sum;
    }

    /// The next bits, 32 at most. The first one is the highest.
    pub(crate) fn bits(&mut self, count: u32) -> u32 {
        let Pattern {
            stages,
            tap,
            inverted,
        } = self.pattern;
        let mut bits = 0;
        let mut left = count;
        while left > 0 {
            // The new ones only need those that are already in the register.
            let now = left.min(tap);
            let first = self.next >> (stages - now);
            let new = (first ^ (self.next >> (tap - now))) & ((1 << now) - 1);
            self.next = (self.next << now | new) & self.pattern.mask();
            bits = bits << now | first;
            left -= now;
        }
        if inverted {
            bits ^ u32::MAX >> (32 - count)
        } else {
            bits
        }
    }
}

impl Iterator for Generator {
    type Item = bool;

    fn next(&mut self) -> Option<bool> {
        Some(self.bits(1) == 1)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (usize::MAX, None)
    }
}

/// xⁿ in the field of two elements, modulo the polynomial of the pattern.
fn power_of_x(mut exponent: u64, pattern: Pattern) -> u32 {
    let times = |mut a: u32, mut b: u32| {
        let mut product = 0;
        while b != 0 {
            if b & 1 == 1 {
                product ^= a;
            }
            a <<= 1;
            if a >> pattern.stages == 1 {
                a ^= 1 << pattern.stages | 1 << (pattern.stages - pattern.tap) | 1;
            }
            b >>= 1;
        }
        product
    };
    let (mut power, mut square) = (1, 2);
    while exponent != 0 {
        if exponent & 1 == 1 {
            power = times(power, square);
        }
        square = times(square, square);
        exponent >>= 1;
    }
    power
}
