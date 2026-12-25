/// Which way something pulls. Two bits.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Timbre {
    /// Known to be nothing.
    #[default]
    Ground = 0,
    /// For. Plus one.
    Attract = 1,
    /// Against. Minus one.
    Repel = 2,
    /// Not known. It may turn out to be any of the other three.
    Abstain = 3,
}

use Timbre::{Abstain, Attract, Ground, Repel};

impl Timbre {
    /// All four, by number.
    pub const ALL: [Timbre; 4] = [Ground, Attract, Repel, Abstain];

    /// From the lowest two bits.
    pub const fn from_bits(bits: u8) -> Timbre {
        Timbre::ALL[(bits & 3) as usize]
    }

    /// One pull through another: against an against is for. Nothing times
    /// anything is nothing, also when the other is not known.
    pub const fn times(self, other: Timbre) -> Timbre {
        match (self, other) {
            (Ground, _) | (_, Ground) => Ground,
            (Abstain, _) | (_, Abstain) => Abstain,
            (Attract, t) | (t, Attract) => t,
            (Repel, Repel) => Attract,
        }
    }

    /// Could this still turn out to be `known`?
    pub const fn could_be(self, known: Timbre) -> bool {
        matches!(self, Abstain) || self as u8 == known as u8
    }
}

/// One byte: which way (two upper bits) and how much (0 to 63).
///
/// The same byte as in the first version of this repo.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cell(pub u8);

impl Cell {
    /// The largest amplitude.
    pub const MOST: u8 = 63;

    /// `None` when `amplitude` is more than 63.
    pub const fn new(timbre: Timbre, amplitude: u8) -> Option<Cell> {
        if amplitude > Cell::MOST {
            None
        } else {
            Some(Cell((timbre as u8) << 6 | amplitude))
        }
    }

    /// A weight from -63 to 63.
    ///
    /// # Panics
    /// Outside that range. Use [`Cell::new`] to be told instead.
    pub const fn signed(weight: i8) -> Cell {
        let timbre = match weight {
            0 => Ground,
            1.. => Attract,
            _ => Repel,
        };
        match Cell::new(timbre, weight.unsigned_abs()) {
            Some(cell) => cell,
            None => panic!("a cell holds -63 to 63"),
        }
    }

    /// Which way.
    pub const fn timbre(self) -> Timbre {
        Timbre::from_bits(self.0 >> 6)
    }

    /// How much, 0 to 63.
    pub const fn amplitude(self) -> u8 {
        self.0 & Cell::MOST
    }
}
