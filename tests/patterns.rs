//! The patterns, next to a shift register written as ITU-T O.150 describes it.

use prbs::{Generator, Pattern};
use proptest::prelude::*;

/// Number of stages, the other stage that is added, and if the signal is inverted.
const REGISTERS: [(usize, usize, bool); 8] = [
    (7, 6, false),
    (9, 5, false),
    (11, 9, false),
    (15, 14, true),
    (20, 3, false),
    (23, 18, true),
    (29, 27, true),
    (31, 28, true),
];

/// "The outputs are added in a modulo-two addition stage, and the result is fed back to the
/// input of the first stage", from a register with all its stages at one.
fn shift_register((stages, tap, inverted): (usize, usize, bool), length: usize) -> Vec<bool> {
    let mut register = vec![true; stages];
    let mut output = Vec::new();
    for _ in 0..length {
        let last = register[stages - 1];
        output.push(last != inverted);
        let sum = register[tap - 1] != last;
        register.rotate_right(1);
        register[0] = sum;
    }
    output
}

fn bits(bytes: &[u8]) -> Vec<bool> {
    bytes
        .iter()
        .flat_map(|byte| (0..8).rev().map(move |bit| byte >> bit & 1 == 1))
        .collect()
}

#[test]
fn same_as_the_shift_register() {
    for (pattern, register) in Pattern::ALL.into_iter().zip(REGISTERS) {
        let expected = shift_register(register, 8000);
        let one_by_one: Vec<_> = Generator::new(pattern).take(8000).collect();
        assert_eq!(one_by_one, expected, "{pattern:?}");
        let mut bytes = [0; 1000];
        Generator::new(pattern).fill(&mut bytes);
        assert_eq!(bits(&bytes), expected, "{pattern:?}");
        Generator::new(pattern.inverse()).fill(&mut bytes);
        assert!(
            bits(&bytes).iter().zip(&expected).all(|(a, b)| a != b),
            "{pattern:?}"
        );
    }
}

/// Calculated with another program, without inverting, after the first ones.
#[test]
fn known_bytes() {
    let known = [
        (Pattern::PRBS7, 0x020c_28f2_2cea_7d0e_u64),
        (Pattern::PRBS9, 0x07be_2e64_129d_a3cf),
        (Pattern::PRBS15.inverse(), 0x0002_000c_0028_00f0),
        (Pattern::PRBS23.inverse(), 0x0000_3e00_0ffc_03e0),
        (Pattern::PRBS31.inverse(), 0x0000_000e_0000_00fc),
    ];
    for (pattern, expected) in known {
        let mut generator = Generator::new(pattern);
        generator.advance(u64::from(pattern.period().count_ones()));
        let mut bytes = [0; 8];
        generator.fill(&mut bytes);
        assert_eq!(u64::from_be_bytes(bytes), expected, "{pattern:?}");
    }
}

/// Clause 4: the length, the ones, and the longest groups of zeros and ones.
#[test]
fn whole_period() {
    for pattern in Pattern::ALL {
        let stages = pattern.period().count_ones();
        if stages > 23 {
            continue;
        }
        let first = Generator::new(pattern);
        let mut generator = first.clone();
        let (mut length, mut ones, mut run, mut longest) = (0_u64, 0_u64, 0, [0; 2]);
        let mut previous = None;
        while length == 0 || generator != first {
            let bit = generator.next().unwrap();
            length += 1;
            ones += u64::from(bit);
            run = if previous == Some(bit) { run + 1 } else { 1 };
            previous = Some(bit);
            longest[usize::from(bit)] = run.max(longest[usize::from(bit)]);
        }
        let inverted = REGISTERS
            .iter()
            .any(|(n, _, inverted)| *n == stages as usize && *inverted);
        assert_eq!(length, pattern.period());
        assert_eq!(ones, (1 << (stages - 1)) - u64::from(inverted));
        assert_eq!(
            longest,
            if inverted {
                [stages, stages - 1]
            } else {
                [stages - 1, stages]
            }
        );
    }
}

/// The period of the long ones divides 2ⁿ − 1, and is none of its divisors.
#[test]
fn long_periods() {
    for (pattern, primes) in [
        (Pattern::PRBS29, &[233, 1103, 2089][..]),
        (Pattern::PRBS31, &[2_147_483_647]),
    ] {
        assert_eq!(primes.iter().product::<u64>(), pattern.period());
        let first = Generator::new(pattern);
        let after = |bits| {
            let mut generator = first.clone();
            generator.advance(bits);
            generator
        };
        assert_eq!(after(pattern.period()), first);
        for prime in primes {
            assert_ne!(after(pattern.period() / prime), first);
        }
    }
}

proptest! {
    #[test]
    fn advances(index in 0..8_usize, start in 0..5000_u64, jump in 0..5000_usize, turns in 0..1000_u64) {
        let pattern = Pattern::ALL[index];
        let mut slow = Generator::new(pattern);
        slow.advance(start);
        let mut fast = slow.clone();
        for _ in 0..jump {
            slow.next();
        }
        fast.advance(jump as u64 + turns * pattern.period());
        prop_assert_eq!(fast, slow);
    }
}

#[test]
fn advances_without_limit() {
    for pattern in Pattern::ALL {
        let mut one = Generator::new(pattern);
        one.advance(u64::MAX);
        let mut other = Generator::new(pattern);
        other.advance(u64::MAX % pattern.period());
        assert_eq!(one, other);
    }
}
