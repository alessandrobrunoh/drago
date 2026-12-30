//! The head of each fighter. It asks for what a person could ask for, with the
//! same [`PlayerCommand`]s, so cooldowns, mana, cast times and reach are those
//! of the game.

use bevy::prelude::*;
use bevy_replicon::prelude::FromClient;
use drago_rules::{
    actors::{
        Mover, Position,
        player::{Order, PlayerCommand},
    },
    combat::{
        cast::{Aim, Casting, Channeling, Cooldowns, check},
        definition::Shape,
        mana::Mana,
        spells::SpellId,
        status::Statuses,
    },
    items::{catalog::Rune, inventory::Inventory},
    world::random::Rng,
};

use crate::{
    Clash,
    army::{Army, Danger, Mind, Seen},
    caller::{FLANK, Squad, Stage},
    field::Field,
    roster::Role,
    spells::{self, At, Entry, Purpose},
    tally::Tally,
};

/// Each head thinks once in this many steps, five times a second, each at its
/// own moment.
const THOUGHT: u64 = 12;
/// Seconds after a defence in which the call to answer counts as done.
const ANSWERED: f32 = 4.5;
/// Tiles below which a leap lands beyond those it should reach.
const SHORTEST_JUMP: f32 = 3.2;
/// Tiles within which a strip can start.
const STRETCH: f32 = 4.8;

type Own = (
    &'static Position,
    &'static Mana,
    &'static Cooldowns,
    &'static Statuses,
    &'static Inventory,
    &'static Mover,
    &'static Order,
    Has<Casting>,
    Option<&'static Channeling>,
);

pub fn think(
    clash: Res<Clash>,
    field: Res<Field>,
    tally: Res<Tally>,
    mut army: ResMut<Army>,
    mut rng: ResMut<Rng>,
    own: Query<Own>,
    mut out: MessageWriter<FromClient<PlayerCommand>>,
) {
    let army = &mut *army;
    let count = army.minds.len();
    for turn in 0..count {
        // Neither side always moves first.
        let me = if (clash.step / THOUGHT).is_multiple_of(2) {
            turn
        } else {
            count - 1 - turn
        };
        // The two of a mirrored pair think in the same step.
        if (me as u64 / 2) % THOUGHT != clash.step % THOUGHT {
            continue;
        }
        let mind = army.minds[me];
        if mind.is_played || !army.seen[me].is_alive {
            continue;
        }
        let Ok((position, mana, cooldowns, statuses, inventory, mover, order, casting, channeling)) =
            own.get(mind.entity)
        else {
            continue;
        };
        let mut head = Head {
            me,
            mind,
            army,
            squad: &army.squads[mind.squad],
            field: &field,
            clock: clash.clock,
            at: position.0,
            mana,
            cooldowns,
            statuses,
            inventory,
            going_to: mover.destination(),
            order: *order,
            asked: Vec::new(),
            is_busy: false,
            has_cast: false,
            is_holding: false,
        };
        // The phalanx is held while walking, with room for what is instant. Any
        // other channel takes all the attention.
        let holds = channeling.is_some_and(|channel| channel.spell == SpellId::Phalanx);
        if tally.over.is_some() {
            if mover.is_moving() || *order != Order::None {
                head.ask(PlayerCommand::Stop);
            }
        } else if clash.clock < 1.0 {
            head.ask(mind.build.meal());
        } else if !casting && (channeling.is_none() || holds) {
            head.is_holding = holds;
            head.act(&mut rng);
        }
        let (mut asked, evasion) = (head.asked, head.mind.evasion);
        // A walk drops the spell waiting to start: the spell is asked last.
        asked.sort_by_key(|command| matches!(command, PlayerCommand::Cast { .. }));
        army.minds[me].evasion = evasion;
        out.write_batch(asked.into_iter().map(|message| FromClient {
            client_id: mind.client,
            message,
        }));
    }
}

struct Head<'a> {
    me: usize,
    mind: Mind,
    army: &'a Army,
    squad: &'a Squad,
    field: &'a Field,
    clock: f32,
    at: Vec2,
    mana: &'a Mana,
    cooldowns: &'a Cooldowns,
    statuses: &'a Statuses,
    inventory: &'a Inventory,
    going_to: Option<Vec2>,
    order: Order,
    asked: Vec<PlayerCommand>,
    /// A spell that takes time is asked: nothing else until the next thought.
    is_busy: bool,
    /// The game keeps one spell waiting for each character: one a thought.
    has_cast: bool,
    /// The phalanx is up: only instant spells.
    is_holding: bool,
}

impl<'a> Head<'a> {
    fn ask(&mut self, command: PlayerCommand) {
        self.asked.push(command);
    }

    fn seen(&self) -> &'a Seen {
        &self.army.seen[self.me]
    }

    fn rune(&self) -> Option<Rune> {
        self.inventory.weapon_rune(false)
    }

    fn knows(&self, spell: SpellId) -> bool {
        self.inventory.knows(spell, false)
    }

    /// The first spell for this that is ready, wherever it is aimed.
    fn ready(&self, purpose: Purpose) -> Option<&'static Entry> {
        spells::for_purpose(purpose, self.rune()).find(|entry| self.can(entry.spell))
    }

    fn can(&self, spell: SpellId) -> bool {
        let rune = self.rune();
        self.knows(spell)
            // Casting a toggle that is on would switch it off.
            && !self.cooldowns.is_on(spell)
            && check(
                spell,
                rune,
                self.cooldowns,
                Some(self.mana),
                self.statuses,
                None,
            )
            .is_ok()
    }

    /// Whether this spell can be the one of this thought.
    fn may_cast(&self, spell: SpellId) -> bool {
        let def = spell.runic_def(self.rune());
        !self.has_cast && (!self.is_holding || def.is_effortless()) && self.can(spell)
    }

    fn note_cast(&mut self, spell: SpellId) {
        let def = spell.runic_def(self.rune());
        self.has_cast = true;
        self.is_busy = !def.is_effortless();
    }

    /// Casts at a point, if it is ready and no other spell was asked for.
    fn cast(&mut self, spell: SpellId, point: Vec2) -> bool {
        // The cataclysm lies along the line, with its middle on the point.
        if spell == SpellId::RunicCataclysm {
            return self.stretch(spell, point - Field::LINE * 3.5, Field::LINE);
        }
        self.aim(spell, point, None)
    }

    /// Casts a strip that starts from a point and goes this way.
    fn stretch(&mut self, spell: SpellId, from: Vec2, way: Vec2) -> bool {
        self.aim(spell, from, Some(from + way))
    }

    fn aim(&mut self, spell: SpellId, point: Vec2, second_point: Option<Vec2>) -> bool {
        if !self.may_cast(spell) {
            return false;
        }
        self.note_cast(spell);
        self.ask(PlayerCommand::Cast {
            spell,
            aim: Aim {
                point,
                second_point,
                unit: None,
            },
        });
        true
    }

    /// Casts the first spell of the table with this purpose that is ready and
    /// of use on the point.
    fn use_for(&mut self, purpose: Purpose, point: Vec2) -> bool {
        for entry in spells::for_purpose(purpose, self.rune()) {
            let away = self.at.distance(point);
            // A jump would go past who is too close.
            let is_too_close = entry.at == At::Landing && away < SHORTEST_JUMP;
            if away > entry.reach || is_too_close || !self.can(entry.spell) {
                continue;
            }
            let is_cast = match entry.at {
                At::Point | At::Landing => self.cast(entry.spell, point),
                At::Myself | At::Foes | At::Friends => self.cast(entry.spell, self.at),
                At::Friend => self.cast_on_friend(entry.spell, point),
            };
            if is_cast {
                return true;
            }
        }
        false
    }

    /// On the most hurt friend near the point.
    fn cast_on_friend(&mut self, spell: SpellId, point: Vec2) -> bool {
        let friend = self
            .friends()
            .filter(|(_, seen)| seen.at.distance(point) <= 3.5)
            .min_by(|a, b| a.1.fraction.total_cmp(&b.1.fraction));
        let Some((friend, seen)) = friend else {
            return false;
        };
        if !self.may_cast(spell) {
            return false;
        }
        self.note_cast(spell);
        self.ask(PlayerCommand::Cast {
            spell,
            aim: Aim {
                point: seen.at,
                second_point: None,
                unit: Some(self.army.minds[friend].entity),
            },
        });
        true
    }

    /// The first of these spells that can be cast.
    fn any(&mut self, spells: &[SpellId], point: Vec2) -> bool {
        spells.iter().any(|&spell| self.cast(spell, point))
    }

    fn go(&mut self, to: Vec2) {
        if self.is_busy {
            return;
        }
        let to = self.field.hold(to);
        // Small changes of mind would make them tremble.
        if self.at.distance(to) < 0.7 || self.going_to.is_some_and(|end| end.distance(to) < 0.9) {
            return;
        }
        self.ask(PlayerCommand::MoveTo(to));
    }

    fn attack(&mut self, foe: usize) {
        let entity = self.army.minds[foe].entity;
        if self.order != Order::Attack(entity) {
            self.ask(PlayerCommand::Attack(entity));
        }
    }

    /// The way towards the enemy.
    fn forward(&self) -> Vec2 {
        Field::AXIS * crate::field::direction(self.mind.side)
    }

    fn slot_behind(&self, extra: f32) -> Vec2 {
        self.field.at(
            self.mind.side,
            self.squad.front - self.mind.depth - extra,
            self.squad.lane + self.mind.across,
        )
    }

    fn slot(&self) -> Vec2 {
        self.slot_behind(0.0)
    }

    /// A place of its own around a point, so that they do not stand in a heap.
    /// The two of a mirrored pair take mirrored places.
    fn around(&self, point: Vec2, reach: f32) -> Vec2 {
        // Blue and Red of a pair are one after the other in the army.
        let turn = Vec2::from_angle((self.me / 2) as f32 * 2.4);
        point + (self.forward() * turn.x + Field::LINE * turn.y) * reach
    }

    /// Who is in the ice is left out: nothing reaches them, friend or foe.
    fn foes(&self) -> impl Iterator<Item = (usize, &'a Seen)> + use<'a> {
        let living = self.army.living(self.mind.side.other());
        living.filter(|(_, seen)| !seen.is_frozen)
    }

    fn friends(&self) -> impl Iterator<Item = (usize, &'a Seen)> + use<'a> {
        let living = self.army.living(self.mind.side);
        living.filter(|(_, seen)| !seen.is_frozen)
    }

    fn nearest_foe(&self, reach: f32) -> Option<usize> {
        self.foes()
            .map(|(it, seen)| (it, seen.at.distance(self.at)))
            .filter(|(_, away)| *away <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(it, _)| it)
    }

    fn foes_near(&self, point: Vec2, reach: f32) -> usize {
        self.foes()
            .filter(|(_, seen)| seen.at.distance(point) <= reach)
            .count()
    }

    /// The called enemy if in reach, or else the most hurt in reach.
    fn target(&self, reach: f32) -> Option<usize> {
        let in_reach = |it: usize| self.army.seen[it].at.distance(self.at) <= reach;
        self.squad
            .focus
            .filter(|&it| {
                let seen = &self.army.seen[it];
                seen.is_alive && !seen.is_frozen && in_reach(it)
            })
            .or_else(|| {
                let worth = |seen: &Seen| seen.health + seen.at.distance(self.at) * 60.0;
                self.foes()
                    .filter(|(it, _)| in_reach(*it))
                    .min_by(|a, b| worth(a.1).total_cmp(&worth(b.1)))
                    .map(|(it, _)| it)
            })
    }

    fn act(&mut self, rng: &mut Rng) {
        use SpellId as S;
        if self.statuses.is_stunned() {
            self.cast(S::Purify, self.at);
            return;
        }
        if self.freeze() {
            return;
        }
        self.drink();
        self.withstand();
        if self.defend() {
            return;
        }
        if self.mind.flank.is_some() {
            self.go_around();
            return;
        }
        let is_opening = self.squad.stage.is_engaged() && self.squad.initiators.contains(&self.me);
        // Tanks hold their ground: the clap is theirs to take.
        if !is_opening && self.mind.role() != Role::Tank && self.step_out(rng) {
            // Who heals does it on the way too.
            if self.mind.role() == Role::Healer {
                self.mend();
            }
            return;
        }
        // The orb on who comes in is worth more than a step back.
        if self.hex() {
            return;
        }
        if self.mind.role().is_fragile() && self.keep_away() {
            if self.mind.role() == Role::Healer {
                self.mend();
            }
            return;
        }
        match self.mind.role() {
            Role::Healer => self.heal(),
            Role::Support => self.support(),
            Role::Ranged => self.shoot(),
            Role::Tank if is_opening => self.open(),
            Role::Melee if is_opening => self.open(),
            Role::Tank => self.guard(),
            Role::Melee => self.brawl(),
        }
    }

    /// Those of the back line walk out of a clap, towards their own side. Who
    /// is pulled or stunned stays in it.
    fn keep_away(&mut self) -> bool {
        let Some(clap) = &self.army.claps[self.mind.side as usize] else {
            return false;
        };
        if self.at.distance(clap.point) > 4.0 {
            return false;
        }
        self.go(self.at - self.forward() * 4.0);
        true
    }

    /// Caught in a clap: what keeps one's own skin.
    fn withstand(&mut self) {
        let Some(clap) = &self.army.claps[self.mind.side as usize] else {
            return;
        };
        if self.at.distance(clap.point) <= 4.5 {
            self.use_for(Purpose::SelfDefence, clap.point);
        }
    }

    /// Out of the fight for a moment: about to fall, with somebody after it.
    fn freeze(&mut self) -> bool {
        let fraction = self.seen().fraction;
        if fraction >= 0.35 {
            return false;
        }
        let side = self.mind.side;
        let is_called = self
            .army
            .squads
            .iter()
            .any(|squad| squad.side != side && squad.focus == Some(self.me));
        let is_under = self
            .army
            .dangers
            .iter()
            .any(|danger| danger.side != side && danger.area.touches(self.at, 0.3));
        let is_clapped = self.army.claps[side as usize]
            .as_ref()
            .is_some_and(|clap| self.at.distance(clap.point) <= 4.5);
        let is_targeted = is_called || is_under || is_clapped || self.nearest_foe(3.5).is_some();
        // Nearly gone, it does not wait to be sure.
        (is_targeted || fraction < 0.2) && self.use_for(Purpose::LastResort, self.at)
    }

    /// Who was called to answer the clap protects the others, with the area it
    /// was given or with one defence of the team, getting close enough first.
    fn defend(&mut self) -> bool {
        let Some(clap) = &self.army.claps[self.mind.side as usize] else {
            return false;
        };
        let (point, until) = (clap.point, clap.until);
        let spent = |head: &Self, spell: SpellId| {
            head.cooldowns.is_on(spell)
                || head.cooldowns.remaining(spell) > spell.def().cooldown - ANSWERED
        };
        for call in clap.calls.iter().filter(|call| call.who == self.me) {
            if let Some(spell) = call.spell {
                if spent(self, spell) || !self.can(spell) {
                    continue;
                }
                return self.lay(spell, point, until);
            }
            // One defence for each clap: after it, back to the rest.
            let has_answered = spells::for_purpose(Purpose::TeamDefence, self.rune())
                .any(|entry| self.knows(entry.spell) && spent(self, entry.spell));
            if has_answered || self.use_for(Purpose::TeamDefence, point) {
                return false;
            }
            self.go(point - self.forward() * 1.5);
            return true;
        }
        false
    }

    /// Lays a defensive area where it is of use: the aura among the enemies who
    /// came in, the others among our own who were caught. Says whether it is
    /// still on the way there.
    fn lay(&mut self, spell: SpellId, point: Vec2, until: f32) -> bool {
        let Some(entry) = spells::zone(spell) else {
            return false;
        };
        // In the last moments one takes what there is.
        let is_late = self.clock > until - 2.0;
        match entry.at {
            At::Foes => {
                let near = self.foes_near(self.at, entry.reach - 0.2);
                if near >= 2 || (is_late && near >= 1) {
                    self.cast(spell, self.at);
                    return false;
                }
                self.go(point);
            }
            At::Friends => {
                let near = self
                    .friends()
                    .filter(|(it, seen)| *it != self.me && seen.at.distance(self.at) <= 3.0)
                    .count();
                let is_there = self.at.distance(point) <= 3.0;
                if (is_there && near >= 3) || (is_late && near >= 2) {
                    self.cast(spell, self.at);
                    return false;
                }
                self.go(point);
            }
            At::Point | At::Landing | At::Myself | At::Friend => {
                // On the middle of the friends caught.
                let caught: Vec<Vec2> = self
                    .friends()
                    .filter(|(_, seen)| seen.at.distance(point) <= 4.0)
                    .map(|(_, seen)| seen.at)
                    .collect();
                if caught.is_empty() {
                    return false;
                }
                let middle = caught.iter().sum::<Vec2>() / caught.len() as f32;
                if self.at.distance(middle) <= entry.reach {
                    self.cast(spell, middle);
                    return false;
                }
                self.go(middle - self.forward() * (entry.reach - 1.5));
            }
        }
        true
    }

    /// The front line: stands where the line is, against who comes to it.
    fn guard(&mut self) {
        let is_back = matches!(self.squad.stage, Stage::Formation | Stage::Retreat);
        match self.nearest_foe(3.2) {
            Some(foe) if !is_back => self.strike(foe),
            _ => self.go(self.slot()),
        }
    }

    fn drink(&mut self) {
        let fraction = self.seen().fraction;
        if fraction < 0.45 {
            self.cast(SpellId::HealingDraught, self.at);
        }
        if fraction < 0.55 {
            self.cast(SpellId::PatchUp, self.at);
        }
        let is_hot =
            self.squad.stage.is_engaged() || self.army.claps[self.mind.side as usize].is_some();
        if is_hot && self.mind.role() == Role::Tank && self.nearest_foe(4.0).is_some() {
            self.cast(SpellId::StoneDraught, self.at);
        }
    }

    /// Out of the areas of the enemy, when noticed in time.
    fn step_out(&mut self, rng: &mut Rng) -> bool {
        if let Some((to, until)) = self.mind.evasion {
            if self.clock < until && self.at.distance(to) > 0.7 {
                self.go(to);
                return true;
            }
            self.mind.evasion = None;
        }
        let danger = self
            .army
            .dangers
            .iter()
            .find(|danger| danger.side != self.mind.side && danger.area.touches(self.at, 0.3));
        let Some(&Danger { area, .. }) = danger else {
            return false;
        };
        // Not everybody sees it in time.
        if rng.unit() > 0.55 {
            return false;
        }
        let offset = self.at - area.origin;
        let to = match area.shape {
            Shape::Circle { radius } => {
                let way = offset.try_normalize().unwrap_or(-self.forward());
                area.origin + way * (radius + 1.0)
            }
            Shape::Line { width, .. } | Shape::Path { width, .. } | Shape::Wall { width, .. } => {
                let side = area.direction.perp();
                let aside = offset.dot(side);
                self.at + side * aside.signum() * (width / 2.0 + 1.0 - aside.abs())
            }
            Shape::Cone { .. } | Shape::Unit | Shape::Contact => {
                let side = area.direction.perp();
                self.at + side * offset.dot(side).signum() * 2.0
            }
        };
        self.mind.evasion = Some((to, self.clock + 1.0));
        if self.can(SpellId::RunicSkyRain) || self.mind.role() != Role::Ranged {
            self.cast(SpellId::Dodge, to);
        }
        self.go(to);
        true
    }

    /// Those who strike up close wait just behind the tanks, go in for the
    /// bomb and come back.
    fn brawl(&mut self) {
        let is_hurt = self.seen().fraction < 0.3;
        let point = self.squad.point;
        match self.squad.stage {
            _ if is_hurt && self.squad.stage != Stage::Bomb => {
                if let Some(foe) = self.nearest_foe(2.0) {
                    self.strike(foe);
                }
                self.go(self.slot_behind(3.0));
            }
            Stage::Formation | Stage::Retreat => self.go(self.slot()),
            Stage::Study => match self.nearest_foe(2.2) {
                Some(foe) => self.strike(foe),
                None => self.go(self.slot()),
            },
            Stage::Dive => self.go(self.around(point - self.forward() * 4.0, 1.2)),
            Stage::Bomb => {
                if self.foes_near(point, 3.0) > 0 && self.use_for(Purpose::Bomb, point) {
                    return;
                }
                self.go(self.around(point - self.forward() * 2.0, 1.2));
            }
            Stage::Collapse => match self.target(5.0) {
                Some(foe) if self.army.seen[foe].at.distance(point) <= 4.0 => self.strike(foe),
                _ => self.go(self.slot()),
            },
        }
    }

    /// Reaches an enemy and hits it with all it has.
    fn strike(&mut self, foe: usize) {
        use SpellId as S;
        let at = self.army.seen[foe].at;
        let away = self.at.distance(at);
        if away > 2.8 {
            // Its great spell waits for the engage.
            let dashes = [S::RunicFlank, S::RunicThrust];
            if (2.8..4.5).contains(&away) && self.any(&dashes, at) {
                return;
            }
            self.go(self.around(at, 1.2));
            return;
        }
        let spells = [
            S::RunicOverhead,
            S::RunicWave,
            S::RunicThrust,
            S::RunicSlice,
            S::RunicSpark,
        ];
        self.any(&spells, at);
        self.attack(foe);
    }

    /// Who goes in first: the pull or the grip as soon as it reaches, with the
    /// buffs and the leap on the way.
    fn open(&mut self) {
        use SpellId as S;
        let point = self.squad.point;
        let away = self.at.distance(point);
        if let Some(opener) = self.ready(Purpose::Engage) {
            if away <= opener.reach {
                self.cast(opener.spell, point);
                return;
            }
            let buffs = [S::HeavyStep, S::StoneSkin];
            if !self.use_for(Purpose::Mobility, point) {
                self.any(&buffs, self.at);
                self.go(point - self.forward() * (opener.reach - 1.8));
            }
            return;
        }
        // The chain is thrown: now silence them and stay in.
        if self.foes_near(self.at, 3.8) >= 2 {
            self.use_for(Purpose::Control, self.at);
        }
        if (2.5..=6.0).contains(&away) && self.use_for(Purpose::Mobility, point) {
            return;
        }
        match self.nearest_foe(4.0) {
            Some(foe) => self.strike(foe),
            None => self.go(self.around(point, 1.0)),
        }
    }

    fn shoot(&mut self) {
        use SpellId as S;
        let point = self.squad.point;
        // Too close: away, and shoot on the way.
        if let Some(foe) = self.nearest_foe(3.0) {
            let at = self.army.seen[foe].at;
            let away = self.at + (self.at - at).normalize_or(-self.forward()) * 4.0;
            if !self.cast(S::RunicBackflip, at) {
                self.cast(S::Dodge, away);
            }
            self.go(away - self.forward() * 1.5);
            self.use_for(Purpose::Poke, at);
            return;
        }
        if matches!(self.squad.stage, Stage::Dive | Stage::Bomb) {
            let distance = self.at.distance(point);
            if self.squad.stage == Stage::Bomb
                && self.foes_near(point, 3.5) > 0
                && self.use_for(Purpose::Bomb, point)
            {
                return;
            }
            // Within reach of the clap before it lands.
            if distance > 6.5 {
                self.go(point - self.forward() * 6.0 + Field::LINE * self.mind.across * 0.5);
                return;
            }
        }
        let spot = match self.squad.stage {
            Stage::Dive | Stage::Bomb => self.at,
            _ => self.slot(),
        };
        if self.squad.stage == Stage::Formation {
            self.go(spot);
            return;
        }
        let Some(foe) = self.target(8.5) else {
            self.go(spot);
            return;
        };
        let at = self.army.seen[foe].at;
        if self.foes_near(at, 3.0) >= 3 {
            self.any(&[S::RunicFan, S::RunicCircle], at);
        }
        self.cast(S::RunicExplosiveArrows, self.at);
        if self.at.distance(spot) > 1.8 {
            self.go(spot);
            self.cast(S::RunicArrow, at);
        } else {
            self.use_for(Purpose::Poke, at);
            self.attack(foe);
        }
    }

    /// The ally who needs it most, with its place in the army.
    fn needy(&self, reach: f32) -> Option<(usize, &'a Seen)> {
        let worth = |seen: &Seen| seen.fraction + seen.at.distance(self.at) * 0.02;
        self.friends()
            .filter(|(_, seen)| seen.fraction < 0.9 && seen.at.distance(self.at) <= reach)
            .min_by(|a, b| worth(a.1).total_cmp(&worth(b.1)))
    }

    /// Where the most health is missing in one place.
    fn hurt_spot(&self, reach: f32) -> Option<(Vec2, f32)> {
        let missing = |point: Vec2| {
            self.friends()
                .filter(|(_, seen)| seen.at.distance(point) <= 2.8)
                .map(|(_, seen)| 1.0 - seen.fraction)
                .sum::<f32>()
        };
        self.friends()
            .filter(|(_, seen)| seen.fraction < 0.85 && seen.at.distance(self.at) <= reach)
            .map(|(_, seen)| (seen.at, missing(seen.at)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The healing spells, without moving.
    fn mend(&mut self) {
        use SpellId as S;
        let Some((ally, seen)) = self.needy(8.0) else {
            return;
        };
        if let Some((spot, missing)) = self.hurt_spot(7.0)
            && missing > 0.7
        {
            self.use_for(Purpose::Heal, spot);
        }
        let away = seen.at.distance(self.at);
        if away <= 6.0 && self.cast(S::RunicSpark, seen.at) {
            return;
        }
        if ally != self.me {
            self.cast(S::RunicOrb, seen.at);
        }
    }

    /// What the cloth gives to the friends around, for who wears it.
    fn assist(&mut self) {
        use SpellId as S;
        let held = self
            .friends()
            .filter(|(_, seen)| seen.is_held && seen.at.distance(self.at) <= 6.0)
            .count();
        if held >= 2 {
            self.cast(S::Purity, self.at);
        }
        if self.squad.stage == Stage::Dive {
            self.cast(S::Tailwind, self.at);
        }
        if self
            .friends()
            .any(|(_, seen)| seen.mana < 0.25 && seen.at.distance(self.at) <= 6.0)
        {
            self.cast(S::Inspiration, self.at);
        }
    }

    /// Away from an enemy that came too close.
    fn slip_away(&mut self, foe: usize) {
        use SpellId as S;
        let at = self.army.seen[foe].at;
        let away = self.at + (self.at - at).normalize_or(-self.forward()) * 4.0;
        self.cast(S::Gust, self.at);
        self.cast(S::LightStep, away);
        self.go(away - self.forward() * 1.5);
    }

    fn heal(&mut self) {
        use SpellId as S;
        self.assist();
        if let Some(foe) = self.nearest_foe(3.2) {
            self.slip_away(foe);
            self.mend();
            return;
        }
        self.mend();
        // Behind its line, and near who is hurt.
        let slot = self.slot();
        let spot = match self.needy(12.0) {
            Some((_, seen)) if seen.at.distance(self.at) > 5.5 => seen.at - self.forward() * 4.0,
            _ => slot,
        };
        self.go(spot);
        if self.needy(8.0).is_none()
            && self.squad.stage != Stage::Formation
            && let Some(foe) = self.target(7.0)
        {
            self.any(&[S::RunicSpark, S::RunicOrb], self.army.seen[foe].at);
            if self.at.distance(spot) <= 1.5 {
                self.attack(foe);
            }
        }
    }

    /// Who supports heals nobody: it opens the way, makes stronger who is about
    /// to strike, marks who is about to be struck and breaks the enemy's chain.
    fn support(&mut self) {
        use SpellId as S;
        self.assist();
        if self.guide() || self.purge() {
            return;
        }
        if let Some(foe) = self.nearest_foe(3.0) {
            // On the way out it still marks who is after it.
            self.slip_away(foe);
            self.any(&[S::RunicSpark, S::RunicSlice], self.army.seen[foe].at);
            return;
        }
        let stage = self.squad.stage;
        if matches!(stage, Stage::Dive | Stage::Bomb) && self.kindle() {
            return;
        }
        let spot = self.slot();
        self.go(spot);
        if stage == Stage::Formation {
            return;
        }
        let Some(foe) = self.target(7.0) else {
            return;
        };
        let at = self.army.seen[foe].at;
        self.any(&[S::RunicSpark, S::RunicOrb, S::RunicArrow], at);
        if self.at.distance(at) <= 3.0 {
            self.cast(S::RunicSlice, at);
        }
        if self.at.distance(spot) <= 1.5 && !self.is_short() {
            self.attack(foe);
        }
    }

    /// Whether it would have to walk among the enemies to strike with its
    /// weapon.
    fn is_short(&self) -> bool {
        self.knows(SpellId::RunicSlice) || self.knows(SpellId::RunicThrust)
    }

    /// The orb of who was told to throw it, with a few steps to get there.
    fn hex(&mut self) -> bool {
        let Some((_, point)) = self.squad.hex.filter(|(who, _)| *who == self.me) else {
            return false;
        };
        let Some(entry) = self.ready(Purpose::Disrupt) else {
            return false;
        };
        if self.at.distance(point) <= entry.reach {
            return self.cast(entry.spell, point);
        }
        self.go(point - self.forward() * (entry.reach - 1.0));
        true
    }

    /// The corridor of who was told to lay it: from the squad towards the
    /// engage or, on the way back, from the front to behind the back line.
    fn guide(&mut self) -> bool {
        if self.squad.guide != Some(self.me) {
            return false;
        }
        let Some(entry) = self.ready(Purpose::Corridor) else {
            return false;
        };
        let (from, way) = if self.squad.stage == Stage::Retreat {
            (self.at + self.forward() * STRETCH, -self.forward())
        } else {
            // Under those who strike, who are about to run on it.
            let front = self
                .field
                .at(self.mind.side, self.squad.front - 1.0, self.squad.lane);
            let start = self.at + (front - self.at).clamp_length_max(STRETCH);
            let way = (self.squad.point - start).normalize_or(self.forward());
            (start, way)
        };
        self.stretch(entry.spell, from, way)
    }

    /// Takes the buffs of the enemies in the fight, ours or theirs, getting
    /// close enough first.
    fn purge(&mut self) -> bool {
        let Some(entry) = self.ready(Purpose::Purge) else {
            return false;
        };
        let clap = self.army.claps[self.mind.side as usize].as_ref();
        let point = match self.squad.stage {
            Stage::Bomb | Stage::Collapse => self.squad.point,
            _ => match clap {
                Some(clap) => clap.point,
                None => return false,
            },
        };
        let away = self.at.distance(point);
        if away > entry.reach + 5.0 || self.foes_near(point, 3.0) < 2 {
            return false;
        }
        if away <= entry.reach {
            return self.cast(entry.spell, point);
        }
        self.go(point - self.forward() * (entry.reach - 0.8));
        true
    }

    /// Before the bomb: the surge to who throws it, then the mark on who takes
    /// it.
    fn kindle(&mut self) -> bool {
        let point = self.squad.point;
        let striker = self
            .friends()
            .filter(|(_, seen)| seen.role.deals_damage() && !seen.is_surging)
            .filter(|(_, seen)| seen.at.distance(self.at) <= 6.0)
            .min_by(|a, b| {
                let away = |seen: &Seen| seen.at.distance_squared(point);
                away(a.1).total_cmp(&away(b.1))
            })
            .map(|(_, seen)| seen.at);
        if let Some(at) = striker
            && self.squad.stage == Stage::Dive
            && (self.use_for(Purpose::Empower, at) || self.cast(SpellId::RunicSpark, at))
        {
            return true;
        }
        let Some(foe) = self.target(6.0) else {
            return false;
        };
        let Seen { at, is_marked, .. } = self.army.seen[foe];
        !is_marked && self.any(&[SpellId::RunicSpark, SpellId::RunicOrb], at)
    }

    /// The party that goes around: wide past the end of the enemy line, then on
    /// those who shoot, support and heal.
    fn go_around(&mut self) {
        use SpellId as S;
        let Some((until, end)) = self.mind.flank else {
            return;
        };
        let side = self.mind.side;
        let mut back = Vec2::ZERO;
        let mut count = 0.0;
        let mut widest: f32 = 0.0;
        for (_, seen) in self.foes() {
            let (_, across) = self.field.read(side, seen.at);
            if (across - self.squad.lane).abs() < 14.0 {
                widest = widest.max(across * end);
                if seen.role.is_fragile() {
                    back += seen.at;
                    count += 1.0;
                }
            }
        }
        if count == 0.0 {
            self.brawl();
            return;
        }
        let back = back / count;
        let (forward, _) = self.field.read(side, back);
        let corner = self.field.at(side, forward - 3.0, end * (widest + 4.0));
        let is_travelling = until - self.clock > FLANK - 7.0
            && self.at.distance(corner) > 3.0
            && self.at.distance(back) > 7.0;
        if matches!(self.mind.role(), Role::Healer | Role::Support) {
            if self.mind.role() == Role::Healer {
                self.mend();
            } else {
                self.assist();
                // The orb is for this moment: those who cast, all together.
                if let Some(entry) = self.ready(Purpose::Disrupt)
                    && self.at.distance(back) <= entry.reach
                    && self.cast(entry.spell, back)
                {
                    return;
                }
            }
            let spot = if is_travelling { corner } else { back };
            self.go(spot - self.forward() * 5.0);
            return;
        }
        if is_travelling {
            self.cast(S::HeavyStep, self.at);
            self.go(self.around(corner, 1.5));
            return;
        }
        let prey = self
            .foes()
            .filter(|(_, seen)| seen.role.is_fragile())
            .map(|(it, seen)| (it, seen.at.distance(self.at)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((foe, away)) = prey else {
            self.brawl();
            return;
        };
        let at = self.army.seen[foe].at;
        if self.mind.role() == Role::Ranged {
            if away <= 8.0 {
                if self.foes_near(at, 3.0) >= 3 {
                    self.use_for(Purpose::Bomb, at);
                }
                self.any(&[S::RunicArrow, S::RunicOrb], at);
                self.attack(foe);
            } else {
                self.go(self.around(at, 6.0));
            }
            return;
        }
        if away <= 4.2 && self.cast(S::RunicTidalPull, at) {
            return;
        }
        if away <= 7.0 && self.cast(S::RunicGrip, at) {
            return;
        }
        if (3.0..6.0).contains(&away) && self.any(&[S::Charge, S::RunicLeap], at) {
            return;
        }
        self.strike(foe);
    }
}
