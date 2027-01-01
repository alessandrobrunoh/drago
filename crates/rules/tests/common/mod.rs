//! The game without a window, moved forward one simulation step at a time.
#![allow(dead_code)]

use std::time::Duration;

use bevy::{
    ecs::component::Mutable, prelude::*, state::app::StatesPlugin, time::TimeUpdateStrategy,
};
use bevy_replicon::prelude::*;
use drago_rules::{
    RulesPlugin, SoloPlugin,
    actors::{
        Actor, ActorKind, Mover, Player, Position,
        dragon::Dragon,
        player::{NewPlayer, PlayerCommand},
    },
    combat::{
        cast::{Aim, CastRequest},
        damage::{Dead, Health},
        definition::{Dose, StatusDef},
        spells::{SpellId, StatusId},
        status::{Given, Giver, Statuses},
    },
    config::{PLAYER_RESPAWN, TICKS_PER_SECOND},
    fame::Fame,
    gold::Gold,
    items::{
        catalog::{ItemId, Slot},
        inventory::{Inventory, Item, Place},
    },
    market::MarketCommand,
    net::Controller,
    social::SocialCommand,
    state::AppState,
    world::grid::{Arena, Map},
};

pub const START: Vec2 = Vec2::new(100.5, 100.5);
pub const ARENA: Arena = Arena {
    center: Vec2::new(300.5, 300.5),
    radius: 14.0,
    chest: Vec2::new(310.5, 300.5),
    exits: [Vec2::new(285.5, 300.5), Vec2::new(315.5, 300.5)],
};

/// Makes an enemy attack whoever gave it. No spell has it now, but the enemies
/// still know what it means.
pub static TAUNT: StatusDef = StatusDef {
    name: "Provocato",
    duration: 3.0,
    stun: false,
    taunt: true,
    ..*StatusId::Stunned.def()
};

pub struct Game {
    pub app: App,
}

impl Game {
    /// An open field, with the dragon far away.
    pub fn new() -> Self {
        Self::on(Map::open(START, ARENA))
    }

    /// The same field with the city around the start.
    pub fn with_city() -> Self {
        Self::on(Map::open_with_city(START, ARENA))
    }

    pub fn on(map: Map) -> Self {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            RulesPlugin { map, luck: 1 },
            SoloPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / TICKS_PER_SECOND,
        )));
        app.finish();
        app.cleanup();
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        let mut game = Self { app };
        game.steps(3);
        game
    }

    pub fn steps(&mut self, count: usize) {
        for _ in 0..count {
            self.app.update();
        }
    }

    pub fn seconds(&mut self, seconds: f64) {
        self.steps((seconds * TICKS_PER_SECOND).round() as usize);
    }

    /// The single player, even when there are guests.
    pub fn player(&mut self) -> Entity {
        let world = self.app.world_mut();
        world
            .query::<(Entity, &Player)>()
            .iter(world)
            .find(|(_, player)| player.id == 0)
            .expect("the player exists")
            .0
    }

    pub fn dragon(&mut self) -> Entity {
        self.only::<Dragon>()
    }

    fn only<T: Component>(&mut self) -> Entity {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<T>>()
            .single(world)
            .expect("exactly one entity")
    }

    /// A character without a will of its own.
    pub fn dummy(&mut self, kind: ActorKind, position: Vec2) -> Entity {
        self.app.world_mut().spawn(Actor::new(kind, position)).id()
    }

    pub fn get<T: Component + Clone>(&self, entity: Entity) -> T {
        self.app
            .world()
            .get::<T>(entity)
            .expect("the component is there")
            .clone()
    }

    pub fn has<T: Component>(&self, entity: Entity) -> bool {
        self.app.world().get::<T>(entity).is_some()
    }

    pub fn set<T: Component>(&mut self, entity: Entity, component: T) {
        self.app.world_mut().entity_mut(entity).insert(component);
    }

    pub fn health(&self, entity: Entity) -> f32 {
        self.get::<Health>(entity).current
    }

    pub fn full_health(&self, entity: Entity) -> f32 {
        self.get::<Health>(entity).max
    }

    pub fn set_health(&mut self, entity: Entity, value: f32) {
        let mut health = self.app.world_mut().get_mut::<Health>(entity).unwrap();
        health.current = value;
    }

    /// The end for good, as when a person finishes them: everything falls, with
    /// no time on the ground before.
    pub fn slay(&mut self, player: Entity) {
        self.set(player, Dead);
        self.set_health(player, 0.0);
    }

    /// A player asks to be born again.
    pub fn ask_respawn(&mut self, player: Entity) {
        let message = PlayerCommand::Respawn;
        if self.get::<Player>(player).id == 0 {
            self.command(message);
        } else {
            self.command_from(player, message);
        }
        self.steps(2);
    }

    /// Waits as long as needed after a death and asks to be born again.
    pub fn respawn(&mut self, player: Entity) {
        self.seconds(f64::from(PLAYER_RESPAWN) + 0.2);
        self.ask_respawn(player);
    }

    /// Gives a status as it is written, as if the character gave it to itself.
    pub fn apply(&mut self, entity: Entity, status: &'static StatusDef) -> Given {
        self.give(entity, entity, Dose::new(status), 0)
    }

    /// Gives a status in the name of someone, with a number of cast.
    pub fn give(&mut self, entity: Entity, author: Entity, dose: Dose, cast: u32) -> Given {
        let giver = Giver {
            author,
            cast,
            damage: 1.0,
            healing: 1.0,
        };
        self.app
            .world_mut()
            .get_mut::<Statuses>(entity)
            .unwrap()
            .apply(dose, giver)
    }

    pub fn has_status(&self, entity: Entity, status: &StatusDef) -> bool {
        self.get::<Statuses>(entity)
            .iter()
            .any(|active| active.def.name == status.name)
    }

    pub fn place(&mut self, entity: Entity, position: Vec2) {
        self.set(entity, Position(position));
        self.set(entity, Mover::default());
    }

    pub fn cast(&mut self, caster: Entity, spell: SpellId, point: Vec2, unit: Option<Entity>) {
        self.app.world_mut().write_message(CastRequest {
            caster,
            spell,
            aim: Aim {
                point,
                second_point: None,
                unit,
            },
        });
    }

    /// The single player gives an order.
    pub fn command(&mut self, command: PlayerCommand) {
        self.app.world_mut().write_message(command);
    }

    /// Another person enters the world.
    pub fn guest(&mut self, id: u64, position: Vec2) -> Entity {
        let world = self.app.world_mut();
        let client = ClientId::Client(world.spawn_empty().id());
        let player = NewPlayer {
            player: Player {
                id,
                name: format!("Ospite {id}"),
            },
            controller: Controller(Some(client)),
            position,
            health: None,
            inventory: Inventory::default(),
            tabs: Default::default(),
            gold: Gold::default(),
            fame: Fame::default(),
            lasting: Vec::new(),
        };
        world.spawn(player.into_bundle()).id()
    }

    /// Any player gives an order, as if it came from the network.
    pub fn command_from(&mut self, player: Entity, message: PlayerCommand) {
        let client_id = self.get::<Controller>(player).0.expect("someone plays");
        self.app
            .world_mut()
            .write_message(FromClient { client_id, message });
    }

    /// Any player asks something, as if it came from the network.
    pub fn ask(&mut self, player: Entity, message: SocialCommand) {
        let client_id = self.get::<Controller>(player).0.expect("someone plays");
        self.app
            .world_mut()
            .write_message(FromClient { client_id, message });
    }

    /// Any player asks something at a market, as if it came from the network.
    pub fn trade(&mut self, player: Entity, message: MarketCommand) {
        let client_id = self.get::<Controller>(player).0.expect("someone plays");
        self.app
            .world_mut()
            .write_message(FromClient { client_id, message });
    }

    pub fn inventory(&mut self, player: Entity) -> Mut<'_, Inventory> {
        self.app.world_mut().get_mut(player).expect("a player")
    }

    pub fn weapon(&mut self, player: Entity) -> Option<ItemId> {
        self.inventory(player).weapon()
    }

    /// Puts a wooden sword in place of the weapon in hand, for the tests that
    /// need its spells.
    pub fn hold_wooden_sword(&mut self, player: Entity) {
        let hand = Place::Equipped(Slot::Weapon);
        let mut inventory = self.inventory(player);
        let held = inventory.weapon().expect("a weapon in hand");
        assert!(inventory.discard(hand, held));
        assert!(inventory.put(hand, Item::new(ItemId::WoodenSword)));
        self.steps(2);
    }

    /// Takes in hand the weapon that lies in a slot of the bag.
    pub fn wield(&mut self, player: Entity, slot: usize) {
        let hand = Place::Equipped(Slot::Weapon);
        assert!(self.inventory(player).swap(Place::Bag(slot), hand, None));
        self.steps(2);
    }

    pub fn resource<T: Resource>(&self) -> &T {
        self.app.world().resource::<T>()
    }

    pub fn resource_mut<T: Resource<Mutability = Mutable>>(&mut self) -> Mut<'_, T> {
        self.app.world_mut().resource_mut::<T>()
    }

    /// Resolve a blow without waiting for aiming, movement or a cast.
    pub fn hit(&mut self, author: Entity, spell: SpellId, targets: &[Entity], amount: f32) {
        use bevy::ecs::system::RunSystemOnce;
        use drago_rules::combat::{
            definition::{Effect, EffectKind, Shape, Side},
            effects::Field,
            shapes::Area,
        };

        let targets = targets.to_vec();
        self.app
            .world_mut()
            .run_system_once(move |mut field: Field| {
                let strike = field.spell_strike(author, spell, None, 0, 1).unwrap();
                let own = field.stance(author).unwrap();
                let touched: Vec<_> = targets
                    .iter()
                    .map(|&who| (who, field.side(own, who).unwrap()))
                    .collect();
                let area = Area {
                    shape: Shape::Circle { radius: 3.0 },
                    origin: strike.from,
                    direction: Vec2::X,
                };
                let effect = Effect {
                    side: Side::Hostile,
                    kind: EffectKind::Damage(amount),
                    on_caster: false,
                };
                field.hit(&strike, &area, &touched, &[effect]);
            })
            .unwrap();
    }

    pub fn affect(
        &mut self,
        author: Entity,
        target: Entity,
        effect: drago_rules::combat::definition::EffectKind,
    ) {
        use bevy::ecs::system::RunSystemOnce;
        use drago_rules::combat::effects::Field;

        self.app
            .world_mut()
            .run_system_once(move |mut field: Field| {
                let strike = field
                    .spell_strike(author, SpellId::Slash, None, 0, 1)
                    .unwrap();
                field.affect(&strike, target, effect);
            })
            .unwrap();
    }
}
