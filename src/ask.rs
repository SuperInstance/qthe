use crate::{Cell, Timbre, Vote};

/// One vote, asked voice by voice, that stops when it is settled.
///
/// ```
/// use qthe::{Ask, Cell, Timbre::{Abstain, Attract}};
///
/// let weights = [Cell::signed(5), Cell::signed(40), Cell::signed(-20)];
/// let mut voices = [Abstain; 3]; // nobody has spoken
/// let mut ask = Ask::new(&weights, &mut voices);
///
/// assert_eq!(ask.next(), Some(1)); // the heaviest first
/// ask.hear(1, Attract);
/// assert_eq!(ask.next(), None); // settled: 40 against at most 25
/// assert_eq!(ask.vote().verdict(), Attract);
/// ```
///
/// The voices are kept in your own list. So an answer can come late, come twice
/// or be corrected, and it counts once.
///
/// Asking the heaviest first takes away the most doubt with each question. It
/// costs a look through the weights each time, so for many votes over the same
/// long list, sort once and use [`Vote::add`] yourself.
#[derive(Debug)]
pub struct Ask<'a> {
    weights: &'a [Cell],
    voices: &'a mut [Timbre],
    vote: Vote,
    /// Everything heavier than this was named, and so was everything of this
    /// weight before `at`.
    heavy: u8,
    at: usize,
}

impl<'a> Ask<'a> {
    /// Voices that are not [`Timbre::Abstain`] have already spoken, so you can go
    /// on where you stopped.
    ///
    /// # Panics
    /// When there is not one voice for each weight.
    pub fn new(weights: &'a [Cell], voices: &'a mut [Timbre]) -> Self {
        assert_eq!(weights.len(), voices.len(), "one voice for each weight");
        Ask {
            vote: crate::tally(weights, voices),
            weights,
            voices,
            heavy: Cell::MOST,
            at: 0,
        }
    }

    /// The balance must rise above `bar` instead of above zero.
    ///
    /// This is how to say *all of them*. With weights of 1 each and a bar of one
    /// less than their number, the first "no" settles it, and only the last "yes"
    /// does:
    ///
    /// ```
    /// use qthe::{Ask, Cell, Timbre::{Abstain, Attract, Repel}};
    ///
    /// let checks = ["payment", "stock", "address"];
    /// let weights = [Cell::signed(1); 3];
    /// let mut voices = [Abstain; 3];
    /// let mut ask = Ask::new(&weights, &mut voices).with_bar(checks.len() as i64 - 1);
    /// ask.hear(0, Attract);
    /// assert_eq!(ask.vote().verdict(), Abstain);
    /// ask.hear(1, Repel); // not in stock
    /// assert_eq!(ask.vote().verdict(), Repel); // no need to ask for the address
    /// ```
    pub fn with_bar(mut self, bar: i64) -> Self {
        self.vote.net -= bar;
        self
    }

    /// Whom to ask next: the heaviest that has not spoken and was not named yet.
    /// `None` when the vote is settled, or when everyone was named.
    ///
    /// You need not wait for the answer: call it again to ask several at once.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<usize> {
        if self.vote.verdict() != Timbre::Abstain {
            return None;
        }
        while self.heavy > 0 {
            let open = |i: &usize| {
                let w = self.weights[*i];
                w.amplitude() == self.heavy
                    && w.timbre() != Timbre::Ground
                    && self.voices[*i] == Timbre::Abstain
            };
            if let Some(i) = (self.at..self.weights.len()).find(open) {
                self.at = i + 1;
                return Some(i);
            }
            self.heavy -= 1;
            self.at = 0;
        }
        None
    }

    /// `who` has spoken. The latest answer counts, whatever was said before.
    /// [`Timbre::Abstain`] takes an answer back.
    ///
    /// # Panics
    /// When there is no such voice.
    pub fn hear(&mut self, who: usize, voice: Timbre) {
        let mut was = Vote::default();
        was.add(self.weights[who], self.voices[who]);
        self.vote.net -= was.net;
        self.vote.doubt -= was.doubt;
        self.vote.add(self.weights[who], voice);
        self.voices[who] = voice;
    }

    /// Those who have not spoken and could matter.
    pub fn missing(&self) -> impl Iterator<Item = usize> + '_ {
        let counts = |w: Cell| w.amplitude() > 0 && w.timbre() != Timbre::Ground;
        (0..self.weights.len())
            .filter(move |&i| self.voices[i] == Timbre::Abstain && counts(self.weights[i]))
    }

    /// The vote as it stands. A bar is already taken off the balance.
    pub fn vote(&self) -> Vote {
        self.vote
    }
}
