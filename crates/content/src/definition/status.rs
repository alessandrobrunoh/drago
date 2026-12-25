/// Temporary change to a character. Values are added to 1: `-0.3` means -30%.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatusDef {
    pub name: &'static str,
    pub is_debuff: bool,
    pub duration: f32,
    /// Change to the damage the character deals.
    pub dealt: f32,
    /// Change to the damage the character takes.
    pub taken: f32,
    /// Change to the walking speed.
    pub speed: f32,
    /// Blocks walking and casting.
    pub stun: bool,
}

impl StatusDef {
    pub(crate) const BUFF: Self = Self {
        name: "",
        is_debuff: false,
        duration: 0.0,
        dealt: 0.0,
        taken: 0.0,
        speed: 0.0,
        stun: false,
    };

    pub(crate) const DEBUFF: Self = Self {
        is_debuff: true,
        ..Self::BUFF
    };

    pub(crate) const fn check(&self) {
        assert!(self.duration > 0.0, "a status needs a duration");
        assert!(
            self.stun || self.dealt != 0.0 || self.taken != 0.0 || self.speed != 0.0,
            "a status must change something"
        );
    }
}
