//! A battle that goes on one step at a time, for whoever draws it.

use bevy::{platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::FromClient;
use drago_clash::{Clash, army::Army, field::Field, headless};
use drago_rules::{actors::Player, world::grid::Map};

use crate::{
    events::{Event, Watch},
    frame::{self, FighterScore, HeroState, Score},
    info::{self, BattleInfo, Catalog},
    orders::{self, Command},
};

/// Who fights, and their numbers for the page: the places in the army, which
/// never change.
pub struct People {
    pub all: Vec<Entity>,
    pub catalog: Catalog,
    pub hero: Option<usize>,
    numbers: HashMap<Entity, usize>,
}

impl People {
    fn of(army: &Army) -> Self {
        let all: Vec<Entity> = army.minds.iter().map(|mind| mind.entity).collect();
        Self {
            numbers: all.iter().enumerate().map(|(id, who)| (*who, id)).collect(),
            all,
            catalog: Catalog::of(&army.minds),
            hero: army.minds.iter().position(|mind| mind.is_played),
        }
    }

    pub fn number(&self, who: Entity) -> Option<usize> {
        self.numbers.get(&who).copied()
    }
}

pub struct Battle {
    app: App,
    people: People,
    watch: Watch,
    events: Vec<Event>,
    /// Orders refused since the last step, told with the next one.
    refused: Vec<Event>,
}

impl Battle {
    pub fn new(map: Map, field: Field, clash: Clash) -> Self {
        let mut app = headless::app(map, field, clash.seed);
        #[cfg(any(target_arch = "wasm32", test))]
        crate::quiet::stop_the_clocks(&mut app);
        headless::begin(&mut app, clash);
        let world = app.world_mut();
        let people = People::of(world.resource::<Army>());
        // Fights are written down, with their date, only for who has a number.
        for &who in &people.all {
            if let Some(mut player) = world.get_mut::<Player>(who) {
                player.id = 0;
            }
        }
        // The others eat on their own.
        if let Some(hero) = people.hero {
            let mind = world.resource::<Army>().minds[hero];
            world.write_message(FromClient {
                client_id: mind.client,
                message: mind.build.meal(),
            });
        }
        let watch = Watch::new(world, people.all.len());
        Self {
            app,
            people,
            watch,
            events: Vec::new(),
            refused: Vec::new(),
        }
    }

    pub fn info(&self) -> BattleInfo {
        let world = self.app.world();
        let center = world.resource::<Field>().center;
        info::describe(center, &world.resource::<Army>().minds, &self.people.catalog)
    }

    pub fn step(&mut self) {
        self.app.update();
        self.events = std::mem::take(&mut self.refused);
        self.watch
            .look(self.app.world(), &self.people, &mut self.events);
    }

    pub fn clock(&self) -> f32 {
        self.app.world().resource::<Clash>().clock
    }

    pub fn fighters(&self) -> Vec<f32> {
        frame::fighters(self.app.world(), &self.people)
    }

    pub fn events(&self) -> &Vec<Event> {
        &self.events
    }

    pub fn hero(&self) -> Option<HeroState> {
        frame::hero(self.app.world(), &self.people)
    }

    pub fn score(&self) -> Score {
        frame::score(self.app.world())
    }

    pub fn scores(&self) -> Vec<FighterScore> {
        frame::scores(self.app.world())
    }

    pub fn command(&mut self, command: Command) {
        if let Err(event) = orders::give(self.app.world_mut(), &self.people, command) {
            self.refused.push(event);
        }
    }
}
