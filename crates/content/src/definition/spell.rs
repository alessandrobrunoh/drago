//! The language in which every spell is written, whoever casts it.

use serde::{Deserialize, Serialize};

use super::StatusDef;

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

impl Step {
    /// The same step, this many seconds after the cast ends.
    pub const fn after(self, at: f32) -> Self {
        Self { at, ..self }
    }

    /// The same step, moved on the ground.
    pub const fn moved(self, x: f32, y: f32) -> Self {
        Self {
            offset: (x, y),
            ..self
        }
    }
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
    /// What it costs to players. Enemies have no mana and pay nothing.
    pub mana: f32,
    /// Farthest point or unit that can be aimed at.
    pub range: f32,
    pub targeting: Targeting,
    pub look: Look,
    pub steps: &'static [Step],
}

impl SpellDef {
    /// Only mana and range can be left out: the rest is always written.
    pub(crate) const PLAIN: Self = Self {
        name: "",
        cooldown: 0.0,
        cast_time: 0.0,
        mana: 0.0,
        range: 0.0,
        targeting: Targeting::Caster,
        look: Look::Slash,
        steps: &[],
    };

    pub(crate) const fn check(&self) {
        assert!(!self.steps.is_empty(), "a spell needs at least one step");
        assert!(self.mana >= 0.0, "a spell cannot give mana back");
        let mut index = 0;
        while index < self.steps.len() {
            let step = &self.steps[index];
            assert!(!step.effects.is_empty(), "a step without effects");
            assert!(
                index == 0 || self.steps[index - 1].at <= step.at,
                "the steps are not in order of time"
            );
            index += 1;
        }
        let is_aimed = matches!(self.targeting, Targeting::Unit(_) | Targeting::Ground);
        assert!(
            is_aimed == (self.range > 0.0),
            "a spell has a `range` only if it aims at a unit or at the ground"
        );
    }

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

    /// Whether it strikes only who stands next to its caster. Those blows do not
    /// go up or down a cliff, while arrows and magic do.
    pub fn is_close(&self) -> bool {
        const ARMS: f32 = 3.0;
        self.affects(Side::Hostile) && self.reach() <= ARMS
    }

    pub fn effects(&self) -> impl Iterator<Item = &'static Effect> {
        self.steps.iter().flat_map(|step| step.effects.iter())
    }
}
