//! Prints the same table as `c/table.c`. CI compares them.
use qthe::{tally, Cell, Timbre, Vote};

fn main() {
    let mut s = 2026u64;
    let mut roll = |n: u64| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 20) % n
    };
    for c in 0..=255 {
        for t in Timbre::ALL {
            let mut vote = Vote::default();
            vote.add(Cell(c), t);
            println!("{c} {} {} {}", t as u8, vote.net, vote.doubt);
        }
    }
    for _ in 0..3000 {
        let (n, open) = (roll(300), 1 + roll(40));
        let (mut w, mut v) = (vec![], vec![]);
        for _ in 0..n {
            w.push(Cell(roll(192) as u8));
            let missing = roll(open) == 0;
            v.push(if missing {
                Timbre::Abstain
            } else {
                Timbre::from_bits(1 + roll(2) as u8)
            });
        }
        let vote = tally(&w, &v);
        println!("{n} {} {} {}", vote.net, vote.doubt, vote.verdict() as u8);
    }
}
