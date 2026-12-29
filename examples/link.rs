//! A line that changes some bits, and that once loses three of them.

use prbs::{Checker, Generator, Pattern};

fn main() {
    let mut sent = vec![0; 100_000];
    let mut generator = Generator::new(Pattern::PRBS31);
    let mut checker = Checker::new(Pattern::PRBS31);
    let mut line = Line { state: 1 };

    for second in 1..=5 {
        generator.fill(&mut sent);
        if second == 3 {
            generator.advance(3);
        }
        let received: Vec<u8> = sent.iter().map(|byte| byte ^ line.noise()).collect();
        checker.push(&received);

        let count = checker.count();
        println!(
            "{second}: {:?}, {} errors in {} bits, {} slips, and with 95 % of confidence the rate is under {:.1e}",
            checker.state(),
            count.errors,
            count.bits,
            count.slips,
            count.upper_bound(0.95),
        );
    }
}

/// Changes one bit of each 40,000, more or less.
struct Line {
    state: u32,
}

impl Line {
    fn noise(&mut self) -> u8 {
        self.state = self
            .state
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        u8::from(self.state >> 8 < (1 << 24) / 5000) << (self.state >> 29)
    }
}
