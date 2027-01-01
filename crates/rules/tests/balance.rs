//! How long fights last and who wins them, with people that use every spell as
//! soon as it is ready. They do not get tired and they do not hesitate, so real
//! fights last longer. Run with `--nocapture` to read the numbers.

mod common;

use std::f32::consts::TAU;

use bevy::prelude::*;
use common::{ARENA, Game};
use drago_rules::{
    actors::{
        ActorKind, Body, Position,
        dragon::{DragonPhase, DragonState},
        enemies::Minion,
        player::PlayerCommand,
    },
    combat::{
        cast::{ActiveSpell, Aim, Casting, Channeling, Cooldowns, check, lock_aim, step_area},
        damage::{Dead, Health},
        definition::{EffectKind, Side, SpellDef, Targeting},
        mana::Mana,
        shapes::Area,
        spells::SpellId,
        stats::Sheet,
        status::Statuses,
    },
    config::TICKS_PER_SECOND,
    items::{
        catalog::{ItemId, Rune, Slot},
        inventory::{Inventory, Item, Place},
    },
    social::Party,
    world::grid::{Camp, Map},
};

/// Far from the start, where nobody else is.
const FIELD: Vec2 = Vec2::new(160.5, 160.5);

/// Seconds between two decisions of a person.
const REFLEX: f64 = 0.1;

/// Seconds to notice what an enemy is about to do.
const REACTION: f32 = 0.3;

/// The weapon someone holds and the spells they choose, in the order in which
/// they would rather use them. The clothes are the same for everybody.
struct Build {
    weapon: ItemId,
    /// Rune of the weapon.
    rune: Rune,
    spells: &'static [SpellId],
    /// Whether it casts to mend the others.
    is_healer: bool,
}

const fn build(weapon: ItemId, rune: Rune, spells: &'static [SpellId]) -> Build {
    Build {
        weapon,
        rune,
        spells,
        is_healer: false,
    }
}

const SWORD: Build = build(
    ItemId::RunicSabre,
    Rune::Fire,
    &[
        SpellId::VitalShield,
        SpellId::RunicHush,
        SpellId::RunicOverhead,
        SpellId::RunicStrike,
    ],
);
const BOW: Build = build(
    ItemId::RunicLongbow,
    Rune::Fire,
    &[
        SpellId::VitalShield,
        SpellId::RunicDemonArrow,
        SpellId::RunicSkyArrow,
        SpellId::RunicFan,
    ],
);
const FIRE: Build = build(
    ItemId::RunicRod,
    Rune::Fire,
    &[
        SpellId::VitalShield,
        SpellId::RunicMeteor,
        SpellId::RunicFireArt,
        SpellId::RunicOrb,
    ],
);
const TANK: Build = build(
    ItemId::RunicSabre,
    Rune::Stone,
    &[
        SpellId::VitalShield,
        SpellId::Bubble,
        SpellId::RunicHush,
        SpellId::RunicOverhead,
        SpellId::RunicStrike,
    ],
);
const HEALER: Build = Build {
    is_healer: true,
    ..build(
        ItemId::RunicRod,
        Rune::Holy,
        &[
            SpellId::VitalShield,
            SpellId::Bubble,
            SpellId::RunicMeteor,
            SpellId::RunicFireArt,
            SpellId::RunicOrb,
        ],
    )
};

/// This weapon and the clothes of the same tier, with these spells on the keys.
fn dressed(weapon: ItemId, rune: Rune, spells: &[SpellId], tier: u8) -> Inventory {
    let mut inventory = Inventory::empty();
    for (slot, id) in [
        (Slot::Weapon, weapon),
        (Slot::Helmet, ItemId::PlateHelmet),
        (Slot::Armor, ItemId::PlateArmor),
        (Slot::Shoes, ItemId::PlateBoots),
    ] {
        let better = ItemId::from_key(&format!("{}_{tier}", id.key()));
        let mut item = Item::new(better.unwrap_or(id));
        if item.id.is_runic() {
            item.rune = Some(rune);
        }
        for spell in spells {
            item.choose(*spell);
        }
        assert!(inventory.put(Place::Equipped(slot), item));
    }
    for spell in spells {
        assert!(inventory.knows(*spell, false), "{}", spell.def().name);
    }
    inventory
}

fn heals(def: &SpellDef) -> bool {
    def.effects()
        .any(|effect| matches!(effect.kind, EffectKind::Heal(_)))
}

impl Build {
    fn inventory(&self, tier: u8) -> Inventory {
        dressed(self.weapon, self.rune, self.spells, tier)
    }

    /// Side of who a spell is ordered on. The rune may have changed it.
    fn side_for(&self, def: &SpellDef) -> Side {
        match def.targeting {
            Targeting::Unit(side) => side,
            _ if self.is_healer && heals(def) => Side::Allied,
            // With a holy rune the others heal too, but aim to hurt.
            _ if def.affects(Side::Hostile) => Side::Hostile,
            _ => Side::Allied,
        }
    }
}

struct Fighter {
    entity: Entity,
    build: &'static Build,
    party: u32,
    is_out: bool,
}

struct Fight {
    game: Game,
    people: Vec<Fighter>,
    /// Whether people walk out of the areas that the ground shows.
    is_careful: bool,
    /// Tier of what everybody wears.
    tier: u8,
}

impl Fight {
    fn new() -> Self {
        Self::on(Map::open(common::START, ARENA))
    }

    fn on(map: Map) -> Self {
        Self {
            game: Game::on(map),
            people: Vec::new(),
            is_careful: false,
            tier: 1,
        }
    }

    fn join(&mut self, build: &'static Build, party: u32, position: Vec2) {
        let id = self.people.len() as u64 + 1;
        let entity = self.game.guest(id, position);
        *self.game.inventory(entity) = build.inventory(self.tier);
        self.game.set(entity, Party(party));
        self.people.push(Fighter {
            entity,
            build,
            party,
            is_out: false,
        });
    }

    /// The new clothes are on, and everybody starts whole.
    fn ready(&mut self) {
        self.game.steps(3);
        for index in 0..self.people.len() {
            let entity = self.people[index].entity;
            let max = self.game.get::<Health>(entity).max;
            self.game.set_health(entity, max);
        }
    }

    fn standing(&self, party: u32) -> usize {
        let standing = |person: &&Fighter| person.party == party && !person.is_out;
        self.people.iter().filter(standing).count()
    }

    /// Who is standing without counting the healers. They heal themselves more
    /// than another healer can hurt them, so once alone they never end a fight.
    fn strikers(&self, party: u32) -> usize {
        let strikes =
            |person: &&Fighter| person.party == party && !person.is_out && !person.build.is_healer;
        self.people.iter().filter(strikes).count()
    }

    /// Everybody decides what to do, then a moment goes by. Without a `monster`
    /// the parties fight each other.
    fn moment(&mut self, monster: Option<Entity>) {
        for index in 0..self.people.len() {
            let person = &mut self.people[index];
            person.is_out |= self.game.has::<Dead>(person.entity);
            if !person.is_out {
                self.act(index, monster);
            }
        }
        self.game.seconds(REFLEX);
    }

    /// Ground that `foe` is about to strike, after the time it takes to notice.
    /// Roar is left out: it cannot be avoided.
    fn dangers(&mut self, foe: Entity) -> Vec<Area> {
        let from = self.game.get::<Position>(foe).0;
        let mut coming = Vec::new();
        if self.game.has::<Casting>(foe) {
            let casting = self.game.get::<Casting>(foe);
            if casting.elapsed >= REACTION {
                coming.push((casting.spell, casting.rune, casting.aim, 0));
            }
        }
        let world = self.game.app.world_mut();
        for active in world.query::<&ActiveSpell>().iter(world) {
            if active.caster == foe {
                coming.push((active.spell, active.rune, active.aim, active.next_step));
            }
        }
        coming
            .iter()
            .filter(|(spell, ..)| *spell != SpellId::Roar)
            .map(|(spell, rune, aim, next)| (spell.runic_def(*rune), aim, *next))
            .filter(|(def, ..)| def.affects(Side::Hostile))
            .flat_map(|(def, aim, next)| {
                def.steps[next..]
                    .iter()
                    .map(move |step| step_area(def, step, aim, from, aim.point))
            })
            .collect()
    }

    /// Closest place out of the danger, for who is inside it.
    fn escape(&mut self, at: Vec2, foes: &[Entity]) -> Option<Vec2> {
        const MARGIN: f32 = 0.6;
        let dangers: Vec<Area> = foes.iter().flat_map(|foe| self.dangers(*foe)).collect();
        let is_inside = |point: Vec2| {
            point.distance(ARENA.center) < ARENA.radius - 0.5
                || point.distance(FIELD) < ARENA.radius
        };
        let is_safe = |point: Vec2| !dangers.iter().any(|area| area.touches(point, MARGIN));
        if is_safe(at) {
            return None;
        }
        let ways = (1..=12).flat_map(|far| {
            (0..16).map(move |way| Vec2::from_angle(way as f32 * TAU / 16.0) * far as f32 * 0.5)
        });
        ways.map(|way| at + way)
            .find(|point| is_safe(*point) && is_inside(*point))
    }

    fn act(&mut self, index: usize, monster: Option<Entity>) {
        let Fighter {
            entity,
            build,
            party,
            ..
        } = self.people[index];
        let at = self.game.get::<Position>(entity).0;
        let foes: Vec<Entity> = match monster {
            Some(monster) => vec![monster],
            None => self
                .people
                .iter()
                .filter(|other| other.party != party && !other.is_out)
                .map(|other| other.entity)
                .collect(),
        };
        if self.is_careful
            && let Some(point) = self.escape(at, &foes)
        {
            self.order(entity, PlayerCommand::MoveTo(point));
            return;
        }
        let foe = foes.first().copied();
        let weakest = self
            .people
            .iter()
            .filter(|other| other.party == party && !other.is_out)
            .map(|other| (other.entity, self.game.get::<Health>(other.entity)))
            .min_by(|a, b| a.1.fraction().total_cmp(&b.1.fraction()))
            .map(|(who, health)| (who, health.fraction()));
        let (Some(foe), Some((ally, wounded))) = (foe, weakest) else {
            return;
        };
        if self.game.has::<Casting>(entity) || self.game.has::<Channeling>(entity) {
            return;
        }
        let own = self.game.get::<Health>(entity).fraction();
        let spell = build.spells.iter().copied().find(|&spell| {
            let def = spell.runic_def(Some(build.rune));
            let is_ready = check(
                spell,
                Some(build.rune),
                &self.game.get::<Cooldowns>(entity),
                Some(&self.game.get::<Mana>(entity)),
                &self.game.get::<Statuses>(entity),
                None,
            )
            .is_ok();
            let is_near = |who: Entity| {
                let gap = self.game.get::<Position>(who).0.distance(at);
                gap <= def.reach() + self.game.get::<Body>(who).0 - 0.2
            };
            is_ready
                && match spell {
                    SpellId::VitalShield | SpellId::Bubble => own < 0.75,
                    SpellId::RunicMeteor if build.is_healer => wounded < 0.6 && is_near(ally),
                    SpellId::RunicOrb if build.is_healer => wounded < 0.97 && is_near(ally),
                    SpellId::RunicBarrier => self.is_on_the_wall(def, at, foe),
                    _ if build.side_for(def) == Side::Hostile => is_near(foe),
                    _ if heals(def) => wounded < 0.85 && is_near(ally),
                    _ => true,
                }
        });
        if let Some(spell) = spell {
            let def = spell.runic_def(Some(build.rune));
            let target = match build.side_for(def) {
                Side::Hostile => foe,
                Side::Allied => ally,
            };
            let is_single = matches!(def.targeting, Targeting::Unit(_));
            let aim = Aim {
                point: self.game.get::<Position>(target).0,
                second_point: None,
                unit: is_single.then_some(target),
            };
            self.order(entity, PlayerCommand::Cast { spell, aim });
        } else if !build.is_healer || (monster.is_none() && wounded > 0.9) {
            self.order(entity, PlayerCommand::Attack(foe));
        } else {
            let friend = self.game.get::<Position>(ally).0;
            if friend.distance(at) > 7.0 {
                self.order(entity, PlayerCommand::MoveTo(friend));
            }
        }
    }

    /// Whether a wall raised from `at` would strike `foe`: it is thin, so being
    /// within its reach is not enough.
    fn is_on_the_wall(&self, def: &SpellDef, at: Vec2, foe: Entity) -> bool {
        let point = self.game.get::<Position>(foe).0;
        let radius = self.game.get::<Body>(foe).0;
        let aim = Aim {
            point,
            second_point: None,
            unit: None,
        };
        let aim = lock_aim(def, at, Vec2::X, aim);
        def.steps
            .iter()
            .any(|step| step_area(def, step, &aim, at, point).touches(point, radius))
    }

    fn order(&mut self, who: Entity, command: PlayerCommand) {
        self.game.command_from(who, command);
    }
}

/// Seconds until one of two parties is beaten. Panics if nobody wins in time.
fn skirmish(name: &str, ours: &[&'static Build], theirs: &[&'static Build]) -> f64 {
    const LIMIT: f64 = 90.0;
    let mut fight = Fight::new();
    fight.is_careful = true;
    for (party, team, side) in [(1, ours, -1.0), (2, theirs, 1.0)] {
        for (index, build) in team.iter().enumerate() {
            let attack = build.weapon.def().attack.expect("it is a weapon");
            let depth = if attack.range <= 3.0 { 0.8 } else { 3.2 };
            let place = Vec2::new(side * depth, index as f32 * 1.2);
            fight.join(build, party, FIELD + place);
        }
    }
    fight.ready();
    let mut time = 0.0;
    while time < LIMIT && fight.strikers(1) > 0 && fight.strikers(2) > 0 {
        fight.moment(None);
        time += REFLEX;
    }
    let left: Vec<String> = fight
        .people
        .iter()
        .filter(|person| !person.is_out)
        .map(|person| fight.game.get::<Health>(person.entity).fraction())
        .map(|left| format!("{:.0}%", left * 100.0))
        .collect();
    println!(
        "{name}: {time:.1} s, {} against {}, left {left:?}",
        fight.standing(1),
        fight.standing(2)
    );
    assert!(time < LIMIT, "{name} never ends");
    time
}

/// How a group ends against the dragon.
struct Hunt {
    seconds: f64,
    has_won: bool,
    /// Health left to the dragon, from 0 to 1.
    left: f32,
}

fn hunt(name: &str, team: &[&'static Build], tier: u8, is_careful: bool) -> Hunt {
    const LIMIT: f64 = 300.0;
    let mut fight = Fight::new();
    fight.is_careful = is_careful;
    fight.tier = tier;
    let mut archers = 0;
    for build in team {
        let place = if build.weapon == ItemId::RunicSabre {
            Vec2::new(-3.0, 0.0)
        } else {
            // Apart from each other, on the sides that the dragon does not face.
            archers += 1;
            Vec2::from_angle(archers as f32 * 0.8 - 2.0) * 7.5
        };
        fight.join(build, 1, ARENA.center + place);
    }
    fight.ready();
    let dragon = fight.game.dragon();
    let is_alive = |game: &Game| game.resource::<DragonState>().phase == DragonPhase::Alive;
    let mut time = 0.0;
    let mut falls = Vec::new();
    let mut left = 1.0;
    while time < LIMIT && is_alive(&fight.game) && fight.standing(1) > 0 {
        let before = fight.standing(1);
        // It heals when nobody is left: what counts is before.
        let now = fight.game.get::<Health>(dragon).fraction();
        left = if now > left + 0.05 { left } else { now };
        fight.moment(Some(dragon));
        time += REFLEX;
        if fight.standing(1) < before {
            falls.push(format!("{time:.0}"));
        }
    }
    let has_won = !is_alive(&fight.game);
    if has_won {
        left = 0.0;
    }
    println!(
        "{name}, tier {tier}: {} in {time:.0} s, {} of {} standing, falls at {falls:?}, dragon at {:.0}%",
        if has_won { "won" } else { "lost" },
        fight.standing(1),
        team.len(),
        left * 100.0,
    );
    Hunt {
        seconds: time,
        has_won,
        left,
    }
}

/// Health left to someone alone after a camp, from 0 to 1.
fn raid(name: &str, build: &'static Build, tier: u8, members: &[ActorKind]) -> f32 {
    let mut map = Map::open(common::START, ARENA);
    map.camps.push(Camp {
        position: FIELD,
        members: members.to_vec(),
    });
    let mut fight = Fight::on(map);
    fight.tier = tier;
    fight.join(build, 1, FIELD - Vec2::X * 6.0);
    fight.ready();
    let mut time = 0.0;
    while time < 90.0 && fight.standing(1) > 0 {
        let world = fight.game.app.world_mut();
        let enemy = world
            .query_filtered::<Entity, (With<Minion>, Without<Dead>)>()
            .iter(world)
            .next();
        if enemy.is_none() {
            break;
        }
        fight.moment(enemy);
        time += REFLEX;
    }
    let left = fight.game.get::<Health>(fight.people[0].entity).fraction();
    println!(
        "{name}, tier {tier}, against {members:?}: {time:.1} s, {:.0}% left",
        left * 100.0
    );
    left
}

/// Who has no spell ready, or does not use them: a person is never as quick as
/// the others here, that begin with everything they have.
static PLAIN_SWORD: Build = build(ItemId::RunicSabre, Rune::Fire, &[]);
static PLAIN_BOW: Build = build(ItemId::RunicLongbow, Rune::Fire, &[]);

#[test]
fn a_goblin_falls_without_spells() {
    for (name, build) in [("plain sword", &PLAIN_SWORD), ("plain bow", &PLAIN_BOW)] {
        assert!(raid(name, build, 1, &[ActorKind::Goblin]) > 0.3);
        assert!(raid(name, build, 3, &[ActorKind::Goblin]) > 0.7);
        assert!(raid(name, build, 3, &[ActorKind::Goblin; 2]) > 0.1);
    }
}

#[test]
fn the_camps_near_the_arena_need_spells() {
    use ActorKind::{Archer, Goblin, Shaman};
    let near_the_arena = [Goblin, Archer, Shaman, Goblin];
    assert_eq!(raid("plain sword", &PLAIN_SWORD, 3, &near_the_arena), 0.0);
    assert!(raid("sword", &SWORD, 1, &near_the_arena) > 0.25);
}

#[test]
fn duels_are_short_but_not_instant() {
    for (name, ours, theirs) in [
        ("sword on sword", &SWORD, &SWORD),
        ("bow on sword", &BOW, &SWORD),
        ("fire on sword", &FIRE, &SWORD),
        ("sword on tank", &SWORD, &TANK),
    ] {
        let seconds = skirmish(name, &[ours], &[theirs]);
        assert!((5.0..25.0).contains(&seconds), "{name}: {seconds}");
    }
}

/// Someone with the E, a W and a Q of a weapon.
macro_rules! striker {
    ($weapon:ident, $rune:ident: $($spell:ident),+) => {
        build(
            ItemId::$weapon,
            Rune::$rune,
            &[SpellId::VitalShield, $(SpellId::$spell),+],
        )
    };
}

// Each W with each Q, once.
static BLADES: [Build; 4] = [
    striker!(RunicSabre, Fire: RunicHush, RunicDance, RunicSpin),
    striker!(RunicSabre, Stone: RunicHush, RunicOverhead, RunicStrike),
    striker!(RunicSabre, Holy: RunicHush, RunicDance, RunicStrike),
    striker!(RunicSabre, Arcane: RunicHush, RunicOverhead, RunicSpin),
];
static BOWS: [Build; 4] = [
    striker!(RunicLongbow, Fire: RunicDemonArrow, RunicExplosiveArrows, RunicArrow),
    striker!(RunicLongbow, Stone: RunicDemonArrow, RunicSkyArrow, RunicFan),
    striker!(RunicLongbow, Holy: RunicDemonArrow, RunicSkyArrow, RunicArrow),
    striker!(RunicLongbow, Arcane: RunicDemonArrow, RunicExplosiveArrows, RunicFan),
];
static STAVES: [Build; 4] = [
    striker!(RunicRod, Fire: RunicMeteor, RunicBarrier, RunicCircle),
    striker!(RunicRod, Stone: RunicMeteor, RunicFireArt, RunicOrb),
    // With this rune no W and no Q of the staff hurts: only the meteor and the
    // blows of the weapon do.
    striker!(RunicRod, Holy: RunicMeteor, RunicFireArt, RunicCircle),
    striker!(RunicRod, Arcane: RunicMeteor, RunicBarrier, RunicOrb),
];

/// Every weapon, with every rune, ends a duel with a sword in about the same
/// time, whoever wins. Who has another rune than fire strikes less, and takes a
/// little longer.
fn duel_with_a_sword(builds: &'static [Build]) {
    let mut wrong = Vec::new();
    for build in builds {
        let name = format!("{} {:?}", build.weapon.def().name, build.rune);
        let seconds = skirmish(&name, &[build], &[&SWORD]);
        let most = if build.rune == Rune::Fire { 25.0 } else { 30.0 };
        if !(5.0..most).contains(&seconds) {
            wrong.push((name, seconds));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn blades_are_worth_a_sword() {
    duel_with_a_sword(&BLADES);
}

#[test]
fn bows_are_worth_a_sword() {
    duel_with_a_sword(&BOWS);
}

#[test]
fn staves_are_worth_a_sword() {
    duel_with_a_sword(&STAVES);
}

/// What some spells do to somebody who stands still.
struct Volley {
    /// Health lost, burning included.
    dealt: f32,
    /// Seconds between the first spell and the fall. `None` for who stands.
    fall: Option<f64>,
}

/// Casts these spells in this order, each as soon as it can start, with a weapon
/// and clothes of tier 3 and the rune of fire. The weapon itself never strikes.
fn volley(
    weapon: ItemId,
    spells: &[SpellId],
    enter: impl FnOnce(&mut Game, Vec2) -> Entity,
) -> Volley {
    /// Long enough for the last flame to go out.
    const LIMIT: f64 = 16.0;
    let rune = Some(Rune::Fire);
    let mut game = Game::new();
    let caster = game.player();
    *game.inventory(caster) = dressed(weapon, Rune::Fire, spells, 3);
    // Where a wall rises, or in the middle of the way of a dance.
    let has_wall = spells.contains(&SpellId::RunicBarrier);
    let at = common::START + Vec2::X * if has_wall { 1.5 } else { 2.7 };
    let victim = enter(&mut game, at);
    game.steps(3);
    let before = game.health(victim);
    let mut left = spells.iter().copied().peekable();
    let mut fall = None;
    for step in 1..=(LIMIT * TICKS_PER_SECOND) as u32 {
        let is_busy = game.has::<Casting>(caster) || game.has::<Channeling>(caster);
        if !is_busy {
            // Back from where a dance ended.
            game.place(caster, common::START);
        }
        let next = left.next_if(|spell| {
            let is_ready = check(
                *spell,
                rune,
                &game.get::<Cooldowns>(caster),
                Some(&game.get::<Mana>(caster)),
                &game.get::<Statuses>(caster),
                None,
            )
            .is_ok();
            is_ready && (!is_busy || spell.runic_def(rune).is_effortless())
        });
        if let Some(spell) = next {
            let is_single = matches!(spell.runic_def(rune).targeting, Targeting::Unit(_));
            game.cast(caster, spell, at, is_single.then_some(victim));
        }
        game.steps(1);
        if game.has::<Dead>(victim) {
            fall = Some(f64::from(step) / TICKS_PER_SECOND);
            break;
        }
    }
    assert!(fall.is_some() || left.next().is_none(), "{spells:?}");
    Volley {
        dealt: before - game.health(victim),
        fall,
    }
}

/// A goblin without defence that no volley can kill.
fn defenceless(game: &mut Game, at: Vec2) -> Entity {
    let goblin = game.dummy(ActorKind::Goblin, at);
    game.steps(1);
    let mut sheet = game.get::<Sheet>(goblin);
    sheet.0.physical_defence = 0.0;
    sheet.0.magic_defence = 0.0;
    game.set(goblin, sheet);
    game.set(goblin, Health::full(10_000.0));
    goblin
}

/// A person with what everybody has at the beginning.
fn beginner(game: &mut Game, at: Vec2) -> Entity {
    let person = game.guest(7, at);
    game.steps(1);
    let sheet = game.get::<Sheet>(person).0;
    let defences = (sheet.physical_defence, sheet.magic_defence);
    assert_eq!((sheet.health, defences), (1500.0, (28.0, 28.0)));
    person
}

const WEAPONS: [ItemId; 3] = [ItemId::RunicSabre, ItemId::RunicLongbow, ItemId::RunicRod];

/// Each Q of a weapon with each W, and the E.
fn choices(weapon: ItemId) -> Vec<[SpellId; 3]> {
    let groups = weapon.def().spells;
    let mut found = Vec::new();
    for &q in groups[0] {
        for &w in groups[1] {
            found.push([q, w, groups[2][0]]);
        }
    }
    found
}

/// Without defence, 1.3 times what the definitions say, plus up to 13 for each
/// second and each of the three levels of the fire. By hand, the best choices
/// are about 2380 with the sword, 2130 with the bow and 2800 with the staff.
#[test]
fn all_the_spells_of_a_weapon_deal_about_three_thousand_at_most() {
    for weapon in WEAPONS {
        let mut best = 0.0_f32;
        for [q, w, e] in choices(weapon) {
            // The W first: the arrows it makes burst are those that follow.
            let dealt = volley(weapon, &[w, e, q, q], defenceless).dealt;
            println!("{w:?}, {e:?} and twice {q:?}: {dealt:.0}");
            assert!(dealt <= 3000.0, "{w:?} and {q:?}: {dealt}");
            best = best.max(dealt);
        }
        assert!(best >= 2000.0, "{weapon:?}: {best}");
    }
}

/// The best weapon against the first clothes: the three keys, once each, are
/// enough for some choice of spells, and always leave the time to answer.
#[test]
fn three_spells_bring_down_a_beginner_but_not_before_two_seconds() {
    const SOONEST: f64 = 2.0;
    let mut wrong = Vec::new();
    for weapon in WEAPONS {
        let mut falls = 0;
        for [q, w, e] in choices(weapon) {
            let Volley { dealt, fall } = volley(weapon, &[e, q, w], beginner);
            println!("{e:?}, {q:?} and {w:?}: {dealt:.0}, fall at {fall:.1?}");
            if let Some(seconds) = fall {
                falls += 1;
                if seconds < SOONEST {
                    wrong.push(format!("{q:?} and {w:?} take {seconds:.2} s"));
                }
            }
        }
        if falls == 0 {
            wrong.push(format!("three spells of {weapon:?} are not enough"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn healing_does_not_hold_forever() {
    skirmish("sword on healer", &[&SWORD], &[&HEALER]);
    skirmish("bow on healer", &[&BOW], &[&HEALER]);
    skirmish("fire on healer", &[&FIRE], &[&HEALER]);
}

#[test]
fn groups_with_healers_beat_each_other() {
    const TEAM: [&Build; 5] = [&TANK, &SWORD, &BOW, &FIRE, &HEALER];
    let pair = [&SWORD, &HEALER];
    skirmish("two on two, a healer each", &pair, &pair);
    skirmish("two swords on sword and healer", &[&SWORD, &SWORD], &pair);
    skirmish("five on five", &TEAM, &TEAM);
}

const WITH_A_HEALER: [&Build; 5] = [&TANK, &HEALER, &BOW, &BOW, &FIRE];

#[test]
fn a_careful_group_with_a_healer_beats_the_dragon() {
    for tier in [2, 3] {
        let end = hunt("careful, with a healer", &WITH_A_HEALER, tier, true);
        assert!(end.has_won);
        assert!((100.0..240.0).contains(&end.seconds), "{}", end.seconds);
    }
}

#[test]
fn swords_with_a_healer_beat_the_dragon() {
    let team = [&TANK, &HEALER, &SWORD, &SWORD, &BOW];
    assert!(hunt("swords with a healer", &team, 3, true).has_won);
}

#[test]
fn who_stands_in_the_fire_loses_even_with_a_healer() {
    assert!(!hunt("careless, with a healer", &WITH_A_HEALER, 2, false).has_won);
}

/// Even with the best that can be worn, and avoiding all that can be avoided.
fn needs_a_healer(name: &str, team: &[&'static Build]) {
    let end = hunt(name, team, 3, true);
    assert!(!end.has_won && end.left > 0.25, "{name}: {}", end.left);
}

#[test]
fn a_tank_and_four_need_a_healer() {
    needs_a_healer("tank and four", &[&TANK, &BOW, &BOW, &FIRE, &FIRE]);
}

#[test]
fn five_archers_need_a_healer() {
    needs_a_healer("five bows", &[&BOW; 5]);
}

#[test]
fn nobody_beats_the_dragon_alone() {
    needs_a_healer("sword alone", &[&SWORD]);
    needs_a_healer("bow alone", &[&BOW]);
}
