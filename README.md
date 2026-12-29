# prbs

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![crates.io downloads](https://img.shields.io/crates/d/prbs?style=social&logo=rust)](https://crates.io/crates/prbs)
[![docs.rs](https://img.shields.io/docsrs/prbs?style=social&logo=docsdotrs)](https://docs.rs/prbs)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prbs/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prbs/actions/workflows/ci.yml)

The pseudo-random patterns to test a cable, a radio or a serial port, and a checker that counts
the bits that arrive wrong.

```rust
use prbs::{Checker, Generator, Pattern};

let mut bytes = [0; 10_000];
Generator::new(Pattern::PRBS31).fill(&mut bytes);

bytes[3000] ^= 0b0100_0001; // The line changes two bits.

let mut checker = Checker::new(Pattern::PRBS31);
checker.push(&bytes);

let count = checker.count();
assert_eq!(count.errors, 2);
assert!(count.upper_bound(0.95) < 8e-5);
```

One side sends a pattern that looks random but is known, and the other one compares. The checker
is the hard part. The simple one predicts each bit from the ones that arrived before, so it
counts each error three times: with 440 wrong bits in 400,000, it says 1,314. This one only looks
at them to find the place, and then makes the pattern on its own.

It does not need the standard library, and does not allocate memory.

## Usage

```sh
cargo add prbs
```

- `Generator` gives bits, or fills bytes. `advance` jumps over any number of bits at once.
- `Checker` takes bytes with `push`, or bits with `push_bit`. It can start at any point of the
  pattern, and the bytes do not have to be aligned.
- `count()` gives the bits compared, the errors, and how many times some bits were lost
  (`slips`) or the pattern was (`losses`).
- `count().upper_bound(0.95)` is the highest error rate that the result allows. A million bits
  without errors do not mean that there are none: they mean fewer than 3 in each million.
- `state()` also says if the bits arrive inverted, such as when two wires are swapped.

| | Polynomial | |
|---|---|---|
| `PRBS7` | x⁷ + x⁶ + 1 | |
| `PRBS9` | x⁹ + x⁵ + 1 | O.150, 5.1 |
| `PRBS11` | x¹¹ + x⁹ + 1 | O.150, 5.2 |
| `PRBS15` | x¹⁵ + x¹⁴ + 1 | O.150, 5.3, inverted |
| `PRBS20` | x²⁰ + x³ + 1 | O.150, 5.4 |
| `PRBS23` | x²³ + x¹⁸ + 1 | O.150, 5.6, inverted |
| `PRBS29` | x²⁹ + x²⁷ + 1 | O.150, 5.7, inverted |
| `PRBS31` | x³¹ + x²⁸ + 1 | O.150, 5.8, inverted |

`PRBS7` is not in [ITU-T O.150](https://www.itu.int/rec/T-REC-O.150/en), but nearly all the
equipment has it.

## Before you use it

- The first bit is the highest of each byte. If your port sends the lowest one first, use
  `u8::reverse_bits`.
- Not all the equipment inverts the patterns that the recommendation inverts. For that there is
  `Pattern::PRBS31.inverse()`, and the checker accepts both.
- **To start, it needs about 100 bits in a row without errors.** With PRBS31, half of the times it
  took 95 bits on a clean line, 1,900 with 5 % of errors and 165,000 with 10 %. What comes before
  is in `skipped`.
- **If bits are lost on a line that also has errors, it can count some false ones**, those from
  the lost bits until 100 or so arrive right. With PRBS31, each loss added 3 on average with one
  wrong bit in 1,000, and 44 with one in 100. On a line without other errors, none.
- The pattern is lost if a quarter of the last 4,096 bits are wrong. Those are not counted.
- The other pattern with 2²⁰ − 1 bits, that never has more than 14 zeros together (clause 5.5),
  and those with four levels, such as PRBS13Q, are not here.
- It is not for cryptography, nor to get random numbers.
- It does not send or receive anything: it only makes and checks the bytes. It checks between 70
  and 190 MB/s, depending on the pattern.

## How it is tested

- The patterns are the same as those of a shift register written as the recommendation says, and
  as those of [`comnum-mapping`](https://crates.io/crates/comnum-mapping) in the first 3 million
  bits. The period is checked in all of them.
- With errors in known places, it counts exactly those, from any point and with the bits
  inverted. With lost or repeated bits, and no other errors, it does not count any.
- It never locks on noise, on another pattern, or on a line that is always zero or one.
- The limits are the same as those of SciPy, with a difference under 2 × 10⁻⁹.

## Minimum supported Rust version

Rust 1.88. The crate only depends on `libm`.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/prbs/discussions) for questions.

## License

[prbs](https://github.com/fernandodilland/prbs) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
