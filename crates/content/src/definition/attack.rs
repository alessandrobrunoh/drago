use super::{Look, School};

/// Within this distance people strike with their hands. Those blows do not go up
/// or down a cliff, while arrows and magic do.
pub(super) const ARMS: f32 = 3.0;

/// The blow a character repeats on its own, without spending mana. For players
/// it comes from the weapon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttackDef {
    pub school: School,
    pub damage: f32,
    /// Seconds between two blows, before the attack speed.
    pub every: f32,
    pub range: f32,
    pub look: Look,
    /// Whether what makes arrows stronger works on it.
    pub is_arrow: bool,
}

impl AttackDef {
    /// The same attack, from farther away.
    pub const fn reaching(self, range: f32) -> Self {
        Self { range, ..self }
    }

    pub fn is_close(&self) -> bool {
        self.range <= ARMS
    }

    pub(crate) const fn check(&self) {
        assert!(self.damage > 0.0, "an attack needs a damage");
        assert!(self.every > 0.0, "an attack needs a rhythm");
        assert!(self.range > 0.0, "an attack needs a range");
    }
}
