//! Every spell of the game. This is the only file to edit to tune them.
//!
//! The dragon and the player share these definitions: `FireBreath` and `Claw`
//! are cast by the dragon and by whoever holds the Dragon Spear.

use serde::{Deserialize, Serialize};

use super::definition::{
    Effect, EffectKind, Look, Shape, Side, SpellDef, StatusDef, Step, Targeting,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SpellId {
    Slash,
    StunningBlow,
    Whirlwind,
    Arrow,
    ArrowRain,
    PiercingArrow,
    Light,
    Heal,
    HolyCircle,
    Claw,
    Scales,
    FireBreath,
    Purify,
    WarCry,
    StoneSkin,
    Regeneration,
    Sprint,
    FrostField,
    Curse,
    TailSweep,
    MeteorRain,
    Roar,
}

impl SpellId {
    pub const ALL: [Self; 22] = [
        Self::Slash,
        Self::StunningBlow,
        Self::Whirlwind,
        Self::Arrow,
        Self::ArrowRain,
        Self::PiercingArrow,
        Self::Light,
        Self::Heal,
        Self::HolyCircle,
        Self::Claw,
        Self::Scales,
        Self::FireBreath,
        Self::Purify,
        Self::WarCry,
        Self::StoneSkin,
        Self::Regeneration,
        Self::Sprint,
        Self::FrostField,
        Self::Curse,
        Self::TailSweep,
        Self::MeteorRain,
        Self::Roar,
    ];

    pub const fn def(self) -> &'static SpellDef {
        match self {
            Self::Slash => &SLASH,
            Self::StunningBlow => &STUNNING_BLOW,
            Self::Whirlwind => &WHIRLWIND,
            Self::Arrow => &ARROW,
            Self::ArrowRain => &ARROW_RAIN,
            Self::PiercingArrow => &PIERCING_ARROW,
            Self::Light => &LIGHT,
            Self::Heal => &HEAL,
            Self::HolyCircle => &HOLY_CIRCLE,
            Self::Claw => &CLAW,
            Self::Scales => &SCALES,
            Self::FireBreath => &FIRE_BREATH,
            Self::Purify => &PURIFY,
            Self::WarCry => &WAR_CRY,
            Self::StoneSkin => &STONE_SKIN,
            Self::Regeneration => &REGENERATION,
            Self::Sprint => &SPRINT,
            Self::FrostField => &FROST_FIELD,
            Self::Curse => &CURSE,
            Self::TailSweep => &TAIL_SWEEP,
            Self::MeteorRain => &METEOR_RAIN,
            Self::Roar => &ROAR,
        }
    }
}

/// Buffs on oneself start at once and do not even slow down the caster.
const INSTANT: f32 = 0.0;
/// Primary spells, repeated all the time.
const QUICK: f32 = 0.2;
const NORMAL: f32 = 0.35;
/// Blows of the dragon that must be seen coming.
const HEAVY: f32 = 0.5;
/// Devastating spells.
const SLOW: f32 = 1.0;

/// Cooldown of the primary spells of the weapons.
const RHYTHM: f32 = 1.2;

const fn damage(amount: f32) -> Effect {
    Effect {
        side: Side::Hostile,
        kind: EffectKind::Damage(amount),
    }
}

const fn heal(amount: f32) -> Effect {
    Effect {
        side: Side::Allied,
        kind: EffectKind::Heal(amount),
    }
}

const fn inflict(status: &'static StatusDef) -> Effect {
    Effect {
        side: Side::Hostile,
        kind: EffectKind::Apply(status),
    }
}

const fn grant(status: &'static StatusDef) -> Effect {
    Effect {
        side: Side::Allied,
        kind: EffectKind::Apply(status),
    }
}

const fn step(at: f32, shape: Shape, effects: &'static [Effect]) -> Step {
    Step {
        at,
        shape,
        offset: (0.0, 0.0),
        effects,
    }
}

/// The same step repeated at regular intervals, starting right away.
const fn repeat<const COUNT: usize>(
    every: f32,
    shape: Shape,
    effects: &'static [Effect],
) -> [Step; COUNT] {
    let mut steps = [step(0.0, shape, effects); COUNT];
    let mut index = 0;
    while index < COUNT {
        steps[index].at = every * index as f32;
        index += 1;
    }
    steps
}

/// Status without any effect, to fill in the fields that do not change.
const PLAIN: StatusDef = StatusDef {
    name: "",
    is_debuff: false,
    duration: 0.0,
    dealt: 0.0,
    taken: 0.0,
    speed: 0.0,
    stun: false,
};

const DEBUFF: StatusDef = StatusDef {
    is_debuff: true,
    ..PLAIN
};

/// Every status. They travel on the network as their place in this list.
pub static STATUSES: [&StatusDef; 11] = [
    &STUNNED, &KNOCKED, &EXPOSED, &BURNED, &CURSED, &CHILLED, &TERRIFIED, &SCALED, &ENRAGED,
    &HARDENED, &HASTED,
];

pub static STUNNED: StatusDef = StatusDef {
    name: "Stordito",
    duration: 1.5,
    stun: true,
    ..DEBUFF
};
pub static KNOCKED: StatusDef = StatusDef {
    name: "Travolto",
    duration: 1.0,
    stun: true,
    ..DEBUFF
};
pub static EXPOSED: StatusDef = StatusDef {
    name: "Scoperto",
    duration: 5.0,
    taken: 0.2,
    ..DEBUFF
};
pub static BURNED: StatusDef = StatusDef {
    name: "Ustione",
    duration: 6.0,
    taken: 0.1,
    ..DEBUFF
};
pub static CURSED: StatusDef = StatusDef {
    name: "Maledetto",
    duration: 5.0,
    taken: 0.2,
    ..DEBUFF
};
pub static CHILLED: StatusDef = StatusDef {
    name: "Gelato",
    duration: 3.0,
    speed: -0.4,
    ..DEBUFF
};
pub static TERRIFIED: StatusDef = StatusDef {
    name: "Atterrito",
    duration: 6.0,
    taken: 0.25,
    ..DEBUFF
};
pub static SCALED: StatusDef = StatusDef {
    name: "Scaglie",
    duration: 5.0,
    taken: -0.3,
    ..PLAIN
};
pub static ENRAGED: StatusDef = StatusDef {
    name: "Furia",
    duration: 6.0,
    dealt: 0.25,
    ..PLAIN
};
pub static HARDENED: StatusDef = StatusDef {
    name: "Pietra",
    duration: 4.0,
    taken: -0.4,
    ..PLAIN
};
pub static HASTED: StatusDef = StatusDef {
    name: "Rapido",
    duration: 3.0,
    speed: 0.6,
    ..PLAIN
};

// Sword.

static SLASH: SpellDef = SpellDef {
    name: "Fendente",
    cooldown: RHYTHM,
    cast_time: QUICK,
    range: 0.0,
    targeting: Targeting::Direction,
    look: Look::Slash,
    steps: &[step(
        0.0,
        Shape::Cone {
            length: 2.5,
            angle: 90.0,
        },
        &[damage(37.0)],
    )],
};

static STUNNING_BLOW: SpellDef = SpellDef {
    name: "Colpo stordente",
    cooldown: 10.0,
    cast_time: NORMAL,
    range: 2.5,
    targeting: Targeting::Unit(Side::Hostile),
    look: Look::Slash,
    steps: &[step(0.0, Shape::Unit, &[damage(80.0), inflict(&STUNNED)])],
};

static WHIRLWIND: SpellDef = SpellDef {
    name: "Turbine",
    cooldown: 25.0,
    cast_time: NORMAL,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Slash,
    steps: &repeat::<5>(0.4, Shape::Circle { radius: 3.0 }, &[damage(70.0)]),
};

// Bow.

static ARROW: SpellDef = SpellDef {
    name: "Freccia",
    cooldown: RHYTHM,
    cast_time: QUICK,
    range: 8.0,
    targeting: Targeting::Unit(Side::Hostile),
    look: Look::Arrow,
    steps: &[step(0.0, Shape::Unit, &[damage(34.0)])],
};

static ARROW_RAIN: SpellDef = SpellDef {
    name: "Pioggia di frecce",
    cooldown: 9.0,
    cast_time: NORMAL,
    range: 8.0,
    targeting: Targeting::Ground,
    look: Look::Arrow,
    steps: &repeat::<3>(0.5, Shape::Circle { radius: 2.5 }, &[damage(45.0)]),
};

static PIERCING_ARROW: SpellDef = SpellDef {
    name: "Freccia perforante",
    cooldown: 25.0,
    cast_time: NORMAL,
    range: 0.0,
    targeting: Targeting::Direction,
    look: Look::Arrow,
    steps: &[step(
        0.0,
        Shape::Line {
            length: 10.0,
            width: 1.0,
        },
        &[damage(280.0), inflict(&EXPOSED)],
    )],
};

// Holy staff.

static LIGHT: SpellDef = SpellDef {
    name: "Luce",
    cooldown: RHYTHM,
    cast_time: QUICK,
    range: 7.0,
    targeting: Targeting::Unit(Side::Hostile),
    look: Look::Light,
    steps: &[step(0.0, Shape::Unit, &[damage(46.0)])],
};

static HEAL: SpellDef = SpellDef {
    name: "Cura",
    cooldown: 10.0,
    cast_time: NORMAL,
    range: 7.0,
    targeting: Targeting::Unit(Side::Allied),
    look: Look::Light,
    steps: &[step(0.0, Shape::Unit, &[heal(200.0)])],
};

static HOLY_CIRCLE: SpellDef = SpellDef {
    name: "Cerchio sacro",
    cooldown: 30.0,
    cast_time: NORMAL,
    range: 6.0,
    targeting: Targeting::Ground,
    look: Look::Light,
    steps: &repeat::<5>(
        1.0,
        Shape::Circle { radius: 3.0 },
        &[damage(70.0), heal(60.0)],
    ),
};

// Dragon spear, shared with the dragon except for the scales.

static CLAW: SpellDef = SpellDef {
    name: "Artiglio",
    cooldown: 1.6,
    // A little slower than the others: the dragon's claw must be seen coming.
    cast_time: 0.3,
    range: 0.0,
    targeting: Targeting::Direction,
    look: Look::Slash,
    steps: &[step(
        0.0,
        Shape::Cone {
            length: 3.0,
            angle: 60.0,
        },
        &[damage(54.0)],
    )],
};

static SCALES: SpellDef = SpellDef {
    name: "Scaglie",
    cooldown: 14.0,
    cast_time: INSTANT,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Stone,
    steps: &[step(0.0, Shape::Unit, &[grant(&SCALED)])],
};

static FIRE_BREATH: SpellDef = SpellDef {
    name: "Soffio di fuoco",
    cooldown: 25.0,
    cast_time: SLOW,
    range: 0.0,
    targeting: Targeting::Direction,
    look: Look::Fire,
    steps: &repeat::<4>(
        0.4,
        Shape::Cone {
            length: 8.0,
            angle: 60.0,
        },
        &[damage(90.0), inflict(&BURNED)],
    ),
};

// Helmets.

static PURIFY: SpellDef = SpellDef {
    name: "Purificazione",
    cooldown: 20.0,
    cast_time: INSTANT,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Light,
    steps: &[step(
        0.0,
        Shape::Unit,
        &[Effect {
            side: Side::Allied,
            kind: EffectKind::Cleanse,
        }],
    )],
};

static WAR_CRY: SpellDef = SpellDef {
    name: "Grido di guerra",
    cooldown: 25.0,
    cast_time: INSTANT,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Rage,
    steps: &[step(0.0, Shape::Unit, &[grant(&ENRAGED)])],
};

// Armor.

static STONE_SKIN: SpellDef = SpellDef {
    name: "Pelle di pietra",
    cooldown: 25.0,
    cast_time: INSTANT,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Stone,
    steps: &[step(0.0, Shape::Unit, &[grant(&HARDENED)])],
};

static REGENERATION: SpellDef = SpellDef {
    name: "Rigenerazione",
    cooldown: 25.0,
    cast_time: INSTANT,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Light,
    steps: &repeat::<5>(1.0, Shape::Unit, &[heal(50.0)]),
};

// Shoes.

static SPRINT: SpellDef = SpellDef {
    name: "Scatto",
    cooldown: 15.0,
    cast_time: INSTANT,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Rage,
    steps: &[step(0.0, Shape::Unit, &[grant(&HASTED)])],
};

static FROST_FIELD: SpellDef = SpellDef {
    name: "Campo di gelo",
    cooldown: 18.0,
    cast_time: INSTANT,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Frost,
    steps: &[step(
        0.0,
        Shape::Circle { radius: 3.0 },
        &[inflict(&CHILLED)],
    )],
};

// Enemies and dragon.

static CURSE: SpellDef = SpellDef {
    name: "Maledizione",
    cooldown: 6.0,
    cast_time: NORMAL,
    range: 6.0,
    targeting: Targeting::Unit(Side::Hostile),
    look: Look::Dark,
    steps: &[step(0.0, Shape::Unit, &[damage(40.0), inflict(&CURSED)])],
};

static TAIL_SWEEP: SpellDef = SpellDef {
    name: "Colpo di coda",
    cooldown: 12.0,
    cast_time: HEAVY,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Stone,
    steps: &[step(
        0.8,
        Shape::Circle { radius: 4.0 },
        &[damage(150.0), inflict(&KNOCKED)],
    )],
};

const METEOR_HIT: &[Effect] = &[damage(120.0)];

const fn meteor(index: usize, x: f32, y: f32) -> Step {
    Step {
        at: 0.4 * (index + 1) as f32,
        shape: Shape::Circle { radius: 2.0 },
        offset: (x, y),
        effects: METEOR_HIT,
    }
}

static METEOR_RAIN: SpellDef = SpellDef {
    name: "Pioggia di meteore",
    cooldown: 18.0,
    cast_time: SLOW,
    range: 12.0,
    targeting: Targeting::Ground,
    look: Look::Fire,
    steps: &[
        meteor(0, 0.0, 0.0),
        meteor(1, 3.0, -1.0),
        meteor(2, -1.0, 3.0),
        meteor(3, -3.0, -1.5),
        meteor(4, 1.5, -3.5),
    ],
};

static ROAR: SpellDef = SpellDef {
    name: "Ruggito",
    cooldown: 20.0,
    cast_time: HEAVY,
    range: 0.0,
    targeting: Targeting::Caster,
    look: Look::Rage,
    steps: &[step(
        0.0,
        Shape::Circle { radius: 10.0 },
        &[inflict(&TERRIFIED)],
    )],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_in_order_and_do_something() {
        for id in SpellId::ALL {
            let def = id.def();
            assert!(!def.steps.is_empty(), "{} has no steps", def.name);
            assert!(def.steps.is_sorted_by(|a, b| a.at <= b.at), "{}", def.name);
            assert!(def.steps.iter().all(|step| !step.effects.is_empty()));
        }
    }

    #[test]
    fn descriptions_follow_the_data() {
        let text = SpellId::FireBreath.def().describe();
        assert!(text.contains("cono di 60 gradi lungo 8"), "{text}");
        assert!(text.contains("4 volte 90 danni"), "{text}");
        assert!(text.contains("danni subiti +10% per 6 s"), "{text}");
    }
}
