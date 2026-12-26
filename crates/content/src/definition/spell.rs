//! The language in which every spell is written, whoever casts it.
//!
//! Each field is one feature, and they combine freely: a projectile can be cast
//! while walking, a channelled spell can dash.

use serde::{Deserialize, Serialize};

use super::{Dose, attack::ARMS, status::deals_damage};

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

/// Kind of damage: each has its own defence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum School {
    Physical,
    Magic,
}

/// How the effects reach who they hit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Delivery {
    /// At once, on the area of each step.
    #[default]
    Area,
    /// They fly from the caster and can be dodged. Who is touched receives the
    /// steps, whose shapes are centered on it.
    Projectile {
        /// More than one leave together, spread over `angle` degrees. Each
        /// character is hit by one of them at most.
        count: u8,
        angle: f32,
        /// Tiles per second.
        speed: f32,
        width: f32,
        /// Goes on after the first character it touches.
        pierces: bool,
    },
    /// A ring that grows from the caster up to `range`. Who is reached receives
    /// the steps, whose shapes are centered on it. Walls and tall furniture stop
    /// it: who stands behind them is safe.
    Wave {
        /// Tiles per second.
        speed: f32,
    },
}

/// What the caster can do with its feet during cast and channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Walk {
    Still,
    /// Walks slower: `0.4` means -40%.
    Slowed(f32),
    Free,
}

/// How the spell moves its caster, when it starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Runs in the aimed direction, up to the first obstacle.
    Dash { distance: f32, time: f32 },
    /// Appears farther on in the aimed direction.
    Blink { distance: f32 },
}

/// Area hit by a step.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    /// Only the aimed unit, the one a projectile touches, or the caster for
    /// [`Targeting::Caster`].
    Unit,
    /// The first enemy the caster touches while it dashes, which ends there.
    Contact,
    Circle {
        radius: f32,
    },
    /// `angle` is the full opening, in degrees.
    Cone {
        length: f32,
        angle: f32,
    },
    /// Starts from the origin and goes in the aimed direction.
    Line {
        length: f32,
        width: f32,
    },
    /// Centered on the origin and across the aimed direction.
    Wall {
        length: f32,
        width: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EffectKind {
    Damage(f32),
    Heal(f32),
    RestoreMana(f32),
    Apply(Dose),
    /// Removes every debuff that can be removed.
    Cleanse,
    /// Removes every buff that can be removed.
    Purge,
    /// Tiles away from the caster.
    Push(f32),
    /// Tiles towards the caster, up to right in front of it.
    Pull(f32),
    /// Tiles out of the area, on the side from which one came.
    Repel(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    /// Who must be hit for it to happen.
    pub side: Side,
    pub kind: EffectKind,
    /// It happens to the caster, once for each step that hits someone.
    pub on_caster: bool,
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
    Leaf,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpellDef {
    pub name: &'static str,
    /// Taken from the caster when the spell starts, not when it is interrupted.
    pub mana: f32,
    pub cooldown: f32,
    /// Zero for spells that start at once, without stopping whoever casts them.
    pub cast_time: f32,
    /// Farthest point or unit that can be aimed at, or way of a projectile or of
    /// a wave.
    pub range: f32,
    pub targeting: Targeting,
    pub look: Look,
    pub steps: &'static [Step],

    pub school: Option<School>,
    pub delivery: Delivery,
    /// Seconds in which the caster keeps the spell going. The steps left are
    /// lost when it stops.
    pub channel: f32,
    /// Whether stuns, silences and shoves end cast and channel.
    pub interruptible: bool,
    /// Missing: still, or free for a spell that is only instant.
    pub walk: Option<Walk>,
    /// Seconds without walking after the spell starts.
    pub stand: f32,
    pub motion: Option<Motion>,
    /// Whether what makes arrows stronger works on it.
    pub is_arrow: bool,
    /// Threat that each step adds on every enemy it hits, on top of that of its
    /// damage. Nothing multiplies it.
    pub threat: f32,
    /// What its [`super::Action`] does, for the player.
    pub note: Option<&'static str>,
}

impl SpellDef {
    /// Without any of the features that can be left out.
    pub(crate) const PLAIN: Self = Self {
        name: "",
        mana: 0.0,
        cooldown: 0.0,
        cast_time: 0.0,
        range: 0.0,
        targeting: Targeting::Caster,
        look: Look::Slash,
        steps: &[],
        school: None,
        delivery: Delivery::Area,
        channel: 0.0,
        interruptible: true,
        walk: None,
        stand: 0.0,
        motion: None,
        is_arrow: false,
        threat: 0.0,
        note: None,
    };

    pub(crate) const fn check(&self) {
        assert!(self.mana >= 0.0, "a spell cannot cost less than nothing");
        assert!(self.threat >= 0.0, "a spell cannot take threat away");
        assert!(
            self.threat <= 0.0 || hits_enemies(self.steps),
            "a spell with `threat` needs an effect on enemies"
        );
        // A dodge is complete without steps.
        assert!(
            !self.steps.is_empty() || self.motion.is_some(),
            "a spell needs at least one step"
        );
        let is_dash = matches!(self.motion, Some(Motion::Dash { .. }));
        let flies = matches!(self.delivery, Delivery::Projectile { .. });
        let spreads = matches!(self.delivery, Delivery::Wave { .. });
        let mut index = 0;
        while index < self.steps.len() {
            let step = &self.steps[index];
            assert!(!step.effects.is_empty(), "a step without effects");
            assert!(
                !(flies || spreads) || step.at <= 0.0,
                "the steps of a projectile or of a wave happen when it touches someone"
            );
            assert!(
                index == 0 || self.steps[index - 1].at <= step.at,
                "the steps are not in order of time"
            );
            assert!(
                self.channel <= 0.0 || step.at <= self.channel,
                "a step after the end of the channel"
            );
            assert!(
                self.school.is_some() || !deals_damage(step.effects),
                "a spell that deals damage needs a `school`"
            );
            assert!(
                is_dash || !matches!(step.shape, Shape::Contact),
                "`first_touched` needs a `motion` that dashes"
            );
            index += 1;
        }
        assert!(
            !flies || matches!(self.targeting, Targeting::Direction),
            "a projectile is aimed in a direction"
        );
        assert!(
            !spreads || matches!(self.targeting, Targeting::Caster),
            "a wave starts from its caster, without aiming"
        );
        let is_aimed = matches!(self.targeting, Targeting::Unit(_) | Targeting::Ground);
        assert!(
            (is_aimed || flies || spreads) == (self.range > 0.0),
            "a spell has a `range` only if it aims at a unit or at the ground, flies or spreads"
        );
        assert!(
            self.motion.is_none() || matches!(self.targeting, Targeting::Direction),
            "a spell that moves its caster is aimed in a direction"
        );
        assert!(
            self.interruptible || self.cast_time > 0.0 || self.channel > 0.0,
            "without cast and channel there is nothing to interrupt"
        );
    }

    /// Starts as soon as it is asked. It may still be channelled.
    pub fn is_instant(&self) -> bool {
        self.cast_time <= 0.0
    }

    /// The caster goes on with whatever it was doing.
    pub fn is_effortless(&self) -> bool {
        self.is_instant() && self.channel <= 0.0 && self.motion.is_none()
    }

    pub fn is_channelled(&self) -> bool {
        self.channel > 0.0
    }

    /// Whether its areas move with the caster, instead of staying where the
    /// spell started.
    pub fn follows_caster(&self) -> bool {
        match self.targeting {
            Targeting::Caster => true,
            Targeting::Direction => self.is_channelled() || self.motion.is_some(),
            Targeting::Unit(_) | Targeting::Ground => false,
        }
    }

    pub fn walk(&self) -> Walk {
        self.walk.unwrap_or(if self.is_effortless() {
            Walk::Free
        } else {
            Walk::Still
        })
    }

    /// Seconds between the end of the cast and the last step.
    pub fn duration(&self) -> f32 {
        let last = self.steps.last().map_or(0.0, |step| step.at);
        last.max(self.channel)
    }

    /// Whether some step has effects on the given side.
    pub fn affects(&self, side: Side) -> bool {
        self.effects()
            .any(|effect| effect.side == side && !effect.on_caster)
    }

    /// Distance at which the spell can touch someone.
    pub fn reach(&self) -> f32 {
        if self.range > 0.0 {
            return self.range;
        }
        let dash = match self.motion {
            Some(Motion::Dash { distance, .. }) => distance,
            _ => 0.0,
        };
        self.steps
            .iter()
            .map(|step| match step.shape {
                Shape::Unit => 0.0,
                Shape::Contact => dash,
                Shape::Circle { radius } => radius,
                Shape::Cone { length, .. } | Shape::Line { length, .. } => length,
                Shape::Wall { length, .. } => length / 2.0,
            })
            .fold(0.0, f32::max)
    }

    /// Whether it strikes only who stands next to its caster. Those blows do not
    /// go up or down a cliff, while arrows and magic do.
    pub fn is_close(&self) -> bool {
        self.affects(Side::Hostile) && self.reach() <= ARMS
    }

    pub fn effects(&self) -> impl Iterator<Item = &'static Effect> {
        self.steps.iter().flat_map(|step| step.effects.iter())
    }
}

/// [`SpellDef::affects`] for the enemies, while the game is being compiled.
const fn hits_enemies(steps: &[Step]) -> bool {
    let mut index = 0;
    while index < steps.len() {
        let effects = steps[index].effects;
        let mut other = 0;
        while other < effects.len() {
            if matches!(effects[other].side, Side::Hostile) && !effects[other].on_caster {
                return true;
            }
            other += 1;
        }
        index += 1;
    }
    false
}
