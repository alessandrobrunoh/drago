use drago_macros::item;

/// The slowest and the strongest, and the only one that fights. It is rare even
/// in the dragon's chest.
#[item(
    key = "vharok_cub",
    name = "Cucciolo di Vharok",
    slot = Mount,
    mount = steed(0.5, 500.0, 5.0),
    attack = melee(Physical, 20.0, 1.2),
    spells = [[CubClaw], [WingBeat], [Flame]],
)]
pub struct VharokCub {}
