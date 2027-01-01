use serde::{Deserialize, Serialize};

use super::{Effect, EffectKind, School};

/// Longest stun. The resistance to control keeps the next ones shorter.
pub const LONGEST_STUN: f32 = 2.0;

/// Ways to take from a character part of its freedom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Control {
    Stun,
    Root,
    Silence,
    /// Pushes and pulls.
    Shove,
    Slow,
    /// Only for who is moved by the game.
    Taunt,
}

/// Arrows that burst on who they hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowBurst {
    pub radius: f32,
    /// Shots that burst before the status ends. One that hits many people counts
    /// once. Zero for no limit.
    pub shots: u8,
    /// Share of damage added to the arrow.
    pub bonus: f32,
    /// Share of the damage of the arrow dealt by the burst.
    pub share: f32,
    /// Whether the share is of the damage with the bonus already in it.
    pub boosted: bool,
    /// Flat damage dealt to each character in the burst.
    pub damage: f32,
    /// Flat healing given to each ally in the burst.
    pub healing: f32,
    /// Optional status applied to each character in the burst.
    pub status: Option<Dose>,
}

/// Temporary change to a character. Changes are added to 1: `-0.3` means -30%.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatusDef {
    pub name: &'static str,
    pub is_debuff: bool,
    pub duration: f32,

    /// What happens each time it is given, not when it is only renewed.
    pub on_apply: &'static [Effect],
    /// What happens every [`Self::every`] seconds.
    pub tick: &'static [Effect],
    pub every: f32,
    /// Radius around the status bearer where `aura_tick` affects characters.
    pub aura_radius: f32,
    /// Effects applied around the bearer while this status is active.
    pub aura_tick: &'static [Effect],
    /// Seconds between aura effects.
    pub aura_every: f32,
    /// Kind of the damage it deals.
    pub school: Option<School>,
    /// How many times it can be on the same character, whoever gives it.
    pub max_stacks: u8,
    /// Seconds in which it cannot come back, once it is over.
    pub immunity: f32,
    /// Whether `cleanse()` removes it from an ally, or `purge()` from an enemy.
    pub cleansable: bool,
    /// Whether it stays after a death and a battle, and is saved for the next
    /// visit. Its time passes only while the character is in the world.
    pub persist_death: bool,
    /// Whether it is saved for the next visit, but not kept after a death.
    pub persist_logout: bool,
    /// A food: only one at a time, the new one takes the place of the old one.
    pub meal: bool,

    /// Blocks walking, spells and attacks.
    pub stun: bool,
    /// Blocks walking and the spells that move who casts them.
    pub root: bool,
    /// Blocks spells.
    pub silence: bool,
    /// Who is moved by the game attacks whoever gave this.
    pub taunt: bool,

    /// Change to the damage the character deals.
    pub dealt: f32,
    /// Change to damage dealt by the automatic attack.
    pub attack_dealt: f32,
    /// Change to damage dealt by primary/Q spells.
    pub primary_dealt: f32,
    /// Change to the damage the character takes.
    pub taken: f32,
    /// Change to the damage taken from players only, on top of `taken`.
    pub taken_from_players: f32,
    pub heal_dealt: f32,
    /// Change to healing done by primary/Q spells.
    pub primary_heal: f32,
    /// Healing done to the caster by each automatic attack.
    pub attack_heal: f32,
    pub heal_taken: f32,
    pub physical_defence: f32,
    pub magic_defence: f32,
    /// Change to the walking speed.
    pub speed: f32,
    pub attack_speed: f32,
    /// Change to the Fame that the character earns.
    pub fame: f32,
    pub max_health: f32,
    pub mana_regen: f32,

    /// Damage absorbed before health.
    pub shield: f32,
    /// A shield as large as this share of the health of the bearer, whoever
    /// gives it.
    pub health_shield: f32,
    /// Change to the length of the cooldowns while they run: `-0.8` means that
    /// they last 80% less, so they go five times as fast.
    pub cooldowns: f32,
    /// Share of the damage dealt that comes back as health.
    pub lifesteal: f32,
    /// Share of the damage taken that goes back to its author.
    pub reflect: f32,
    pub immune_to: &'static [Control],
    /// Nothing from outside reaches the bearer: no damage, healing, shield,
    /// buff, debuff, control or movement, from enemies and allies alike. What is
    /// already on it keeps its time and does no harm. The bearer can neither
    /// move nor act until it ends.
    pub untouchable: bool,
    /// Nothing that enemies do reaches the bearer, who is free to move and act.
    /// Allies still do.
    pub evasive: bool,
    /// Each author holds one stack of their own, which goes away [`Self::duration`]
    /// after they last gave it, whoever else keeps the status going.
    pub stacks_apart: bool,
    pub arrow_burst: Option<ArrowBurst>,
    /// Enemy projectiles go no further than who carries it.
    pub stops_projectiles: bool,
    /// Share cut from all the damage of the first enemy cast that touches the
    /// bearer, which ends the status. Zero for none.
    pub parries: f32,
    /// Longest time in a row, renewals included, after which `immunity` starts.
    /// Zero for no limit: then `immunity` starts however it ends.
    pub longest: f32,
}

impl StatusDef {
    pub(crate) const BUFF: Self = Self {
        name: "",
        is_debuff: false,
        duration: 0.0,
        on_apply: &[],
        tick: &[],
        every: 1.0,
        aura_radius: 0.0,
        aura_tick: &[],
        aura_every: 1.0,
        school: None,
        max_stacks: 1,
        immunity: 0.0,
        cleansable: true,
        persist_death: false,
        persist_logout: false,
        meal: false,
        stun: false,
        root: false,
        silence: false,
        taunt: false,
        dealt: 0.0,
        attack_dealt: 0.0,
        primary_dealt: 0.0,
        taken: 0.0,
        taken_from_players: 0.0,
        heal_dealt: 0.0,
        primary_heal: 0.0,
        attack_heal: 0.0,
        heal_taken: 0.0,
        physical_defence: 0.0,
        magic_defence: 0.0,
        speed: 0.0,
        attack_speed: 0.0,
        fame: 0.0,
        max_health: 0.0,
        mana_regen: 0.0,
        shield: 0.0,
        health_shield: 0.0,
        cooldowns: 0.0,
        lifesteal: 0.0,
        reflect: 0.0,
        immune_to: &[],
        untouchable: false,
        evasive: false,
        stacks_apart: false,
        arrow_burst: None,
        stops_projectiles: false,
        parries: 0.0,
        longest: 0.0,
    };

    pub(crate) const DEBUFF: Self = Self {
        is_debuff: true,
        ..Self::BUFF
    };

    /// Whether it takes away part of the freedom to act, slows excluded. These
    /// follow the resistance to control and nothing else.
    pub const fn is_control(&self) -> bool {
        self.stun || self.root || self.silence || self.taunt
    }

    /// Whether it absorbs damage. It ends together with its shield.
    pub const fn is_shield(&self) -> bool {
        self.shield > 0.0 || self.health_shield > 0.0
    }

    /// Whether what is left of it is saved for the next visit.
    pub const fn is_saved(&self) -> bool {
        self.persist_death || self.persist_logout
    }

    /// Every kind of control it contains.
    pub fn controls(&self) -> impl Iterator<Item = Control> {
        [
            (self.stun, Control::Stun),
            (self.root, Control::Root),
            (self.silence, Control::Silence),
            (self.taunt, Control::Taunt),
            (self.is_debuff && self.speed < 0.0, Control::Slow),
        ]
        .into_iter()
        .filter_map(|(is_there, control)| is_there.then_some(control))
    }

    pub(crate) const fn check(&self) {
        assert!(self.duration > 0.0, "a status needs a duration");
        assert!(self.every > 0.0, "`every` must be more than zero");
        assert!(self.max_stacks > 0, "`max_stacks` starts from 1");
        assert!(
            !self.stun || self.duration <= LONGEST_STUN,
            "a stun lasts at most 2 seconds"
        );
        assert!(
            self.cooldowns > -1.0 && self.cooldowns <= 0.0,
            "`cooldowns` is a share taken away from them"
        );
        assert!(
            !self.is_control() || (self.max_stacks == 1 && self.immunity <= 0.0),
            "stun, root, silence and taunt have no stacks and no `immunity` of their own"
        );
        assert!(
            self.school.is_some()
                || !(deals_damage(self.on_apply)
                    || deals_damage(self.tick)
                    || deals_damage(self.aura_tick)),
            "a status that deals damage needs a `school`"
        );
        assert!(
            !self.is_saved()
                || !(self.is_debuff
                    || self.cleansable
                    || self.max_stacks > 1
                    || self.is_shield()
                    || !self.on_apply.is_empty()
                    || !self.tick.is_empty()),
            "with `persist_death` or `persist_logout` only the time left is saved: it is for a \
             buff with `cleansable = false`, without stacks, shield, `on_apply` and `tick`"
        );
        if let Some(burst) = &self.arrow_burst {
            // So that against one target it never does more than twice as much.
            let share = if burst.boosted {
                burst.share * (1.0 + burst.bonus)
            } else {
                burst.share
            };
            assert!(
                burst.bonus + share <= 1.0,
                "bonus and burst together are at most as strong as the arrow"
            );
        }
        let changes = self.dealt != 0.0
            || self.attack_dealt != 0.0
            || self.primary_dealt != 0.0
            || self.primary_heal != 0.0
            || self.attack_heal != 0.0
            || self.taken != 0.0
            || self.taken_from_players != 0.0
            || self.heal_dealt != 0.0
            || self.heal_taken != 0.0
            || self.physical_defence != 0.0
            || self.magic_defence != 0.0
            || self.speed != 0.0
            || self.attack_speed != 0.0
            || self.fame != 0.0
            || self.max_health != 0.0
            || self.mana_regen != 0.0;
        let acts = !self.on_apply.is_empty()
            || !self.tick.is_empty()
            || !self.aura_tick.is_empty()
            || self.is_shield()
            || self.cooldowns != 0.0
            || self.lifesteal > 0.0
            || self.reflect > 0.0
            || !self.immune_to.is_empty()
            || self.untouchable
            || self.evasive
            || self.arrow_burst.is_some()
            || self.stops_projectiles
            || self.parries > 0.0;
        assert!(
            self.parries >= 0.0 && self.parries <= 1.0,
            "`parries` is a share of the damage"
        );
        assert!(
            self.is_control() || changes || acts,
            "a status must change something"
        );
    }
}

pub(super) const fn deals_damage(effects: &[Effect]) -> bool {
    let mut index = 0;
    while index < effects.len() {
        if matches!(
            effects[index].kind,
            EffectKind::Damage(_) | EffectKind::ConditionalDamage { .. }
        ) {
            return true;
        }
        index += 1;
    }
    false
}

/// A status as a spell gives it: with its own values, or with others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dose {
    pub def: &'static StatusDef,
    pub duration: f32,
    /// Damage of each tick, instead of what the status says.
    pub damage: Option<f32>,
    /// Healing of each tick, instead of what the status says.
    pub healing: Option<f32>,
    pub shield: f32,
}

impl Dose {
    pub const fn new(def: &'static StatusDef) -> Self {
        Self {
            def,
            duration: def.duration,
            damage: None,
            healing: None,
            shield: def.shield,
        }
    }

    /// The same status for this many seconds.
    pub const fn lasting(self, duration: f32) -> Self {
        assert!(
            !self.def.stun || duration <= LONGEST_STUN,
            "a stun lasts at most 2 seconds"
        );
        Self { duration, ..self }
    }

    /// The same status with this damage at each tick.
    pub const fn dealing(self, damage: f32) -> Self {
        assert!(deals_damage(self.def.tick), "this status deals no damage");
        Self {
            damage: Some(damage),
            ..self
        }
    }

    /// The same status with this healing at each tick.
    pub const fn healing(self, healing: f32) -> Self {
        Self {
            healing: Some(healing),
            ..self
        }
    }

    /// The same status with a shield of this size.
    pub const fn shielding(self, shield: f32) -> Self {
        assert!(self.def.shield > 0.0, "this status is not a shield");
        Self { shield, ..self }
    }
}
