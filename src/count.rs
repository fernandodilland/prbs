use libm::{cbrt, lgamma, log, sqrt};

/// What a [`Checker`](crate::Checker) has seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Count {
    /// The bits that were compared.
    pub bits: u64,
    /// How many of them were wrong.
    pub errors: u64,
    /// The bits that were not compared, because it was still looking for the pattern.
    pub skipped: u64,
    /// How many times some bits were lost or repeated, and the pattern went on from another
    /// place.
    pub slips: u64,
    /// How many times the pattern was lost.
    pub losses: u64,
}

impl Count {
    /// The errors per bit, or `None` if no bit was compared.
    #[must_use]
    pub fn rate(&self) -> Option<f64> {
        (self.bits > 0).then(|| float(self.errors) / float(self.bits))
    }

    /// The highest error rate that this result allows, with a confidence such as 0.95.
    ///
    /// Without errors, the rate is not zero: it is only too low to have seen one. If no bit was
    /// compared, or the confidence is 1, it is 1.
    ///
    /// It is the limit for a Poisson distribution ([Garwood, 1936]), which is the usual one for
    /// this. The exact one, of Clopper and Pearson, is nearly the same with low rates, and a bit
    /// lower with high ones.
    ///
    /// ```
    /// use prbs::{Checker, Generator, Pattern};
    ///
    /// let mut bytes = [0; 125_000];
    /// Generator::new(Pattern::PRBS31).fill(&mut bytes);
    /// let mut checker = Checker::new(Pattern::PRBS31);
    /// checker.push(&bytes);
    ///
    /// let count = checker.count();
    /// assert_eq!(count.rate(), Some(0.0));
    /// // A million bits without errors only say that there are fewer than 3 in each million.
    /// assert!((count.upper_bound(0.95) - 3.0e-6).abs() < 0.01e-6);
    /// ```
    ///
    /// [Garwood, 1936]: https://doi.org/10.1093/biomet/28.3-4.437
    #[must_use]
    pub fn upper_bound(&self, confidence: f64) -> f64 {
        if confidence <= 0.0 {
            return 0.0;
        }
        if self.bits == 0 || confidence >= 1.0 || confidence.is_nan() {
            return 1.0;
        }
        (highest_mean(self.errors, 1.0 - confidence) / float(self.bits)).min(1.0)
    }
}

/// The mean with which a Poisson distribution gives this many or fewer with this probability.
fn highest_mean(count: u64, probability: f64) -> f64 {
    const MANY: u64 = 1_000_000;
    if count > MANY {
        // Wilson and Hilferty, 1931, <https://doi.org/10.1073/pnas.17.12.684>: the cube root is
        // nearly normal. The deviation is the same for any count, so it comes from one that can
        // be solved.
        let (few, many) = (float(MANY + 1), float(count) + 1.0);
        let center = |shape: f64| 1.0 - 1.0 / (9.0 * shape);
        let deviation = (cbrt(highest_mean(MANY, probability) / few) - center(few)) * sqrt(few);
        let root = center(many) + deviation / sqrt(many);
        return many * root * root * root;
    }
    let (count, target) = (float(count), log(probability));
    let factorial = lgamma(count + 1.0);
    // The logarithm of the probability is concave, so Newton's method always arrives.
    let mut mean = count + 1.0;
    for _ in 0..50 {
        // The sum of all the terms, divided by the last one.
        let (mut sum, mut term, mut k) = (1.0, 1.0, count);
        while k > 0.0 && term > sum * 1e-17 {
            term *= k / mean;
            sum += term;
            k -= 1.0;
        }
        let logarithm = count * log(mean) - mean - factorial + log(sum);
        let step = (logarithm - target) * sum;
        mean = (mean + step).max(mean / 2.0);
        if step.abs() <= mean * 1e-14 {
            break;
        }
    }
    mean
}

#[allow(clippy::cast_precision_loss)] // It only matters over 2⁵³, and there not much.
fn float(number: u64) -> f64 {
    number as f64
}
