/// A player-facing group used to organize related items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CategoryDef {
    pub name: &'static str,
}

impl CategoryDef {
    pub(crate) const PLAIN: Self = Self { name: "" };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "a category needs a name");
    }
}
