use qthe::{
    tally, Ask, Cell,
    Timbre::{self, Abstain, Attract, Ground, Repel},
    Vote,
};

struct Dice(u64);
impl Dice {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % n
    }
    fn timbre(&mut self) -> Timbre {
        Timbre::from_bits(self.below(4) as u8)
    }
}

const KNOWN: [Timbre; 3] = [Ground, Attract, Repel];

/// Every way to fill in what is not known.
fn completions(open: &[Timbre]) -> Vec<Vec<Timbre>> {
    open.iter().fold(vec![vec![]], |all, &t| {
        let choices: Vec<Timbre> = KNOWN.into_iter().filter(|&k| t.could_be(k)).collect();
        all.iter()
            .flat_map(|start| {
                choices
                    .iter()
                    .map(move |&c| [start.as_slice(), &[c]].concat())
            })
            .collect()
    })
}

#[test]
fn all_256_bytes_read_back() {
    for byte in 0..=255 {
        let cell = Cell(byte);
        assert_eq!(Cell::new(cell.timbre(), cell.amplitude()), Some(cell));
    }
    assert_eq!(Cell::new(Attract, 64), None);
    for w in -63..=63 {
        let mut vote = Vote::default();
        vote.add(Cell::signed(w), Attract);
        assert_eq!(
            vote,
            Vote {
                net: w.into(),
                doubt: 0
            }
        );
    }
}

/// `times` says Abstain exactly when the completions disagree.
#[test]
fn times_is_exact() {
    for a in Timbre::ALL {
        for b in Timbre::ALL {
            let mut seen: Vec<Timbre> = vec![];
            for x in KNOWN.into_iter().filter(|&k| a.could_be(k)) {
                for y in KNOWN.into_iter().filter(|&k| b.could_be(k)) {
                    seen.push(x.times(y));
                }
            }
            let one = seen.iter().all(|&s| s == seen[0]);
            assert_eq!(
                a.times(b),
                if one { seen[0] } else { Abstain },
                "{a:?} {b:?}"
            );
            assert_eq!(a.times(b), b.times(a));
        }
    }
}

/// Never settled wrongly, and never left open without need. All 256 ways that
/// four voices can stand, for several sets of weights, and every completion.
#[test]
fn one_vote_is_exact() {
    for weights in [
        [1, 2, 4, 8],
        [5, -5, 5, -5],
        [63, -1, -30, 32],
        [0, 7, 7, -14],
    ] {
        let weights = weights.map(Cell::signed);
        for code in 0..256u32 {
            let voices: [Timbre; 4] =
                std::array::from_fn(|i| Timbre::from_bits((code >> (2 * i)) as u8));
            let got = tally(&weights, &voices);
            let all: Vec<Vote> = completions(&voices)
                .iter()
                .map(|v| tally(&weights, v))
                .collect();
            assert!(all.iter().all(|v| v.doubt == 0));
            assert_eq!(all.iter().map(|v| v.net).max(), Some(got.net + got.doubt));
            assert_eq!(all.iter().map(|v| v.net).min(), Some(got.net - got.doubt));
            let one = all.iter().all(|v| v.verdict() == all[0].verdict());
            assert_eq!(got.verdict(), if one { all[0].verdict() } else { Abstain });
        }
    }
}

/// The fast loop against the plain one, also for weights that are not known and
/// for lists of different length.
#[test]
fn fast_is_the_same_as_plain() {
    let mut dice = Dice(4);
    for len in (0..200).chain([70_000]) {
        let weights: Vec<Cell> = (0..len).map(|_| Cell(dice.below(256) as u8)).collect();
        let voices: Vec<Timbre> = (0..len + 3 - dice.below(6).min(len))
            .map(|_| dice.timbre())
            .collect();
        let mut plain = Vote::default();
        for (i, &w) in weights.iter().enumerate() {
            plain.add(w, voices.get(i).copied().unwrap_or(Abstain));
        }
        assert_eq!(tally(&weights, &voices), plain, "length {len}");
        let cut = weights.len().min(voices.len()) / 2;
        let halves =
            tally(&weights[..cut], &voices[..cut]).join(tally(&weights[cut..], &voices[cut..]));
        assert_eq!(halves, plain);
    }
}

/// Verdicts fed into more votes: a settled answer is still never wrong. But it
/// can now stay open without need, because two votes that lean on the same
/// missing voice are taken to be independent.
#[test]
fn votes_on_votes_are_safe_but_not_exact() {
    let mut dice = Dice(9);
    let (mut settled, mut needlessly_open) = (0, 0);
    for _ in 0..4000 {
        let mut weights = || -> Vec<Cell> {
            (0..5)
                .map(|_| Cell::signed(dice.below(21) as i8 - 10))
                .collect()
        };
        let first: Vec<Vec<Cell>> = (0..5).map(|_| weights()).collect();
        let second = weights();
        let run = |v: &[Timbre]| -> Timbre {
            let middle: Vec<Timbre> = first.iter().map(|w| tally(w, v).verdict()).collect();
            tally(&second, &middle).verdict()
        };
        let voices: Vec<Timbre> = (0..5).map(|_| dice.timbre()).collect();
        let got = run(&voices);
        let all: Vec<Timbre> = completions(&voices).iter().map(|v| run(v)).collect();
        assert!(all.iter().all(|&t| got.could_be(t)), "settled wrongly");
        settled += u32::from(got != Abstain);
        needlessly_open += u32::from(got == Abstain && all.iter().all(|&t| t == all[0]));
    }
    assert!(settled > 500);
    assert!(needlessly_open > 0, "this would be a discovery");
    println!("of 4000: {settled} settled, {needlessly_open} left open without need");
}

#[test]
fn asking_stops_early_and_agrees() {
    let mut dice = Dice(12);
    for _ in 0..3000 {
        let n = dice.below(12) as usize;
        let weights: Vec<Cell> = (0..n).map(|_| Cell(dice.below(256) as u8)).collect();
        // Weights that are known, so that asking everyone always settles it.
        let known = |w: &Cell| Cell(if w.0 >= 192 { w.0 - 128 } else { w.0 });
        let weights: Vec<Cell> = weights.iter().map(known).collect();
        let voices: Vec<Timbre> = (0..n).map(|_| KNOWN[dice.below(3) as usize]).collect();
        let mut heard = vec![Abstain; n];
        let mut ask = Ask::new(&weights, &mut heard);
        let mut asked = vec![false; n];
        let mut before = Cell::MOST;
        while let Some(who) = ask.next() {
            assert!(!asked[who], "asked twice");
            assert!(weights[who].amplitude() <= before, "not the heaviest");
            before = weights[who].amplitude();
            asked[who] = true;
            ask.hear(who, voices[who]);
        }
        let vote = ask.vote();
        assert_eq!(vote.verdict(), tally(&weights, &voices).verdict());
        assert_eq!(vote, tally(&weights, &heard));
    }
}

/// Answers that come late, twice, corrected, or are taken back: after each, the
/// vote is the one that the present voices give. A tester found that an answer
/// given twice was counted twice.
#[test]
fn every_answer_counts_once() {
    let mut dice = Dice(99);
    for _ in 0..500 {
        let n = 1 + dice.below(8) as usize;
        let weights: Vec<Cell> = (0..n).map(|_| Cell(dice.below(256) as u8)).collect();
        let bar = dice.below(40) as i64 - 20;
        let mut voices: Vec<Timbre> = (0..n).map(|_| dice.timbre()).collect();
        let mut now = voices.clone();
        let mut ask = Ask::new(&weights, &mut voices).with_bar(bar);
        for _ in 0..30 {
            let (who, voice) = (dice.below(n as u64) as usize, dice.timbre());
            ask.hear(who, voice);
            now[who] = voice;
            if dice.below(3) == 0 {
                let named = ask.next();
                assert!(named.map_or(true, |i| now[i] == Abstain));
            }
            let right = tally(&weights, &now);
            assert_eq!(
                (ask.vote().net, ask.vote().doubt),
                (right.net - bar, right.doubt)
            );
            let missing = |i: &usize| now[*i] == Abstain && weights[*i].times_anything();
            assert!(ask.missing().eq((0..n).filter(missing)));
        }
    }
}

trait Matters {
    fn times_anything(self) -> bool;
}
impl Matters for Cell {
    fn times_anything(self) -> bool {
        let mut vote = Vote::default();
        vote.add(self, Abstain);
        vote.doubt > 0
    }
}

/// "All of them", for every number of checks up to 200 and every place of the
/// one that says no.
#[test]
fn all_must_say_yes() {
    for n in 1..=200usize {
        let weights = vec![Cell::signed(1); n];
        for no in 0..=n {
            let mut voices = vec![Abstain; n];
            let mut ask = Ask::new(&weights, &mut voices).with_bar(n as i64 - 1);
            let mut asked = 0;
            while let Some(who) = ask.next() {
                ask.hear(who, if who == no { Repel } else { Attract });
                asked += 1;
            }
            let (verdict, needed) = if no == n {
                (Attract, n)
            } else {
                (Repel, no + 1)
            };
            assert_eq!((ask.vote().verdict(), asked), (verdict, needed));
        }
    }
}
