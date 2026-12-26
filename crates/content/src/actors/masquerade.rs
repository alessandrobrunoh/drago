//! The court of the masks. All but the Faceless look and fight like players: they
//! use the weapons and the spells of the players, and a white mask is the only
//! sign. What they hold and their names are in the rules, see
//! `dungeons/masquerade.rs` there.

use drago_macros::enemy;

/// Sword in hand: it hurts, and has little to defend itself with.
#[enemy(
    key = "masked_blade",
    name = "Maschera con la spada",
    health = 850.0,
    mana = 100.0,
    mana_regen = 2.5,
    damage = 0.65,
    physical_defence = 15.0,
    magic_defence = 10.0,
    speed = 3.7,
    attack = melee(Physical, 39.0, 1.0),
    spells = [FuriousBlade, Cleave, Adrenaline, Thrust],
    gold = between(8, 14),
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0)],
)]
pub struct MaskedBlade {}

/// Mace and plate: it goes for whoever comes close to its companions.
#[enemy(
    key = "masked_guard",
    name = "Maschera con la mazza",
    health = 1100.0,
    mana = 100.0,
    mana_regen = 2.5,
    damage = 0.55,
    physical_defence = 30.0,
    magic_defence = 20.0,
    speed = 3.4,
    attack = melee(Physical, 31.0, 1.2),
    spells = [StoneSkin, Stomp, Charge, HeavyBlow],
    gold = between(8, 14),
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0)],
)]
pub struct MaskedGuard {}

/// It keeps its distance, and falls quickly.
#[enemy(
    key = "masked_archer",
    name = "Maschera con l'arco",
    health = 650.0,
    mana = 100.0,
    mana_regen = 2.5,
    damage = 0.6,
    speed = 3.6,
    attack = arrows(34.0, 1.0, 8.0),
    spells = [SkyArrow, QuickHand, TripleArrow, PiercingArrow],
    gold = between(8, 14),
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0)],
)]
pub struct MaskedArcher {}

/// Its circles on the ground move people away from where they want to stay.
#[enemy(
    key = "masked_mage",
    name = "Maschera con il bastone di fuoco",
    health = 650.0,
    mana = 130.0,
    mana_regen = 3.0,
    damage = 0.6,
    magic_defence = 15.0,
    speed = 3.5,
    attack = bolts(31.0, 1.1, 7.0, Fire),
    spells = [Meteor, FireTongue, FirePool, Fireball],
    gold = between(8, 14),
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0)],
)]
pub struct MaskedMage {}

/// It stays behind the others and heals them: the first to look for.
#[enemy(
    key = "masked_healer",
    name = "Maschera con il bastone sacro",
    health = 700.0,
    mana = 150.0,
    mana_regen = 3.5,
    damage = 0.55,
    healing = 0.7,
    magic_defence = 20.0,
    speed = 3.6,
    attack = bolts(25.0, 1.1, 7.0, Light),
    spells = [HolyShield, HolyCircle, HolyTouch, Light],
    gold = between(8, 14),
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0)],
)]
pub struct MaskedHealer {}

/// With its own face, that is without any. The rest of the fight is in the rules.
#[enemy(
    key = "faceless",
    name = "Il Senza Volto",
    health = 16_000.0,
    mana = 600.0,
    mana_regen = 12.0,
    damage = 0.8,
    healing = 0.8,
    physical_defence = 20.0,
    magic_defence = 20.0,
    speed = 3.6,
    attack = melee(Physical, 60.0, 1.1),
    immune_to = [
        Control::Stun,
        Control::Silence,
        Control::Taunt,
        Control::Shove,
    ],
    radius = 0.45,
    spells = [VainCurse, MirrorCut],
    gold = between(120, 200),
    loot = [any_of(PIECES, 50.0)],
)]
pub struct Faceless {}

/// The second face that the Faceless steals: weak, and it does not last. Called
/// during the fight, it leaves nothing.
#[enemy(
    key = "reflection",
    name = "Riflesso",
    health = 450.0,
    mana = 100.0,
    mana_regen = 2.0,
    damage = 0.4,
    healing = 0.4,
    speed = 3.6,
    attack = melee(Physical, 45.0, 1.2),
    spells = [MirrorCut],
)]
pub struct Reflection {}
