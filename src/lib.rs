//! Votes that know when they are settled.
//!
//! A weight is one byte: six bits say how much, two bits say which way.
//! Besides *for*, *against* and *nothing* there is a fourth state, **Abstain**:
//! not known yet. It is not a zero. A vote with abstentions carries two numbers,
//! the balance and the doubt, and is settled when the balance is larger.
//!
//! ```
//! use qthe::{tally, Cell, Timbre::{Abstain, Attract, Ground, Repel}};
//!
//! let weights = [Cell::signed(40), Cell::signed(-25), Cell::signed(10)];
//!
//! // The third voice is missing. 40 against 25 leaves 15, and 10 cannot turn that.
//! let vote = tally(&weights, &[Attract, Attract, Abstain]);
//! assert_eq!((vote.net, vote.doubt), (15, 10));
//! assert_eq!(vote.verdict(), Attract);
//!
//! // With the second missing instead, it could still go either way.
//! let vote = tally(&weights, &[Attract, Abstain, Repel]);
//! assert_eq!(vote.verdict(), Attract); // 30 against 25: settled
//! let vote = tally(&weights, &[Ground, Abstain, Repel]);
//! assert_eq!(vote.verdict(), Abstain); // 10 against 25: not settled
//! ```
//!
//! No floats, no allocation, no dependencies.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod ask;
mod cell;
mod vote;

pub use ask::Ask;
pub use cell::{Cell, Timbre};
pub use vote::{tally, Vote};

/// The examples in the README are tests too.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
