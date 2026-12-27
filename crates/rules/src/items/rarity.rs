//! How good a piece came out of the hands of who made it.

use serde::{Deserialize, Serialize};

/// Drawn when an item is created, and never again.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum Rarity {
    #[default]
    Normal,
    Good,
    Outstanding,
    Excellent,
    Masterpiece,
}

impl Rarity {
    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Good,
        Self::Outstanding,
        Self::Excellent,
        Self::Masterpiece,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Good => "Good",
            Self::Outstanding => "Outstanding",
            Self::Excellent => "Excellent",
            Self::Masterpiece => "Masterpiece",
        }
    }

    /// Name used in the database. It must never change.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Good => "good",
            Self::Outstanding => "outstanding",
            Self::Excellent => "excellent",
            Self::Masterpiece => "masterpiece",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|rarity| rarity.key() == key)
    }

    /// Part of the way to the next tier that the values of the item cover. It
    /// never gets to one, so no item reaches the tier above.
    pub const fn share(self) -> f32 {
        match self {
            Self::Normal => 0.0,
            Self::Good => 0.2,
            Self::Outstanding => 0.45,
            Self::Excellent => 0.7,
            Self::Masterpiece => 0.95,
        }
    }

    /// Items out of a hundred that come out like this.
    pub const fn chance(self) -> u8 {
        match self {
            Self::Normal => 60,
            Self::Good => 25,
            Self::Outstanding => 10,
            Self::Excellent => 4,
            Self::Masterpiece => 1,
        }
    }

    /// The rarity of a draw from 0, included, to 1, excluded.
    pub fn draw(unit: f32) -> Self {
        let mut left = unit * 100.0;
        for rarity in Self::ALL {
            left -= f32::from(rarity.chance());
            if left < 0.0 {
                return rarity;
            }
        }
        Self::Masterpiece
    }
}
