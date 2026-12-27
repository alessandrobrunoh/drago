use crate::ItemId;

/// A rune available to socket into a runic weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuneDef {
    pub name: &'static str,
    /// Loose item consumed when the rune is socketed.
    pub item: ItemId,
}

impl RuneDef {
    pub(crate) const PLAIN: Self = Self {
        name: "",
        item: ItemId::FireRune,
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "a rune needs a name");
    }
}
