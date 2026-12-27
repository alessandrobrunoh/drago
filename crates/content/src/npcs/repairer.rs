use drago_macros::npc;

/// Repairs weapons and clothes. A broken rune stays broken.
#[npc(
    key = "repairer",
    name = "Martino",
    trade = "Riparatore",
    service = Repairs { fee: 10 }
)]
pub struct Repairer {}
