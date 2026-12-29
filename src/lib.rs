//! Pseudo-random test patterns, and a checker that counts the bits that arrive wrong.
//!
//! To know if a cable, a radio or a serial port is good, one side sends a pattern that looks
//! random but is known, and the other one counts the bits that are different. These are the
//! patterns that the equipment has, those of [ITU-T O.150] and `PRBS7`, and a [`Checker`] that
//! finds the place on its own.
//!
//! ```
//! use prbs::{Checker, Generator, Pattern};
//!
//! let mut bytes = [0; 10_000];
//! Generator::new(Pattern::PRBS31).fill(&mut bytes);
//!
//! // The line changes two bits.
//! bytes[3000] ^= 0b0100_0001;
//!
//! let mut checker = Checker::new(Pattern::PRBS31);
//! checker.push(&bytes);
//!
//! let count = checker.count();
//! assert_eq!(count.errors, 2);
//! // With a confidence of 95 %, there are fewer than 8 errors in each 100,000 bits.
//! assert!(count.upper_bound(0.95) < 8e-5);
//! ```
//!
//! It does not need the standard library, and does not allocate memory. The first bit is the
//! highest of each byte. If your port sends the lowest one first, use [`u8::reverse_bits`].
//!
//! [ITU-T O.150]: https://www.itu.int/rec/T-REC-O.150/en
#![no_std]

mod checker;
mod count;
mod generator;
mod pattern;

pub use checker::{Checker, State};
pub use count::Count;
pub use generator::Generator;
pub use pattern::Pattern;
