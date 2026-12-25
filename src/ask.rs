use crate::{Cell, Timbre, Vote};

/// One vote, asked voice by voice, that stops when it is settled.
///
/// ```
/// use qthe::{Ask, Cell, Timbre::{Abstain, Attract}};
///
/// let weights = [Cell::signed(5), Cell::signed(40), Cell::signed(-20)];
/// let mut ask = Ask::new(&weights);
/// let mut asked = 0;
/// while let Some(who) = ask.next() {
///     assert_eq!(who, 1); // the heaviest first
///     ask.hear(who, Attract);
///     asked += 1;
/// }
/// assert_eq!(ask.vote().verdict(), Attract); // 40 against at most 25
/// assert_eq!(asked, 1);
/// ```
///
/// Asking the heaviest first takes away the most doubt with each question. It
/// costs a look through the weights each time, so for many votes over the same
/// long list, sort once and use [`Vote::add`] yourself.
#[derive(Clone, Debug)]
pub struct Ask<'a> {
    weights: &'a [Cell],
    vote: Vote,
    /// Everything heavier than this was asked, and so was everything of this
    /// weight before `at`.
    heavy: u8,
    at: usize,
}

impl<'a> Ask<'a> {
    /// Nobody has spoken yet.
    pub fn new(weights: &'a [Cell]) -> Self {
        let mut vote = Vote::default();
        for &w in weights {
            vote.add(w, Timbre::Abstain);
        }
        Ask {
            weights,
            vote,
            heavy: Cell::MOST,
            at: 0,
        }
    }

    /// Whom to ask next: the heaviest not asked yet. `None` when the vote is
    /// settled, or when everyone was asked.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<usize> {
        if self.vote.verdict() != Timbre::Abstain {
            return None;
        }
        while self.heavy > 0 {
            let counts = |w: &Cell| w.amplitude() == self.heavy && w.timbre() != Timbre::Ground;
            if let Some(i) = self.weights[self.at..].iter().position(counts) {
                self.at += i + 1;
                return Some(self.at - 1);
            }
            self.heavy -= 1;
            self.at = 0;
        }
        None
    }

    /// The answer of `who`, the last one that [`next`](Ask::next) named. An
    /// answer of [`Timbre::Abstain`] leaves the doubt as it is.
    pub fn hear(&mut self, who: usize, voice: Timbre) {
        let weight = self.weights[who];
        let mut was = Vote::default();
        was.add(weight, Timbre::Abstain);
        self.vote.doubt -= was.doubt;
        self.vote.add(weight, voice);
    }

    /// The vote as it stands.
    pub fn vote(&self) -> Vote {
        self.vote
    }
}
