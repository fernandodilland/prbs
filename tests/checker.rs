//! The checker, with errors that are known.

use prbs::{Checker, Generator, Pattern, State};
use proptest::prelude::*;
use rand::rngs::SmallRng;
use rand::{RngExt, SeedableRng};

/// The bits from this place of the pattern.
fn sequence(pattern: Pattern, start: u64, length: usize) -> Vec<bool> {
    let mut generator = Generator::new(pattern);
    generator.advance(start);
    generator.take(length).collect()
}

/// In whole bytes if it is possible, and the last ones one by one.
fn check(checker: &mut Checker, bits: &[bool]) {
    let before = checker.count();
    let (bytes, rest) = bits.as_chunks::<8>();
    let byte = |bits: &[bool; 8]| bits.iter().fold(0, |byte, bit| byte << 1 | u8::from(*bit));
    checker.push(&bytes.iter().map(byte).collect::<Vec<_>>());
    for bit in rest {
        checker.push_bit(*bit);
    }
    let after = checker.count();
    let total = |count: prbs::Count| count.bits + count.skipped;
    assert_eq!(total(after) - total(before), bits.len() as u64);
}

fn checked(pattern: Pattern, bits: &[bool]) -> Checker {
    let mut checker = Checker::new(pattern);
    check(&mut checker, bits);
    checker
}

/// Changes some bits, and gives where.
fn damage(bits: &mut [bool], rate: f64, seed: u64) -> Vec<usize> {
    let mut random = SmallRng::seed_from_u64(seed);
    let wrong: Vec<_> = (0..bits.len())
        .filter(|_| random.random_bool(rate))
        .collect();
    for index in &wrong {
        bits[*index] ^= true;
    }
    wrong
}

fn after(wrong: &[usize], first: u64) -> u64 {
    wrong.iter().filter(|index| **index as u64 >= first).count() as u64
}

fn slips(pattern: Pattern, start: u64, first: usize, slip: i64, inverse: bool) {
    let other = start + first as u64 + 1000 * pattern.period();
    let mut bits = sequence(pattern, start, first);
    let next = if inverse { pattern.inverse() } else { pattern };
    bits.extend(sequence(
        next,
        other.checked_add_signed(slip).unwrap(),
        5000,
    ));
    let mut one_by_one = Checker::new(pattern);
    for bit in &bits {
        one_by_one.push_bit(*bit);
    }
    for count in [checked(pattern, &bits).count(), one_by_one.count()] {
        assert_eq!((count.errors, count.slips, count.losses), (0, 1, 0));
        assert!(count.skipped <= 128);
    }
}

/// The last bits before being sure are the same in the old place and in the new one.
#[test]
fn slips_to_a_place_that_looks_the_same() {
    slips(Pattern::PRBS9, 752_105, 6425, -93, true);
    for start in 0..Pattern::PRBS9.period() {
        slips(Pattern::PRBS9, start, 1000, -93, true);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    #[test]
    fn counts_each_error_once(
        index in 0..8_usize,
        start in any::<u64>(),
        length in 3000..20_000_usize,
        rate in prop_oneof![Just(0.0), Just(0.001), Just(0.01), Just(0.1)],
        inverse in any::<bool>(),
        seed in any::<u64>(),
    ) {
        let pattern = Pattern::ALL[index];
        let sent = if inverse { pattern.inverse() } else { pattern };
        let mut bits = sequence(sent, start, length);
        // The first ones are right, so it always finds the place.
        let wrong: Vec<_> = damage(&mut bits[200..], rate, seed).iter().map(|i| i + 200).collect();
        let checker = checked(pattern, &bits);
        let count = checker.count();
        prop_assert_eq!(checker.state(), if inverse { State::Inverted } else { State::Locked });
        prop_assert_eq!(count.errors, after(&wrong, count.skipped));
        prop_assert_eq!((count.slips, count.losses), (0, 0));
        // The bits to know the place, those to be sure, and at most a word of each.
        prop_assert!(count.skipped <= 32 + 64 + 32);
    }

    #[test]
    fn lost_bits_are_not_errors(
        index in 0..8_usize,
        start in 0..1_000_000_u64,
        first in 200..10_000_usize,
        slip in prop_oneof![-100..0_i64, 1..100_i64],
        inverse in any::<bool>(),
    ) {
        slips(Pattern::ALL[index], start, first, slip, inverse);
    }
}

#[test]
fn follows_a_very_bad_line() {
    for pattern in Pattern::ALL {
        let mut bits = sequence(pattern, 5, 1000);
        let clean = bits.len();
        bits.extend(sequence(pattern, 5 + clean as u64, 1_000_000));
        let wrong: Vec<_> = damage(&mut bits[clean..], 0.18, 7)
            .iter()
            .map(|i| i + clean)
            .collect();
        let count = checked(pattern, &bits).count();
        assert_eq!(
            (count.errors, count.losses, count.slips),
            (after(&wrong, 0), 0, 0)
        );
    }
}

#[test]
fn follows_a_line_that_loses_bits_all_the_time() {
    for pattern in Pattern::ALL {
        let mut generator = Generator::new(pattern);
        let mut bits: Vec<_> = generator.by_ref().take(500).collect();
        for _ in 0..1000 {
            generator.advance(5);
            bits.extend(generator.by_ref().take(150));
        }
        let count = checked(pattern, &bits).count();
        assert_eq!((count.errors, count.slips, count.losses), (0, 1000, 0));
    }
}

#[test]
fn finds_it_on_a_bad_line() {
    for pattern in Pattern::ALL {
        let mut bits = sequence(pattern, 5, 300_000);
        let wrong = damage(&mut bits, 0.07, 3);
        let checker = checked(pattern, &bits);
        let count = checker.count();
        assert_eq!(checker.state(), State::Locked);
        assert_eq!(count.errors, after(&wrong, count.skipped));
    }
}

/// Signals that are not the pattern.
fn others() -> Vec<Vec<bool>> {
    let mut random = SmallRng::seed_from_u64(1);
    let mut signals = vec![(0..1_000_000).map(|_| random.random_bool(0.5)).collect()];
    for length in 1..=8 {
        for word in 0..1_u32 << length {
            signals.push(
                (0..3000)
                    .map(|index| word >> (index % length) & 1 == 1)
                    .collect(),
            );
        }
    }
    // Always the same, except for a few bits.
    for value in [false, true] {
        signals.push(
            (0..100_000)
                .map(|_| random.random_bool(0.01) != value)
                .collect(),
        );
    }
    signals
}

#[test]
fn never_locks_on_something_else() {
    for pattern in Pattern::ALL {
        let mut wrong_pattern: Vec<_> = Pattern::ALL
            .into_iter()
            .filter(|other| *other != pattern)
            .map(|other| sequence(other, 0, 100_000))
            .collect();
        wrong_pattern.extend(others());
        for signal in wrong_pattern {
            let checker = checked(pattern, &signal);
            assert_eq!(
                (checker.state(), checker.count().bits),
                (State::Searching, 0)
            );
            assert_eq!(
                (checker.count().rate(), checker.count().upper_bound(0.5)),
                (None, 1.0)
            );
        }
    }
}

#[test]
fn says_when_it_is_lost() {
    for pattern in Pattern::ALL {
        for signal in others() {
            let mut checker = checked(pattern, &sequence(pattern, 0, 10_000));
            let before = checker.count();
            assert_eq!((before.errors, before.losses), (0, 0));
            // At most, two windows until it is sure.
            check(&mut checker, &signal[..signal.len().min(20_000)]);
            check(&mut checker, &signal[..signal.len().min(20_000)]);
            check(&mut checker, &signal[..signal.len().min(20_000)]);
            let lost = checker.count();
            assert_eq!(
                (checker.state(), lost.losses, lost.slips),
                (State::Searching, 1, 0)
            );
            assert!(
                lost.bits <= before.bits + 4096 && lost.errors <= 1024,
                "{lost:?}"
            );
            check(&mut checker, &sequence(pattern, 777, 10_000));
            assert_eq!(checker.state(), State::Locked);
            assert_eq!(checker.count().errors, lost.errors);
        }
    }
}
