//! The characters of the people playing: orders, death and return.

mod collapse;
mod commands;
mod execute;
mod executing;
mod get_up;
mod orders;
mod queue;
mod respawn;
mod revived_grace;
mod runic;
mod services;
mod still;

pub(crate) use collapse::collapse;
pub(crate) use commands::handle_commands;
pub(crate) use execute::execute;
pub use executing::Executing;
pub(crate) use get_up::get_up;
pub(crate) use orders::follow_orders;
// The client predicts the walk of its own character with the same limits.
pub use orders::HERE;
pub use queue::COMMITTED;
pub(crate) use queue::run_queues;
pub(crate) use respawn::respawn;
pub use revived_grace::RevivedGrace;

use bevy::{ecs::entity::MapEntities, prelude::*};
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Actor, ActorKind};
use crate::{
    combat::{
        attack::Arms,
        cast::{Aim, Cooldowns},
        crowd::{Assailants, Focused},
        recap::DamageLedger,
        spells::{SpellId, StatusId},
        stats::Stat,
    },
    config::MAP_SIZE,
    dungeons::DungeonId,
    fame::Fame,
    gold::Gold,
    items::{
        catalog::{ItemId, NpcId, Rune},
        inventory::{Held, Inventory, Place, Worn},
        sack::Taking,
        tabs::{LastShown, OwnTabs, TabList, WhichTab},
    },
    mounts::Wounds,
    net::Controller,
    siege::StructureRef,
    state::AppState,
    world::grid::Map,
};

#[derive(Component, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    /// Number of the character. Zero in single player.
    pub id: u64,
    pub name: String,
}

/// What the person playing asks for, already translated from clicks and keys.
/// On a server it can contain anything, so every value is checked.
#[derive(Message, Clone, Copy, Debug, MapEntities, Serialize, Deserialize)]
pub enum PlayerCommand {
    /// A new click on the ground.
    MoveTo(Vec2),
    /// The button is still held down. It never interrupts a spell.
    KeepMoving(Vec2),
    Cast {
        spell: SpellId,
        #[entities]
        aim: Aim,
    },
    /// Chases an enemy and strikes it with the weapon until it falls.
    Attack(#[entities] Entity),
    /// Drops whatever the character is doing, spells included.
    Stop,
    OpenChest,
    CloseChest,
    /// Walks to a portal, or to something of a dungeon, and uses it.
    Use(#[entities] Entity),
    /// Walks to the vault of the city and opens it.
    OpenVault,
    CloseVault,
    /// Moves the materials of the bag to the tab that is on the screen.
    DepositMaterials,
    /// Shows another tab of the open vault: see [`crate::items::tabs`].
    OpenTab(WhichTab),
    /// Moves an item to the first free place or pile of a tab, which need not be
    /// the one on the screen.
    MoveToTab {
        from: Place,
        to: WhichTab,
    },
    /// Joins the piles of the bag and puts it in order.
    TidyBag,
    /// Takes some pieces of a pile of the bag or of the vault and leaves the
    /// others: into a free slot of the same container, or to the other side, the
    /// tab on the screen or the bag. The pile must still be of this item.
    SplitStack {
        place: Place,
        item: ItemId,
        amount: u8,
        across: bool,
    },
    /// Walks to a sack on the ground and opens it.
    OpenSack(#[entities] Entity),
    CloseSack,
    /// Takes something from the open sack.
    Take(Taking),
    MoveItem {
        from: Place,
        to: Place,
    },
    /// Chooses one of the spells of an item, in place of the other of its group.
    ChooseSpell {
        place: Place,
        spell: SpellId,
    },
    /// Gets off the animal, or calls it, or stops calling it: see
    /// [`crate::mounts`].
    Mount,
    /// Walks to somebody of the city and opens their window.
    Talk(NpcId),
    CloseCrafter,
    /// Asks the crafter of the open window for an item, of this very tier.
    Craft(ItemId),
    /// Asks the guide of the open window for a floor of a dungeon, from zero.
    Explore(DungeonId, u8),
    /// Walks to a tree or a rock and gathers from it.
    Gather(IVec2),
    /// Destroys the item in a place, if it is still this one.
    Discard {
        place: Place,
        item: ItemId,
    },
    /// Uses up a piece of the item in a place of the bag, if it is still this
    /// one.
    Consume {
        place: Place,
        item: ItemId,
    },
    /// Permanently sockets a rune into an unruned weapon, consuming the rune.
    SocketRune {
        weapon: Place,
        rune: Place,
    },
    /// Replaces and destroys the current rune: paid to who changes runes, or
    /// free at Oreste in the builds for trying.
    ReplaceRune {
        weapon: Place,
        rune: Place,
    },
    /// Asks who sells runes, in the open window, for one of them.
    BuyRune(Rune),
    /// Asks who repairs, in the open window, to bring back to 100% the item in
    /// a place, if it is still this one.
    Repair {
        place: Place,
        item: ItemId,
    },
    /// The key of a spell that lasts while held was let go.
    ReleaseSpell {
        spell: SpellId,
    },
    /// Walks to a player on the ground and finishes them.
    Finish(#[entities] Entity),
    /// Comes back after a death, once the wait is over.
    Respawn,
    /// Raises the field banner of the bag, or lowers it: see [`crate::siege`].
    RaiseBanner,
    /// Starts a siege of the territory.
    DeclareSiege,
    /// Builds what goes on a slot of the plot.
    Build(u8),
    /// Walks to a structure of the plot and strikes it until it falls.
    Strike(StructureRef),
    /// Walks to a gate of the own guild and goes through it.
    PassGate(u8),
    /// Walks to the broken core and claims the territory.
    Claim,
    /// Accept a normal death instead of waiting to get back up from a KO.
    GiveUp,
}

impl PlayerCommand {
    /// Whether it touches what is worn or its spells: not allowed in combat.
    pub fn changes_equipment(&self) -> bool {
        match self {
            Self::ChooseSpell { .. } | Self::SocketRune { .. } | Self::ReplaceRune { .. } => true,
            Self::MoveItem { from, to } => [from, to]
                .iter()
                .any(|place| matches!(place, Place::Equipped(_))),
            Self::Discard { place, .. } => matches!(place, Place::Equipped(_)),
            Self::MoveToTab { from, .. } => matches!(from, Place::Equipped(_)),
            _ => false,
        }
    }

    /// Whether it makes a player who is finishing somebody do something else.
    /// Holding the button down does not, unless it moves them.
    fn stops_finishing(&self) -> bool {
        matches!(
            self,
            Self::MoveTo(_)
                | Self::Cast { .. }
                | Self::Attack(_)
                | Self::Stop
                | Self::OpenChest
                | Self::Use(_)
                | Self::OpenVault
                | Self::OpenSack(_)
                | Self::Talk(_)
                | Self::Gather(_)
                | Self::Mount
                | Self::Finish(_)
                | Self::Strike(_)
                | Self::PassGate(_)
                | Self::Claim
        )
    }
}

/// Something to do after walking close enough. Its player sees it too, to draw
/// a ring under the enemy.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Order {
    #[default]
    None,
    Cast {
        spell: SpellId,
        #[entities]
        unit: Entity,
        /// Enemy to go back to after the spell.
        #[entities]
        then: Option<Entity>,
    },
    Attack(#[entities] Entity),
    OpenChest,
    /// See [`crate::dungeons::Fixture`].
    Use(#[entities] Entity),
    OpenVault,
    OpenSack(#[entities] Entity),
    Talk(NpcId),
    /// The tile of a tree or of a rock.
    Gather(IVec2),
    /// A player on the ground: see [`Executing`].
    Finish(#[entities] Entity),
    /// A structure of the plot: see [`crate::siege::Striking`].
    Strike(StructureRef),
    /// A gate of the plot, by its slot.
    PassGate(u8),
    /// The core of the plot: see [`crate::siege::Claiming`].
    Claim,
}

/// Commands given a little too early. They run as soon as they can, instead of
/// being lost.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Queue {
    walk: Option<Vec2>,
    /// Spell, aim and seconds before it is forgotten.
    cast: Option<(SpellId, Aim, f32)>,
}

/// Seconds left before a dead player can ask to come back.
#[derive(Component, Debug, Serialize, Deserialize)]
pub struct Respawning(pub f32);

/// A player about to enter the world.
#[derive(Clone, Debug)]
pub struct NewPlayer {
    pub player: Player,
    pub controller: Controller,
    pub position: Vec2,
    /// Full health when missing.
    pub health: Option<f32>,
    pub inventory: Inventory,
    /// The tabs of the vault that they bought.
    pub tabs: OwnTabs,
    pub gold: Gold,
    pub fame: Fame,
    /// What stays from the last visit, with the seconds left.
    pub lasting: Vec<(StatusId, f32)>,
}

impl NewPlayer {
    pub fn into_bundle(self) -> impl Bundle {
        let stats = self.inventory.stats(false);
        let mut actor = Actor::new(ActorKind::Player, self.position)
            .wearing(stats, Arms(self.inventory.attack(false)));
        actor.cooldowns = Cooldowns::of_keys();
        for (status, seconds) in self.lasting {
            actor.statuses.restore(status, seconds);
        }
        // A food can raise the most that the saved health can be.
        let max = stats.health * actor.statuses.multiplier(Stat::Health);
        actor.health.set_max(max);
        actor.health.current = self.health.map_or(max, |health| health.clamp(1.0, max));
        (
            actor,
            self.player,
            self.controller,
            Held(self.inventory.weapon()),
            Worn::from(&self.inventory),
            self.inventory,
            (self.tabs, LastShown::default(), TabList::default()),
            (self.gold, self.fame),
            Order::None,
            Queue::default(),
            Assailants::default(),
            Focused::default(),
            Wounds::default(),
            DamageLedger::default(),
            DespawnOnExit(AppState::Playing),
        )
    }
}

pub(crate) fn spawn_solo(mut commands: Commands, map: Res<Map>) {
    let player = NewPlayer {
        player: Player::default(),
        controller: Controller(Some(ClientId::Server)),
        position: map.start,
        health: None,
        inventory: Inventory::default(),
        tabs: OwnTabs::default(),
        gold: Gold::default(),
        fame: Fame::default(),
        lasting: Vec::new(),
    };
    commands.spawn(player.into_bundle());
}

/// Points come from outside: far ones are brought back to the edge of the map.
fn on_map(point: Vec2) -> Option<Vec2> {
    let edge = Vec2::splat(MAP_SIZE as f32);
    point.is_finite().then(|| point.clamp(Vec2::ZERO, edge))
}
