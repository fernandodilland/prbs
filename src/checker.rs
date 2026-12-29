use crate::{Count, Generator, Pattern};

/// So many bits in a row that follow the pattern cannot be by chance.
const ENOUGH: u32 = 64;
/// The pattern is lost if a quarter of the bits of a window are wrong.
const WINDOW: u32 = 4096;

/// Compares what arrives with a [`Pattern`], from any point of it, and counts the errors.
///
/// It looks at the bits that arrive only to find the place. From there on it makes the pattern
/// on its own, so one wrong bit is one error. If some bits are lost or repeated, it finds the
/// new place, and does not count as errors the bits that were out of place.
///
/// That is exact if nothing else fails. An error just after the lost bits makes it take longer to
/// be sure, and what was out of place before that error stays in the count.
///
/// It needs about 100 bits in a row without errors to start. The pattern is lost if a quarter of
/// the last 4096 bits are wrong, and then those are not counted, because it is not known when it
/// happened. ITU-T O.150 says a fifth of the bits of one second, but here there is no clock.
///
/// ```
/// use prbs::{Checker, Generator, Pattern, State};
///
/// let mut bytes = [0; 1000];
/// Generator::new(Pattern::PRBS15).fill(&mut bytes);
/// bytes[500] ^= 0b0010_0000;
///
/// let mut checker = Checker::new(Pattern::PRBS15);
/// checker.push(&bytes[123..]);
///
/// assert_eq!(checker.state(), State::Locked);
/// assert_eq!(checker.count().errors, 1);
/// ```
#[derive(Debug, Clone)]
pub struct Checker {
    pattern: Pattern,
    /// What has to arrive, if the place is known.
    expected: Option<Generator>,
    /// The last bits.
    received: u64,
    /// How many of the last bits follow from the ones before them.
    run: u32,
    /// If they do it when they are inverted.
    inverted: bool,
    /// Which of the last bits were errors.
    wrong: u128,
    window: Window,
    count: Count,
}

#[derive(Debug, Clone, Copy, Default)]
struct Window {
    bits: u32,
    errors: u32,
}

/// If a [`Checker`] has found the pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// Not yet, or it was lost. Nothing is counted.
    Searching,
    /// It has.
    Locked,
    /// It has, but all the bits arrive the other way round. Two wires can be swapped, or the
    /// other side does not invert the pattern as the recommendation says.
    Inverted,
}

impl Checker {
    /// Starts to look for a pattern.
    #[must_use]
    pub const fn new(pattern: Pattern) -> Self {
        Self {
            pattern,
            expected: None,
            received: 0,
            run: 0,
            inverted: false,
            wrong: 0,
            window: Window { bits: 0, errors: 0 },
            count: Count {
                bits: 0,
                errors: 0,
                skipped: 0,
                slips: 0,
                losses: 0,
            },
        }
    }

    /// The next bytes that arrived. The first bit is the highest of the first byte, but they
    /// do not have to be aligned with those that were sent.
    pub fn push(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks();
        for word in words {
            self.step(u32::from_be_bytes(*word), 32);
        }
        for byte in rest {
            self.step(u32::from(*byte), 8);
        }
    }

    /// The next bit that arrived.
    pub fn push_bit(&mut self, bit: bool) {
        self.step(u32::from(bit), 1);
    }

    /// What it has counted so far.
    #[must_use]
    pub const fn count(&self) -> Count {
        self.count
    }

    /// If it has found the pattern.
    #[must_use]
    pub fn state(&self) -> State {
        match &self.expected {
            None => State::Searching,
            Some(expected) if *expected.pattern() == self.pattern => State::Locked,
            Some(_) => State::Inverted,
        }
    }

    fn step(&mut self, bits: u32, width: u32) {
        self.follow(bits, width);
        let Some(expected) = &mut self.expected else {
            self.count.skipped += u64::from(width);
            if let Some(found) = self.find() {
                self.expected = Some(found);
                self.window = Window::default();
                self.wrong = 0;
            }
            return;
        };
        let wrong = expected.bits(width) ^ bits;
        self.wrong = self.wrong << width | u128::from(wrong);
        self.count.bits += u64::from(width);
        self.count.errors += u64::from(wrong.count_ones());
        self.window.bits += width;
        self.window.errors += wrong.count_ones();
        self.correct_slip();
        if self.window.bits >= WINDOW {
            if self.window.errors >= WINDOW / 4 {
                self.lose();
            }
            self.window = Window::default();
        }
    }

    /// Updates how many of the last bits follow from the ones before them.
    fn follow(&mut self, bits: u32, width: u32) {
        let Pattern { stages, tap, .. } = self.pattern;
        self.received = self.received << width | u64::from(bits);
        let differ = self.received ^ self.received >> tap ^ self.received >> stages;
        let inverted = differ & 1 == 1;
        let same = if inverted { !differ } else { differ }
            .trailing_zeros()
            .min(width);
        if same == width && inverted == self.inverted {
            self.run = self.run.saturating_add(width);
        } else {
            self.run = same;
            self.inverted = inverted;
        }
    }

    /// The pattern from the place where the last bits are, if they follow it.
    #[allow(clippy::cast_possible_truncation)] // Only the last ones are needed.
    fn find(&self) -> Option<Generator> {
        let last = self.received as u32 & self.pattern.mask();
        let last = if self.inverted {
            last ^ self.pattern.mask()
        } else {
            last
        };
        // A line that is always zero or one also follows from itself.
        if self.run < ENOUGH || last == 0 {
            return None;
        }
        Some(Generator::after(
            Pattern {
                inverted: self.inverted,
                ..self.pattern
            },
            last,
        ))
    }

    /// If the last bits follow the pattern, but from another place.
    fn correct_slip(&mut self) {
        let same = self
            .expected
            .as_ref()
            .is_some_and(|old| old.pattern().inverted == self.inverted);
        if same && self.wrong & u128::from(self.pattern.mask()) == 0 {
            return;
        }
        let Some(found) = self.find() else {
            return;
        };
        // They were right, only in another place.
        let right = (self.run + self.pattern.stages).min(127);
        let mistaken = (self.wrong & ((1 << right) - 1)).count_ones();
        self.count.errors -= u64::from(mistaken);
        self.window.errors = self.window.errors.saturating_sub(mistaken);
        self.count.slips += 1;
        self.wrong = 0;
        self.expected = Some(found);
    }

    /// Where it was lost is not known, so the whole window is not counted.
    fn lose(&mut self) {
        self.count.bits -= u64::from(self.window.bits);
        self.count.errors -= u64::from(self.window.errors);
        self.count.skipped += u64::from(self.window.bits);
        self.count.losses += 1;
        self.expected = None;
    }
}
