//! The language in which every spell is written, whoever casts it.

use serde::{Deserialize, Serialize};

/// What the caster aims at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Targeting {
    /// Centered on the caster, follows it, starts without aiming.
    Caster,
    /// One character of the given side.
    Unit(Side),
    /// A point on the ground.
    Ground,
    /// A direction from the caster.
    Direction,
}

/// Relationship with the caster. The caster is its own ally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Hostile,
    Allied,
}

/// Area hit by a step.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    /// Only the aimed unit, or the caster for [`Targeting::Caster`].
    Unit,
    Circle {
        radius: f32,
    },
    /// `angle` is the full opening, in degrees.
    Cone {
        length: f32,
        angle: f32,
    },
    Line {
        length: f32,
        width: f32,
    },
}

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EffectKind {
    Damage(f32),
    Heal(f32),
    Apply(&'static StatusDef),
    /// Removes every debuff.
    Cleanse,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    pub side: Side,
    pub kind: EffectKind,
}

/// One moment of a spell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// Seconds after the cast ends.
    pub at: f32,
    pub shape: Shape,
    /// Shift of the area on the ground, in tiles.
    pub offset: (f32, f32),
    pub effects: &'static [Effect],
}

/// How a spell looks. It never changes what the spell does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Slash,
    Arrow,
    Light,
    Fire,
    Frost,
    Dark,
    Stone,
    Rage,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpellDef {
    pub name: &'static str,
    pub cooldown: f32,
    /// Zero for spells that start at once, without stopping whoever casts them.
    pub cast_time: f32,
    /// Farthest point or unit that can be aimed at.
    pub range: f32,
    pub targeting: Targeting,
    pub look: Look,
    pub steps: &'static [Step],
}

impl SpellDef {
    pub fn is_instant(&self) -> bool {
        self.cast_time <= 0.0
    }

    /// Seconds between the end of the cast and the last step.
    pub fn duration(&self) -> f32 {
        self.steps.last().map_or(0.0, |step| step.at)
    }

    /// Whether some step has effects on the given side.
    pub fn affects(&self, side: Side) -> bool {
        self.effects().any(|effect| effect.side == side)
    }

    /// Distance at which the spell can touch someone.
    pub fn reach(&self) -> f32 {
        match self.targeting {
            Targeting::Unit(_) | Targeting::Ground => self.range,
            Targeting::Caster | Targeting::Direction => self
                .steps
                .iter()
                .map(|step| match step.shape {
                    Shape::Unit => 0.0,
                    Shape::Circle { radius } => radius,
                    Shape::Cone { length, .. } | Shape::Line { length, .. } => length,
                })
                .fold(0.0, f32::max),
        }
    }

    pub fn effects(&self) -> impl Iterator<Item = &'static Effect> {
        self.steps.iter().flat_map(|step| step.effects.iter())
    }

    /// Text for the player, built from the same data that runs the spell.
    pub fn describe(&self) -> String {
        let mut lines = vec![self.describe_aim()];
        // Identical steps are told once, with their count.
        let mut index = 0;
        while index < self.steps.len() {
            let step = &self.steps[index];
            let count = self.steps[index..]
                .iter()
                .take_while(|other| other.effects == step.effects)
                .count();
            for effect in step.effects {
                lines.push(describe_effect(effect, count));
            }
            index += count;
        }
        let cast = if self.is_instant() {
            "istantanea".to_owned()
        } else {
            format!("lancio {} s", number(self.cast_time))
        };
        lines.push(format!("Ricarica {} s, {cast}", number(self.cooldown)));
        lines.join("\n")
    }

    fn describe_aim(&self) -> String {
        let shape = self.steps.first().map_or(Shape::Unit, |step| step.shape);
        let area = match shape {
            Shape::Unit => String::new(),
            Shape::Circle { radius } => format!(", cerchio di raggio {}", number(radius)),
            Shape::Cone { length, angle } => {
                format!(", cono di {} gradi lungo {}", number(angle), number(length))
            }
            Shape::Line { length, width } => {
                format!(", linea lunga {} e larga {}", number(length), number(width))
            }
        };
        let aim = match self.targeting {
            // Players have no allies but themselves.
            Targeting::Caster | Targeting::Unit(Side::Allied) => "Su di te".to_owned(),
            Targeting::Unit(Side::Hostile) => format!("Un nemico entro {}", number(self.range)),
            Targeting::Ground => format!("Un punto entro {}", number(self.range)),
            Targeting::Direction => "In una direzione".to_owned(),
        };
        aim + &area
    }
}

fn describe_effect(effect: &Effect, count: usize) -> String {
    let times = if count > 1 {
        format!("{count} volte ")
    } else {
        String::new()
    };
    match effect.kind {
        EffectKind::Damage(amount) => format!("{times}{} danni", number(amount)),
        EffectKind::Heal(amount) => format!("{times}cura {}", number(amount)),
        EffectKind::Cleanse => "Rimuove tutti i debuff".to_owned(),
        EffectKind::Apply(status) => describe_status(status),
    }
}

fn describe_status(status: &StatusDef) -> String {
    let mut parts = Vec::new();
    if status.stun {
        parts.push("stordisce".to_owned());
    }
    for (label, value) in [
        ("danni inflitti", status.dealt),
        ("danni subiti", status.taken),
        ("movimento", status.speed),
    ] {
        if value != 0.0 {
            parts.push(format!("{label} {:+.0}%", value * 100.0));
        }
    }
    format!(
        "{}: {} per {} s",
        status.name,
        parts.join(", "),
        number(status.duration)
    )
}

/// Shows decimals only when there are some.
fn number(value: f32) -> String {
    if value.fract().abs() < 0.05 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}").replace('.', ",")
    }
}
