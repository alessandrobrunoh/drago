//! The language in which every spell is written, whoever casts it.
//!
//! Each field is one feature, and they combine freely: a projectile can be cast
//! while walking, a channelled spell can dash.

use serde::{Deserialize, Serialize};

use super::{Control, Dose, attack::ARMS, status::deals_damage};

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
    /// Two ground points: the first places the area, the second gives its
    /// direction.
    TwoPoints,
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
    /// Moves only in a direction that avoids moving forward.
    Dodge {
        distance: f32,
        direction: DodgeDirection,
    },
}

/// Allowed directions for an evasive movement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DodgeDirection {
    /// Backward or sideways, never toward the aimed target.
    BackOrSide,
    /// Directly backward from the caster.
    Back,
}

/// Area hit by a step.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    /// Only the aimed unit, the one a projectile touches, or the caster for
    /// [`Targeting::Caster`].
    Unit,
    /// The first enemy the caster touches while it dashes, which ends there.
    Contact,
    /// The corridor traversed by a dash, including every character crossed.
    Path {
        length: f32,
        width: f32,
    },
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
    /// Bonus damage when the target already has this status.
    ConditionalDamage {
        status: crate::StatusId,
        amount: f32,
    },
    Heal(f32),
    /// Heals the caster independently of the characters hit by the step.
    HealCaster(f32),
    RestoreMana(f32),
    Apply(Dose),
    /// Apply a status after this many hits on the same target within a window.
    ApplyAfterHits {
        dose: Dose,
        hits: u8,
        within: f32,
    },
    /// Apply a status on this cast in a recast sequence.
    ApplyOnRecast {
        dose: Dose,
        cast: u8,
    },
    /// Gives the caster this much shield for each hostile target hit.
    ShieldPerTarget {
        amount: f32,
        duration: f32,
    },
    /// Removes every debuff that can be removed.
    Cleanse,
    /// Removes one debuff, the first that can be removed.
    CleanseOne,
    /// Removes every buff that can be removed.
    Purge,
    /// Tiles away from the caster.
    Push(f32),
    /// Tiles towards the caster, up to right in front of it.
    Pull(f32),
    /// Pulls the target to a point this many tiles ahead of the caster.
    PullToPoint(f32),
    /// Pulls the target toward the center of the affected area by at most this
    /// many tiles.
    PullToCenter(f32),
    /// Tiles out of the area, on the side from which one came.
    Repel(f32),
    /// Prevents characters on this side from passing through the persistent
    /// area that carries the effect.
    DenyPassage,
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
    /// Additional shift along the aimed direction, in tiles.
    pub aim_offset: f32,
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

    /// Shifts the area along the cast direction.
    pub const fn forward(self, tiles: f32) -> Self {
        Self {
            aim_offset: tiles,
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

/// How a spell scales with the ordered characters it hits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Escalation {
    /// Add `per_target` for each hit beginning at `starts_at`, up to
    /// `max_bonus`. For example, `starts_at: 3` adds the first bonus to hit 3.
    Area {
        starts_at: usize,
        per_target: f32,
        max_bonus: f32,
    },
    /// A special ordered sequence, then `default_multiplier` for later hits.
    Ordered {
        multipliers: &'static [f32],
        default_multiplier: f32,
    },
}

/// A spell that can be cast again briefly before its cooldown starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recast {
    /// Seconds after the first cast in which another cast is allowed.
    pub within: f32,
    /// Maximum number of casts in the sequence.
    pub count: u8,
    /// Cooldown after using 1, 2, ... casts.
    pub cooldowns: &'static [f32],
}

/// A spell that remains active while toggled on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toggle {
    /// Mana consumed each second while active.
    pub mana_per_second: f32,
    /// Seconds between effect pulses while active.
    pub every: f32,
    /// Cooldown after it is switched off, runs out of mana or time.
    pub cooldown: f32,
    /// Seconds it stays on at most.
    pub duration: f32,
}

impl Toggle {
    /// Mana that each pulse costs, paid as it starts.
    pub fn price(&self) -> f32 {
        self.mana_per_second * self.every
    }
}

/// When an armed spell releases its steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Trigger {
    /// Resolve steps at their `at` times.
    #[default]
    Timed,
    /// Wait for the first character on this side to enter the area.
    FirstEligible { side: Side, timeout: f32 },
}

/// A persistent mark left by a spell's area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trail {
    /// Step whose origin and direction place the trail.
    pub origin: TrailOrigin,
    /// Geometry of each pulse.
    pub shape: Shape,
    /// Shift from the step origin, in tiles.
    pub offset: (f32, f32),
    /// Whether the area moves with the caster instead of staying in place.
    pub follows_caster: bool,
    /// Seconds before the mark disappears.
    pub duration: f32,
    /// Seconds between repeated effects; zero means one continuous area.
    pub every: f32,
    /// Rune-specific effects applied to each point of the trail.
    pub effects: &'static [Effect],
}

/// Where a persistent area is anchored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrailOrigin {
    /// The caster's location when the spell is released.
    Caster,
    /// The target position of a ground-targeted spell.
    Target,
    /// The origin and direction of one of the spell's steps.
    Step(usize),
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
    /// Maximum number of distinct targets; zero means unlimited.
    pub max_targets: usize,
    /// Optional ordered scaling of each hit.
    pub escalation: Option<Escalation>,
    /// Optional short recast sequence.
    pub recast: Option<Recast>,
    /// Optional held/toggled lifecycle and mana drain.
    pub toggle: Option<Toggle>,
    /// Whether steps resolve by time or by an armed area's first eligible hit.
    pub trigger: Trigger,
    /// Lifetime of an area after it is created.
    pub area_duration: f32,
    /// Optional lingering trail left behind a moving or expanding area.
    pub trail: Option<Trail>,
    /// Channelled only as long as the key is held down.
    pub held: bool,
    /// Controls that do not keep from casting it: stun and shove only.
    pub even_while: &'static [Control],
    /// An area cast around the caster that stays where it was placed, instead of
    /// following them.
    pub anchored: bool,
}

impl SpellDef {
    /// Builds a rune-specific static definition without copying its targeting
    /// and timing metadata.
    pub const fn with_runic_effects(
        self,
        look: Look,
        steps: &'static [Step],
        trail_effects: Option<&'static [Effect]>,
        trigger: Option<Trigger>,
    ) -> Self {
        let trail = match (self.trail, trail_effects) {
            (Some(trail), Some(effects)) => Some(Trail { effects, ..trail }),
            (trail, _) => trail,
        };
        let trigger = match trigger {
            Some(trigger) => trigger,
            None => self.trigger,
        };
        let variant = Self {
            look,
            steps,
            trail,
            trigger,
            ..self
        };
        variant.check();
        variant
    }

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
        max_targets: 0,
        escalation: None,
        recast: None,
        toggle: None,
        trigger: Trigger::Timed,
        area_duration: 0.0,
        trail: None,
        held: false,
        even_while: &[],
        anchored: false,
    };

    pub(crate) const fn check(&self) {
        assert!(
            !self.held || self.channel > 0.0,
            "a `held` spell needs the longest time of its `channel`"
        );
        assert!(self.mana >= 0.0, "a spell cannot cost less than nothing");
        assert!(self.threat >= 0.0, "a spell cannot take threat away");
        assert!(
            self.area_duration >= 0.0,
            "an area cannot last less than nothing"
        );
        if let Some(recast) = self.recast {
            assert!(recast.within > 0.0, "a recast needs a positive window");
            assert!(recast.count > 0, "a recast needs at least one cast");
            assert!(
                recast.cooldowns.len() == recast.count as usize,
                "a recast needs one cooldown for each cast count"
            );
        }
        if let Some(toggle) = self.toggle {
            // Without a price nobody would ever switch it off.
            assert!(toggle.mana_per_second > 0.0, "a toggle needs a price");
            assert!(
                toggle.every > 0.0,
                "a toggle needs a positive pulse interval"
            );
            assert!(
                toggle.cooldown >= 0.0,
                "a toggle cannot have a negative cooldown"
            );
            assert!(toggle.duration > 0.0, "a toggle needs a duration");
        }
        assert!(
            !self.anchored || matches!(self.targeting, Targeting::Caster),
            "only an area around the caster needs to be `anchored`"
        );
        if let Trigger::FirstEligible { timeout, .. } = self.trigger {
            assert!(timeout > 0.0, "an armed area needs a positive timeout");
        }
        if let Some(trail) = self.trail {
            assert!(trail.duration > 0.0, "a trail needs a positive duration");
            assert!(trail.every >= 0.0, "a trail cannot pulse before it exists");
            assert!(
                !trail.effects.is_empty(),
                "a trail needs at least one effect"
            );
            if let TrailOrigin::Step(index) = trail.origin {
                assert!(index < self.steps.len(), "a trail needs an existing step");
            }
        }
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
            assert!(
                is_dash || !matches!(step.shape, Shape::Path { .. }),
                "a path shape needs a dash"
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
        let is_aimed = matches!(
            self.targeting,
            Targeting::Unit(_) | Targeting::Ground | Targeting::TwoPoints
        );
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
            Targeting::Caster => !self.anchored,
            Targeting::Direction => self.is_channelled() || self.motion.is_some(),
            Targeting::Unit(_) | Targeting::Ground | Targeting::TwoPoints => false,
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
        self.reach_after(match self.motion {
            Some(Motion::Dash { distance, .. })
            | Some(Motion::Blink { distance })
            | Some(Motion::Dodge { distance, .. }) => distance,
            _ => 0.0,
        })
    }

    /// Distance at which it can touch someone, from where the caster was before
    /// going `movement` forward.
    fn reach_after(&self, movement: f32) -> f32 {
        if self.range > 0.0 {
            return self.range;
        }
        self.steps
            .iter()
            .map(|step| match step.shape {
                Shape::Unit => movement,
                Shape::Contact => movement,
                Shape::Path { length, .. } => length,
                Shape::Circle { radius } => movement + radius,
                Shape::Cone { length, .. } | Shape::Line { length, .. } => movement + length,
                Shape::Wall { length, .. } => movement + length / 2.0,
            })
            .fold(0.0, f32::max)
    }

    /// Whether it strikes only who stands next to its caster. Those blows do not
    /// go up or down a cliff, while arrows and magic do. A dash brings the caster
    /// closer, it does not make their arms longer.
    pub fn is_close(&self) -> bool {
        let reach = match self.motion {
            Some(Motion::Dash { .. }) => self.reach_after(0.0),
            _ => self.reach(),
        };
        self.affects(Side::Hostile) && reach <= ARMS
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
