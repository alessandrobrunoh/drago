use crate::ItemId;

/// Gold that an enemy leaves, both ends included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoldRange {
    pub least: u32,
    pub most: u32,
}

impl GoldRange {
    pub(crate) const NONE: Self = Self { least: 0, most: 0 };

    pub(crate) const fn check(&self) {
        assert!(
            self.least <= self.most,
            "`gold`: the least is over the most"
        );
    }
}

/// Something that an enemy may leave. Each one is drawn on its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loot {
    /// One of these, all with the same chance.
    pub items: &'static [ItemId],
    /// Out of a hundred.
    pub chance: f32,
    /// Pieces, both ends included.
    pub least: u8,
    pub most: u8,
}

/// Pieces of a material in one place, at most: the same number as in the rules.
const MOST_PIECES: u8 = 99;

impl Loot {
    /// From `least` to `most` pieces instead of one.
    pub const fn times(self, least: u8, most: u8) -> Self {
        Self {
            least,
            most,
            ..self
        }
    }

    pub(crate) const fn check(&self) {
        assert!(!self.items.is_empty(), "`loot`: a group without items");
        assert!(
            self.chance > 0.0 && self.chance <= 100.0,
            "`loot`: the chance goes from more than 0 to 100"
        );
        assert!(
            0 < self.least && self.least <= self.most && self.most <= MOST_PIECES,
            "`loot`: `times` goes from the least to the most, between 1 and 99"
        );
        let mut index = 0;
        while index < self.items.len() {
            assert!(
                self.most == 1 || self.items[index].def().stacks(),
                "`loot`: only materials have `times`"
            );
            index += 1;
        }
    }
}
