//! Handwritten digits with pixels missing. `cargo run --release --example digits`
//!
//! Ten digits, 45 votes: each says which of two digits it is. A digit is certain
//! when it wins its nine votes whatever the missing pixels are.
use qthe::{tally, Cell, Timbre};
use Timbre::{Abstain, Attract, Repel};

const DATA: &[u8] = include_bytes!("../data/digits.bin");
const PIXELS: usize = 64;
const VOTES: usize = 45;

struct Dice(u64);
impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % n
    }
    fn shuffled(&mut self) -> Vec<usize> {
        let mut all: Vec<usize> = (0..PIXELS).collect();
        for i in (1..PIXELS).rev() {
            all.swap(i, self.below(i + 1));
        }
        all
    }
}

struct Reader {
    votes: Vec<(usize, usize, Vec<Cell>)>,
}

impl Reader {
    /// (the certain answer if there is one, the best guess)
    fn read(&self, pixels: &[Timbre]) -> (Option<usize>, usize) {
        let (mut sure, mut lean) = ([0; 10], [0; 10]);
        for (a, b, weights) in &self.votes {
            let vote = tally(weights, pixels);
            match vote.verdict() {
                Attract => sure[*a] += 1,
                Repel => sure[*b] += 1,
                _ => {}
            }
            lean[if vote.net > 0 { *a } else { *b }] += 1;
        }
        let best = (0..10).max_by_key(|&d| (lean[d], 10 - d)).unwrap();
        (sure.iter().position(|&n| n == 9), best)
    }

    /// The pixel with the most weight in the votes that can still change the
    /// answer: those between digits that have not lost a vote for certain.
    fn next(&self, pixels: &[Timbre]) -> usize {
        let verdicts: Vec<Timbre> = self
            .votes
            .iter()
            .map(|(_, _, w)| tally(w, pixels).verdict())
            .collect();
        let mut out = [false; 10];
        for ((a, b, _), v) in self.votes.iter().zip(&verdicts) {
            match v {
                Attract => out[*b] = true,
                Repel => out[*a] = true,
                _ => {}
            }
        }
        let mut heavy = [0u32; PIXELS];
        for ((a, b, w), v) in self.votes.iter().zip(&verdicts) {
            if *v == Abstain && !(out[*a] && out[*b]) {
                for (sum, w) in heavy.iter_mut().zip(w) {
                    *sum += u32::from(w.amplitude());
                }
            }
        }
        (0..PIXELS)
            .filter(|&p| pixels[p] == Abstain)
            .max_by_key(|&p| (heavy[p], PIXELS - p))
            .unwrap()
    }
}

fn main() {
    let (cells, digits) = DATA.split_at(VOTES * (PIXELS + 1));
    let mut cells = cells.chunks(PIXELS + 1);
    let mut votes = vec![];
    for a in 0..10 {
        for b in 0..a {
            votes.push((
                a,
                b,
                cells.next().unwrap().iter().map(|&c| Cell(c)).collect(),
            ));
        }
    }
    let reader = Reader { votes };
    let digits: Vec<(Vec<Timbre>, usize)> = digits
        .chunks(9)
        .map(|d| {
            let ink = |i: usize| {
                if d[i / 8] >> (i % 8) & 1 == 1 {
                    Attract
                } else {
                    Repel
                }
            };
            let mut pixels: Vec<Timbre> = (0..PIXELS).map(ink).collect();
            pixels.push(Attract); // the voice that is always for
            (pixels, usize::from(d[8]))
        })
        .collect();
    let n = digits.len() as f64;
    let full: Vec<usize> = digits.iter().map(|(p, _)| reader.read(p).1).collect();
    let right = digits
        .iter()
        .zip(&full)
        .filter(|((_, is), f)| is == *f)
        .count();
    println!(
        "{} digits, {:.1}% read rightly with every pixel\n",
        digits.len(),
        100.0 * right as f64 / n
    );

    let mut dice = Dice(64);
    println!(
        "missing   certain   certain but not the full answer   a guess that is not the full answer"
    );
    for missing in [0, 1, 2, 4, 8, 16, 32] {
        let (mut sure, mut wrong, mut guess) = (0, 0, 0);
        for ((pixels, _), &full) in digits.iter().zip(&full) {
            let mut pixels = pixels.clone();
            for p in dice.shuffled().into_iter().take(missing) {
                pixels[p] = Abstain;
            }
            let (certain, best) = reader.read(&pixels);
            sure += usize::from(certain.is_some());
            wrong += usize::from(certain.is_some_and(|c| c != full));
            guess += usize::from(best != full);
        }
        println!(
            "{missing:>7}   {:>6.1}%   {wrong:>31}   {:>34.1}%",
            100.0 * f64::from(sure as u32) / n,
            100.0 * f64::from(guess as u32) / n
        );
    }

    println!("\npixels looked at before the answer is certain, of 64");
    for (name, choose) in [
        ("in a random order", false),
        ("heaviest open one first", true),
    ] {
        let mut counts = vec![];
        for ((pixels, _), &full) in digits.iter().zip(&full) {
            let mut seen = vec![Abstain; PIXELS + 1];
            seen[PIXELS] = Attract;
            let order = dice.shuffled();
            let mut looked = 0;
            while looked < PIXELS {
                if let Some(certain) = reader.read(&seen).0 {
                    assert_eq!(certain, full);
                    break;
                }
                let p = if choose {
                    reader.next(&seen)
                } else {
                    order[looked]
                };
                seen[p] = pixels[p];
                looked += 1;
            }
            counts.push(looked);
        }
        counts.sort_unstable();
        println!(
            "  {name:<26} mean {:.1}, half of them by {}, the last tenth from {}",
            counts.iter().sum::<usize>() as f64 / n,
            counts[counts.len() / 2],
            counts[counts.len() * 9 / 10]
        );
    }
}
