use crate::{
    Cell,
    Timbre::{self, Abstain, Attract, Ground, Repel},
};

/// A weighted vote, with what is not known kept apart.
///
/// Whatever the missing voices turn out to say, the final balance lies between
/// `net - doubt` and `net + doubt`, and both ends can happen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Vote {
    /// For less against, among those who have spoken.
    pub net: i64,
    /// How much weight has not spoken.
    pub doubt: i64,
}

impl Vote {
    /// Add one weight that heard `voice`.
    pub fn add(&mut self, weight: Cell, voice: Timbre) {
        let much = i64::from(weight.amplitude());
        match weight.timbre().times(voice) {
            Ground => {}
            Attract => self.net += much,
            Repel => self.net -= much,
            Abstain => self.doubt += much,
        }
    }

    /// Put two parts of one vote together.
    pub fn join(self, other: Vote) -> Vote {
        Vote {
            net: self.net + other.net,
            doubt: self.doubt + other.doubt,
        }
    }

    /// The outcome, if the missing voices cannot change it.
    ///
    /// * [`Attract`]: above zero, whatever they say
    /// * [`Repel`]: below zero, whatever they say
    /// * [`Ground`]: everyone has spoken and it is a tie
    /// * [`Abstain`]: it depends on who is missing
    pub const fn verdict(self) -> Timbre {
        if self.net > self.doubt {
            Attract
        } else if self.net < -self.doubt {
            Repel
        } else if self.doubt == 0 {
            Ground
        } else {
            Abstain
        }
    }
}

/// Every weight with its own voice, added up. Weights with no voice beside
/// them count as not known, and voices with no weight count for nothing.
pub fn tally(weights: &[Cell], voices: &[Timbre]) -> Vote {
    let heard = weights.len().min(voices.len());
    let (with, without) = weights.split_at(heard);
    let mut vote = Vote::default();
    // Blocks small enough for 32 bits, in a form that compilers turn into
    // several at a time.
    for (w, v) in with.chunks(1 << 16).zip(voices.chunks(1 << 16)) {
        let (mut net, mut doubt) = (0i32, 0i32);
        for (w, v) in w.iter().zip(v) {
            let (much, a, b) = (i32::from(w.0 & 63), w.0 >> 6, *v as u8);
            let sign = |t: u8| i32::from(t == 1) - i32::from(t == 2);
            net += much * sign(a) * sign(b);
            let open = (a == 3) & (b != 0) | (b == 3) & (a != 0);
            doubt += much * i32::from(open);
        }
        vote.net += i64::from(net);
        vote.doubt += i64::from(doubt);
    }
    for &w in without {
        vote.add(w, Abstain);
    }
    vote
}
