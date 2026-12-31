//! Mouse and keyboard. The rest of the game receives only [`PlayerCommand`]s.

use bevy::{
    ecs::system::SystemParam,
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    picking::hover::{HoverMap, Hovered},
    prelude::*,
    window::PrimaryWindow,
};
use drago_rules::gathering::{Deposit, Gathering, is_enough, pieces_left};

use crate::{
    actors::{ActorKind, Allegiance, Player, Position, Stance, player::PlayerCommand, side_of},
    battle::Team,
    combat::{
        cast::{self, Aim, Casting, Channeling, Cooldowns, Refusal},
        damage::{Dead, Shielded},
        definition::{Side, SpellDef, Targeting},
        fight::InCombat,
        knocked_out::KnockedOut,
        mana::Mana,
        shove::Shove,
        spells::SpellId,
        status::Statuses,
    },
    config::CAST_BUFFER,
    dungeons::{Fixture, Slot, Way},
    items::{
        catalog::{ItemId, NpcId, Slot as Worn},
        chest::{AtChest, Chest, DungeonChest},
        inventory::{Inventory, Item, Place, SpellKey},
        pile::GoldPile,
        sack::Sack,
    },
    keys::Action,
    mounts::{Calling, Riding},
    online::LocalPlayer,
    render::{
        Closeness, DrawSet, Drawn,
        atlas::Frame,
        dungeons::{Unseen, picture},
        frames, skull_area, snapped,
        sprites::{OwnAnimal, half_width, height, pile_picture},
    },
    selection::{Selection, Tracked},
    settings::{CastMode, Settings},
    siege::{
        Banner, Plot, Refusal as SiegeRefusal, Side as SiegeSide, SlotKind, StructureRef,
        Territory, has_tool,
    },
    social::Party,
    state::AppState,
    ui::{
        chat::is_not_writing, item_card::needed_tool, lobby::is_waiting, party::Person,
        settings::SettingsWindow, world_map::WorldMap,
    },
    world::{
        grid::{Map, tile_center, tile_of},
        iso::TILE_WIDTH,
    },
};

/// Seconds between two orders while the right button is held down.
const REPEAT: f32 = 0.05;
const DOUBLE_CLICK: f64 = 0.3;
/// Pixels around a character that still count as pointing at it.
const TOLERANCE: f32 = 5.0;
/// Pixels within which an aimed spell finds a target on its own.
const ASSISTANCE: f32 = TILE_WIDTH * 2.0;
/// Screen pixels on a touchpad that are worth one notch of the wheel.
const SWIPE: f32 = 80.0;
/// Pixels around the feet of a crafter that still count as pointing at it: on
/// each side, below, and above its head, where its name is.
const CRAFTER_SIDE: f32 = 14.0;
const CRAFTER_BELOW: f32 = 8.0;
const CRAFTER_ABOVE: f32 = 14.0;
/// Tiles where the foot of a tree under the mouse can be: towards who looks as
/// far as the tallest giant reaches, and to its sides.
const TREE_TILES: std::ops::RangeInclusive<i32> = -2..=10;
/// Part of the width of a tree, on each side, that is mostly empty.
const TREE_MARGIN: f32 = 0.15;
/// Pixels above the ground of what is left of a tree or of a rock.
const REST_HEIGHT: f32 = 16.0;
/// Pixels around a sack that still count as pointing at it: sacks are small, and
/// the name over them can be clicked too.
const SACK_MARGIN: f32 = 3.0;
const SACK_ABOVE: f32 = 14.0;

/// The bag has no place for one more thing.
pub const FULL_BAG: Notice = Notice("La borsa è piena");
pub const FULL_VAULT: Notice = Notice("Il Deposito è pieno");

/// Spell waiting for the click, or for the key to be let go.
#[derive(Resource, Default, Debug)]
pub struct Aiming(pub Option<SpellId>);

/// First point of a spell aimed with two, when already chosen. It counts only
/// while that spell is being aimed.
#[derive(Resource, Default, Debug)]
pub struct Anchor(pub Option<Vec2>);

/// The empty slot of the territory waiting for the confirmation to be built.
#[derive(Resource, Default, Debug)]
pub struct Building(pub Option<u8>);

/// What a click does on something of the territory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    /// On an empty slot: it asks to confirm.
    Build(SlotKind),
    Strike,
    Pass,
    Claim,
    /// Something of the own guild that only tells what it is.
    Nothing,
}

/// The slot or the core under the mouse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiegeSpot {
    pub target: StructureRef,
    /// What a click does, or why it can do nothing.
    pub deed: Result<Deed, &'static str>,
}

impl SiegeSpot {
    /// Whether a click is for this. The other button walks by what it cannot
    /// use, and through the empty slots.
    fn takes(&self, left: bool) -> bool {
        match self.deed {
            Ok(Deed::Build(_)) | Err(_) => left,
            Ok(Deed::Nothing) => false,
            Ok(_) => true,
        }
    }
}

/// Pixels around the foot of a wall where its picture is.
const WALL_SIDE: f32 = 13.0;
const WALL_BELOW: f32 = 7.0;
const WALL_ABOVE: f32 = 30.0;
/// The same around the crystal of the core, whole or broken.
const CORE_SIDE: f32 = 20.0;
const CORE_ABOVE: f32 = 62.0;
const BROKEN_ABOVE: f32 = 30.0;

/// What a tree or a rock has for who clicks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harvest {
    /// Some pieces, on this tile.
    Vein(IVec2),
    /// Nothing, until it grows back.
    Nothing,
    /// Nothing ever: the tree is too big.
    Giant,
}

/// The selected character, as the spells see it.
#[derive(Clone, Copy, Debug)]
struct Chosen {
    unit: Entity,
    side: Side,
    at: Vec2,
    /// Tiles between the player and its body.
    distance: f32,
}

/// What the mouse points at in the world.
#[derive(Resource, Default, Debug)]
pub struct Pointer {
    pub ground: Option<Vec2>,
    /// The mouse is over the interface: clicks are not for the world.
    pub is_on_interface: bool,
    /// Enemy right under the mouse.
    pub enemy: Option<Entity>,
    /// Space has no distance limit or aim assistance setting.
    nearest_enemy: Option<Entity>,
    /// Whoever is right under the mouse, friend or enemy, but not oneself.
    pub character: Option<Entity>,
    /// Characters that a spell cast now would take, without a selected one: the
    /// nearest enemy, and who is under the mouse or else oneself.
    hostile: Option<Entity>,
    allied: Option<Entity>,
    /// The same, but right under the mouse: they come before the selected one.
    pointed_hostile: Option<Entity>,
    pointed_allied: Option<Entity>,
    chosen: Option<Chosen>,
    /// The person whose name is under the mouse, in the window of the party.
    named: Option<Chosen>,
    /// Why the companion chosen by name cannot be helped. A spell must not end on
    /// oneself instead.
    lost: Option<Notice>,
    pub sack: Option<Entity>,
    /// A pile of Gold under the mouse, only to say how much it is: no click is
    /// for it.
    pub pile: Option<Entity>,
    pub is_on_chest: bool,
    /// A portal, or something else to use in a dungeon.
    pub fixture: Option<Entity>,
    pub is_on_vault: bool,
    pub crafter: Option<NpcId>,
    /// The animal that the player left nearby.
    pub is_on_animal: bool,
    pub harvest: Option<Harvest>,
    /// Somebody fallen under the mouse, who can be finished.
    pub finishable: Option<Entity>,
    /// The mouse is over their skull: only there a click finishes them.
    pub is_on_skull: bool,
    pub siege: Option<SiegeSpot>,
}

impl Pointer {
    /// Where a spell cast now would go. The preview asks here too, so what one
    /// sees is what leaves.
    ///
    /// Who is right under the mouse comes first, then the selected character if
    /// the spell is for its side, then whatever the mouse is near.
    pub fn aim(&self, def: &SpellDef) -> Result<Aim, Notice> {
        let ground = self.ground.unwrap_or_default();
        let Targeting::Unit(side) = def.targeting else {
            return Ok(Aim {
                point: self.chosen_point(def).unwrap_or(ground),
                second_point: None,
                unit: None,
            });
        };
        if let Some(notice) = self.lost.filter(|_| side == Side::Allied) {
            return Err(notice);
        }
        let (pointed, near) = match side {
            Side::Hostile => (self.pointed_hostile, self.hostile),
            Side::Allied => (self.pointed_allied, self.allied),
        };
        let chosen = self.chosen.filter(|chosen| chosen.side == side);
        let unit = pointed.or(chosen.map(|chosen| chosen.unit)).or(near);
        if unit.is_none() {
            return Err(Notice("Nessun bersaglio: punta un nemico"));
        }
        Ok(Aim {
            point: ground,
            second_point: None,
            unit,
        })
    }

    /// Where the selected character is, for a spell aimed at a point or in a
    /// direction that can reach it.
    fn chosen_point(&self, def: &SpellDef) -> Option<Vec2> {
        // Who dashes or jumps away must be able to choose where, and so who
        // draws with two points.
        if matches!(def.targeting, Targeting::Caster | Targeting::TwoPoints) || def.motion.is_some()
        {
            return None;
        }
        let side = if def.affects(Side::Hostile) {
            Side::Hostile
        } else if def.affects(Side::Allied) {
            Side::Allied
        } else {
            return None;
        };
        let pointed = match side {
            Side::Hostile => self.pointed_hostile,
            Side::Allied => self.pointed_allied,
        };
        // Beyond the range the spell stops at its edge, on the way to the name.
        if let Some(named) = self.named.filter(|_| side == Side::Allied) {
            return Some(named.at);
        }
        self.chosen
            .filter(|chosen| chosen.side == side)
            .filter(|chosen| pointed.is_none_or(|unit| unit == chosen.unit))
            .filter(|chosen| chosen.distance <= def.reach())
            .map(|chosen| chosen.at)
    }

    /// Where the person whose name is under the mouse stands.
    pub fn named_point(&self) -> Option<Vec2> {
        self.named.map(|named| named.at)
    }

    /// The mouse is on a name in the window of the party: it counts as the mouse
    /// on that person.
    fn point_at_name(&mut self, targets: &Targets, name: &str) {
        match targets.named(name) {
            Ok(unit) => {
                self.pointed_allied = Some(unit);
                self.named = targets.chosen(unit);
            }
            Err(notice) => {
                self.pointed_allied = None;
                self.lost = Some(notice);
            }
        }
    }
}

/// Where a spell cast on oneself goes, if it can.
fn aim_at_oneself(def: &SpellDef, me: Entity, at: Vec2) -> Result<Aim, Notice> {
    let unit = match def.targeting {
        Targeting::Caster | Targeting::Ground | Targeting::TwoPoints => None,
        Targeting::Unit(Side::Allied) => Some(me),
        Targeting::Unit(Side::Hostile) | Targeting::Direction => {
            return Err(Notice("Questa spell non si può usare su di te"));
        }
    };
    Ok(Aim {
        point: at,
        second_point: None,
        unit,
    })
}

/// The area of a spell drawn with two points starts from the first one, when it
/// is already chosen, and looks towards where it would go now.
fn anchored(def: &SpellDef, aim: Result<Aim, Notice>, anchor: Option<Vec2>) -> Result<Aim, Notice> {
    let first = anchor.filter(|_| def.targeting == Targeting::TwoPoints);
    aim.map(|aim| match first {
        Some(first) => Aim {
            point: first,
            second_point: Some(aim.point),
            ..aim
        },
        None => aim,
    })
}

/// Short text that tells the player why nothing happened.
#[derive(Message, Clone, Copy, Debug)]
pub struct Notice(pub &'static str);

/// A walking order given with a new click, to mark its place.
#[derive(Message, Clone, Copy, Debug)]
pub struct Clicked(pub Vec2);

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Aiming>()
            .init_resource::<Anchor>()
            .init_resource::<Building>()
            .init_resource::<Pointer>()
            .add_message::<Notice>()
            .add_message::<Clicked>()
            .add_systems(
                Update,
                (
                    read_pointer,
                    (
                        (use_spells, use_mount).chain().run_if(is_not_writing),
                        use_mouse,
                        use_wheel,
                    )
                        .chain()
                        .run_if(|window: Res<SettingsWindow>| !window.is_open)
                        .run_if(not(is_waiting)),
                    stop_aiming.run_if(is_waiting),
                )
                    .chain()
                    .in_set(DrawSet::Input),
            )
            .add_systems(Update, notice_full_bag.in_set(DrawSet::Input))
            .add_systems(OnExit(AppState::Playing), stop_aiming);
    }
}

fn stop_aiming(mut aiming: ResMut<Aiming>) {
    aiming.0 = None;
}

/// Whether one more piece of what a tile gives does not fit in the bag.
fn is_too_full(map: &Map, inventory: &Inventory, at: IVec2) -> bool {
    map.vein(at)
        .is_some_and(|vein| !inventory.has_room(Item::new(vein.material())))
}

/// Which tool is missing to take what a tile gives.
fn missing_tool(map: &Map, inventory: &Inventory, at: IVec2) -> Option<Notice> {
    let vein = map
        .vein(at)
        .filter(|vein| !is_enough(*vein, inventory.tool()))?;
    needed_tool(vein.material().def()).map(Notice)
}

/// Nobody says why the gathering stopped, but the bag tells.
fn notice_full_bag(
    map: Res<Map>,
    player: Single<(&Inventory, Option<&Gathering>), With<LocalPlayer>>,
    mut last: Local<Option<IVec2>>,
    mut notices: MessageWriter<Notice>,
) {
    let (inventory, gathering) = *player;
    let before = std::mem::replace(&mut *last, gathering.map(|gathering| gathering.at));
    if gathering.is_none() && before.is_some_and(|at| is_too_full(&map, inventory, at)) {
        notices.write(FULL_BAG);
    }
}

type Clickable = (
    Allegiance,
    &'static ActorKind,
    &'static Drawn,
    Has<Riding>,
    Has<Shielded>,
);

/// Whether the city protects them. From outside its arena the dragon is shielded
/// too, and so are the bosses of the dungeons, but clicking them is how one walks
/// there.
fn is_safe(kind: &ActorKind, is_shielded: bool) -> bool {
    is_shielded && matches!(kind, ActorKind::Player)
}

/// Things in the world that can be clicked.
#[derive(SystemParam)]
struct Targets<'w, 's> {
    map: Res<'w, Map>,
    characters: Query<'w, 's, Clickable, (Without<Dead>, Without<Unseen>)>,
    sacks: Query<'w, 's, (Entity, &'static Position), With<Sack>>,
    piles: Query<'w, 's, (Entity, &'static GoldPile, &'static Position)>,
    deposits: Query<'w, 's, &'static Deposit>,
    fixtures: Query<'w, 's, (Entity, &'static Fixture, &'static Position)>,
    animal: OwnAnimal<'w, 's>,
    player: Query<'w, 's, Allegiance, With<LocalPlayer>>,
    places: Query<'w, 's, &'static Position>,
    people: Query<'w, 's, (Entity, &'static Player, Has<Dead>), Without<Unseen>>,
    fallen: Query<
        'w,
        's,
        (Entity, &'static Drawn, Option<&'static Party>),
        (With<KnockedOut>, Without<LocalPlayer>, Without<Unseen>),
    >,
    finisher:
        Query<'w, 's, Option<&'static Party>, (With<LocalPlayer>, Without<Dead>, Without<Team>)>,
    territory: Res<'w, Territory>,
    besieger: Query<
        'w,
        's,
        (
            Option<&'static SiegeSide>,
            &'static Inventory,
            Has<Banner>,
            &'static Position,
        ),
        With<LocalPlayer>,
    >,
}

impl Targets<'_, '_> {
    /// Who has this name, if a spell can reach them.
    fn named(&self, name: &str) -> Result<Entity, Notice> {
        let found = self
            .people
            .iter()
            .find(|(_, player, _)| player.name == name);
        match found {
            Some((_, _, true)) => Err(Notice("Il tuo compagno è caduto")),
            Some((entity, ..)) => Ok(entity),
            None => Err(Notice("Compagno troppo lontano")),
        }
    }

    fn chosen(&self, unit: Entity) -> Option<Chosen> {
        let me = self.player.single().ok()?;
        let (other, kind, .., is_shielded) = self.characters.get(unit).ok()?;
        let side = side_of(me.into(), other.into());
        if side == Side::Hostile && is_safe(kind, is_shielded) {
            return None;
        }
        let at = self.places.get(unit).ok()?.0;
        let distance = self.places.get(me.0).ok()?.0.distance(at) - kind.def().radius;
        Some(Chosen {
            unit,
            side,
            at,
            distance,
        })
    }

    /// Character of the wanted side nearest to the mouse, with its distance.
    /// Nobody can hurt who is safe in the city, so they are not enemies to aim at.
    fn nearest(&self, mouse: Vec2, view: Rect, side: Side) -> Option<(Entity, f32)> {
        let me = self.player.single().ok()?;
        self.nearest_of(mouse, view, |other, is_safe| {
            side_of(me.into(), other) == side && !(is_safe && side == Side::Hostile)
        })
    }

    fn nearest_other(&self, mouse: Vec2, view: Rect) -> Option<(Entity, f32)> {
        let me = Stance::from(self.player.single().ok()?);
        self.nearest_of(mouse, view, |other, _| other.entity() != me.entity())
    }

    fn nearest_of(
        &self,
        mouse: Vec2,
        view: Rect,
        is_wanted: impl Fn(Stance, bool) -> bool,
    ) -> Option<(Entity, f32)> {
        self.characters
            .iter()
            .filter(|(other, kind, .., is_shielded)| {
                is_wanted((*other).into(), is_safe(kind, *is_shielded))
            })
            .filter_map(|((entity, ..), kind, drawn, is_riding, _)| {
                let half = half_width(*kind, is_riding);
                let feet = snapped(&self.map, drawn.0);
                let body = Rect::from_corners(
                    feet - Vec2::new(half, 3.0),
                    feet + Vec2::new(half, height(*kind, is_riding)),
                );
                (!view.intersect(body).is_empty())
                    .then(|| (entity, mouse.distance(mouse.clamp(body.min, body.max))))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The fallen person under the mouse who can be finished, and whether the
    /// mouse is on their skull. The people of one's own party cannot.
    fn fallen(&self, mouse: Vec2) -> Option<(Entity, bool)> {
        let own = self.finisher.single().ok()?;
        self.fallen
            .iter()
            .filter(|(.., party)| own.is_none() || *party != own)
            .filter_map(|(entity, drawn, _)| {
                let feet = snapped(&self.map, drawn.0);
                let half = half_width(ActorKind::Player, false);
                let body = Rect::from_corners(
                    feet - Vec2::new(half, 3.0),
                    feet + Vec2::new(half, height(ActorKind::Player, false)),
                );
                let skull = skull_area(&self.map, drawn.0);
                let is_on_skull = skull.contains(mouse);
                (is_on_skull || body.inflate(TOLERANCE).contains(mouse))
                    .then(|| (entity, is_on_skull, skull.center().distance(mouse)))
            })
            // A skull under the mouse comes before the body of somebody else.
            .min_by(|a, b| b.1.cmp(&a.1).then(a.2.total_cmp(&b.2)))
            .map(|(entity, is_on_skull, _)| (entity, is_on_skull))
    }

    /// The nearest to the mouse: after a fight there can be many together.
    fn sack(&self, mouse: Vec2) -> Option<Entity> {
        let picture: &Frame = &frames::SACK[0][0];
        self.sacks
            .iter()
            .filter_map(|(entity, position)| {
                let body = picture.bounds(snapped(&self.map, position.0));
                let mut area = body.inflate(SACK_MARGIN);
                area.max.y += SACK_ABOVE;
                area.contains(mouse)
                    .then(|| (entity, body.center().distance(mouse)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(entity, _)| entity)
    }

    fn pile(&self, mouse: Vec2) -> Option<Entity> {
        self.piles
            .iter()
            .filter_map(|(entity, pile, position)| {
                let picture = pile_picture(pile.amount);
                let body = picture.bounds(snapped(&self.map, position.0));
                body.contains(mouse)
                    .then(|| (entity, body.center().distance(mouse)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(entity, _)| entity)
    }

    /// The nearest to who looks, when the pictures cover each other.
    fn fixture(&self, mouse: Vec2) -> Option<Entity> {
        self.fixtures
            .iter()
            .filter(|(_, fixture, position)| {
                let (_, frame) = picture(**fixture);
                let body = frame.bounds(snapped(&self.map, position.0));
                body.contains(mouse)
            })
            .max_by(|(.., a), (.., b)| a.0.element_sum().total_cmp(&b.0.element_sum()))
            .map(|(entity, ..)| entity)
    }

    fn crafter(&self, mouse: Vec2) -> Option<NpcId> {
        let city = self.map.city?;
        let top = height(ActorKind::Player, false) + CRAFTER_ABOVE;
        city.npcs()
            .find(|(_, place)| {
                let feet = snapped(&self.map, *place);
                let body = Rect::from_corners(
                    feet - Vec2::new(CRAFTER_SIDE, CRAFTER_BELOW),
                    feet + Vec2::new(CRAFTER_SIDE, top),
                );
                body.contains(mouse)
            })
            .map(|(npc, _)| npc)
    }

    fn is_on_vault(&self, mouse: Vec2) -> bool {
        let vault: &Frame = &frames::VAULT[0][0];
        self.map.city.is_some_and(|city| {
            city.vaults().any(|place| {
                let mut body = vault.bounds(snapped(&self.map, place));
                body.max.y += CRAFTER_ABOVE;
                body.contains(mouse)
            })
        })
    }

    /// The core, a standing piece or an empty slot where one can build, under
    /// the mouse. Nothing without a plot on the map.
    fn siege(&self, mouse: Vec2) -> Option<SiegeSpot> {
        let plot = self.map.plot?;
        let (side, ..) = self.besieger.single().ok()?;
        let side = side.copied();
        let spot = |target| SiegeSpot {
            target,
            deed: self.deed(plot, target),
        };

        let above = if self.territory.core > 0.0 {
            CORE_ABOVE
        } else {
            BROKEN_ABOVE
        };
        let feet = snapped(&self.map, plot.center);
        let core = Rect::from_corners(
            feet - Vec2::new(CORE_SIDE, WALL_BELOW),
            feet + Vec2::new(CORE_SIDE, above),
        );
        if core.contains(mouse) {
            return Some(spot(StructureRef::Core));
        }

        let under = tile_of(self.map.to_ground(mouse));
        let covers = |at: IVec2| {
            let feet = snapped(&self.map, tile_center(at));
            at == under
                || Rect::from_corners(
                    feet - Vec2::new(WALL_SIDE, WALL_BELOW),
                    feet + Vec2::new(WALL_SIDE, WALL_ABOVE),
                )
                .contains(mouse)
        };
        let standing = (0..Plot::slots().len())
            .filter(|slot| self.territory.pieces[*slot].is_some())
            .flat_map(|slot| plot.tiles(slot).map(move |at| (slot, at)))
            .filter(|(_, at)| covers(*at))
            // The one in front covers the others.
            .max_by_key(|(_, at)| at.element_sum());
        if let Some((slot, _)) = standing {
            return Some(spot(StructureRef::Piece(slot as u8)));
        }

        // An empty slot is something only for who can build there: everybody
        // else walks over it.
        let slot = plot.slot_at(under)? as u8;
        self.territory
            .may_build(side, slot)
            .is_ok()
            .then(|| spot(StructureRef::Piece(slot)))
    }

    /// The host decides: this only says in advance what it will answer.
    fn deed(&self, plot: Plot, target: StructureRef) -> Result<Deed, &'static str> {
        let Ok((side, inventory, has_banner, position)) = self.besieger.single() else {
            return Ok(Deed::Nothing);
        };
        let side = side.copied();
        let territory = &*self.territory;
        let is_own = side.is_some_and(|side| side.id == territory.owner);
        let strike = || {
            territory
                .may_strike(side, target)
                .and_then(|()| has_tool(inventory, target))
                .map(|()| Deed::Strike)
                .map_err(SiegeRefusal::message)
        };
        match target {
            StructureRef::Core if is_own => Ok(Deed::Nothing),
            StructureRef::Core if territory.core <= 0.0 => {
                territory.may_claim(side).map_err(SiegeRefusal::message)?;
                if inventory.count(ItemId::FieldBanner) == 0 {
                    Err(SiegeRefusal::NoBanner.message())
                } else if !has_banner {
                    Err("Attiva prima il tuo stendardo")
                } else {
                    Ok(Deed::Claim)
                }
            }
            StructureRef::Core => strike(),
            StructureRef::Piece(slot) => {
                let index = usize::from(slot);
                let Some(kind) = Plot::slots().get(index).map(|slot| slot.kind) else {
                    return Ok(Deed::Nothing);
                };
                if territory.pieces[index].is_none() {
                    territory
                        .may_build(side, slot)
                        .map_err(SiegeRefusal::message)?;
                    let (material, count) = kind.cost();
                    if !plot.contains(position.0) {
                        Err(SiegeRefusal::NotOnPlot.message())
                    } else if inventory.count(material) < count {
                        Err(SiegeRefusal::NoMaterials.message())
                    } else {
                        Ok(Deed::Build(kind))
                    }
                } else if !is_own {
                    strike()
                } else if kind == SlotKind::Gate {
                    Ok(Deed::Pass)
                } else {
                    Ok(Deed::Nothing)
                }
            }
        }
    }

    /// The tree or the rock under the mouse. When their pictures cover each
    /// other, the nearest to who looks.
    fn harvest(&self, mouse: Vec2) -> Option<Harvest> {
        let under = tile_of(self.map.to_ground(mouse));
        TREE_TILES
            .flat_map(|y| TREE_TILES.map(move |x| under + IVec2::new(x, y)))
            .filter_map(|at| Some((at, self.harvest_of(at)?)))
            .filter(|&(at, harvest)| at == under || self.covers(at, harvest, mouse))
            .max_by_key(|(at, _)| at.element_sum())
            .map(|(_, harvest)| harvest)
    }

    fn harvest_of(&self, at: IVec2) -> Option<Harvest> {
        if self.map.is_giant(at) {
            return Some(Harvest::Giant);
        }
        self.map.vein(at)?;
        Some(if pieces_left(at, self.deposits) > 0 {
            Harvest::Vein(at)
        } else {
            Harvest::Nothing
        })
    }

    /// Whether the picture of a tree or of a rock is under the mouse.
    fn covers(&self, at: IVec2, harvest: Harvest, mouse: Vec2) -> bool {
        let Some(tile) = self.map.tile(at) else {
            return false;
        };
        let Some(prop) = tile.prop() else {
            return false;
        };
        let frame: &Frame = if harvest == Harvest::Giant {
            &frames::GIANTS[prop as usize][tile.variant()]
        } else {
            &frames::PROPS[prop as usize][tile.variant()]
        };
        let feet = snapped(&self.map, tile_center(at));
        let mut body = frame.bounds(feet);
        let margin = body.width() * TREE_MARGIN;
        body.min.x += margin;
        body.max.x -= margin;
        if harvest == Harvest::Nothing {
            body.max.y = body.max.y.min(feet.y + REST_HEIGHT);
        }
        body.contains(mouse)
    }
}

fn read_pointer(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &Transform), With<Camera2d>>,
    hovered: Res<HoverMap>,
    interface: Query<(), With<Node>>,
    settings: Res<Settings>,
    (selection, tracked): (Res<Selection>, Res<Tracked>),
    names: Query<(&Hovered, &Person)>,
    targets: Targets,
    mut pointer: ResMut<Pointer>,
) {
    *pointer = Pointer::default();
    pointer.chosen = selection
        .0
        .filter(|_| settings.aims_at_selected)
        .and_then(|unit| targets.chosen(unit));
    let (camera, transform) = *camera;
    let transform = GlobalTransform::from(*transform);
    let world = |point| camera.viewport_to_world_2d(&transform, point).ok();
    let Some(mouse) = window.cursor_position().and_then(world) else {
        return;
    };
    // The dragon exists even when its arena is far off screen.
    let (Some(a), Some(b)) = (world(Vec2::ZERO), world(window.size())) else {
        return;
    };
    let view = Rect::from_corners(a, b);
    let map = &targets.map;
    pointer.ground = Some(map.to_ground(mouse));

    let within = |found: Option<(Entity, f32)>, reach: f32| {
        found
            .filter(|(_, distance)| *distance <= reach)
            .map(|(entity, _)| entity)
    };
    let reach = if settings.assists_aim {
        ASSISTANCE
    } else {
        TOLERANCE
    };
    let enemy = targets.nearest(mouse, view, Side::Hostile);
    pointer.nearest_enemy = enemy.map(|(entity, _)| entity);
    pointer.hostile = within(enemy, reach);
    pointer.pointed_hostile = within(enemy, TOLERANCE);
    pointer.pointed_allied = within(targets.nearest(mouse, view, Side::Allied), TOLERANCE);
    if let Some((_, person)) = names.iter().find(|(hovered, _)| hovered.get()) {
        pointer.point_at_name(&targets, &person.0);
    } else if let Some(name) = tracked.name.as_ref().filter(|_| tracked.is_target)
        && settings.aims_at_selected
        && pointer.pointed_allied.is_none()
    {
        pointer.lost = targets.named(name).err();
    }
    // Healing without pointing at anybody is for oneself.
    pointer.allied = pointer
        .pointed_allied
        .or_else(|| targets.player.single().ok().map(|me| me.0));

    pointer.is_on_interface = hovered
        .values()
        .flat_map(|entities| entities.keys())
        .any(|entity| interface.contains(*entity));
    if pointer.is_on_interface {
        return;
    }
    pointer.enemy = pointer.pointed_hostile;
    pointer.character = within(targets.nearest_other(mouse, view), TOLERANCE);
    pointer.sack = targets.sack(mouse);
    pointer.pile = targets.pile(mouse);
    let chest: &Frame = &frames::CHEST[0][0];
    pointer.is_on_chest = chest
        .bounds(snapped(map, map.arena.chest))
        .inflate(3.0)
        .contains(mouse);
    pointer.fixture = targets.fixture(mouse);
    pointer.is_on_vault = targets.is_on_vault(mouse);
    pointer.crafter = targets.crafter(mouse);
    // Who stands before the animal is clicked first.
    pointer.is_on_animal = pointer.character.is_none() && targets.animal.is_under(mouse);
    pointer.harvest = targets.harvest(mouse);
    pointer.siege = targets.siege(mouse);
    if let Some((person, is_on_skull)) = targets.fallen(mouse) {
        pointer.finishable = Some(person);
        pointer.is_on_skull = is_on_skull;
    }
}

type SpellOwner<'w, 's> = Single<
    'w,
    's,
    (
        (Entity, &'static Position),
        &'static Inventory,
        &'static Cooldowns,
        &'static Mana,
        &'static Statuses,
        Option<&'static Shove>,
        Has<Dead>,
        Has<Shielded>,
        Has<Team>,
        Has<Riding>,
        Has<InCombat>,
    ),
    With<LocalPlayer>,
>;

fn use_spells(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    player: SpellOwner,
    pointer: Res<Pointer>,
    targets: Targets,
    world_map: Res<WorldMap>,
    (mut selection, mut tracked): (ResMut<Selection>, ResMut<Tracked>),
    (mut aiming, mut anchor): (ResMut<Aiming>, ResMut<Anchor>),
    mut commands: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
) {
    let (
        (me, my_place),
        inventory,
        cooldowns,
        mana,
        statuses,
        shove,
        is_dead,
        is_shielded,
        is_in_battle,
        is_riding,
        is_fighting,
    ) = *player;
    if is_dead || keys.just_pressed(KeyCode::Escape) {
        aiming.0 = None;
        return;
    }
    let is_asked = |action| keys.just_pressed(settings.keys.of(action));
    if is_asked(Action::Stop) {
        aiming.0 = None;
        commands.write(PlayerCommand::Stop);
    }
    if world_map.is_open {
        // The map covers what one would be aiming at.
        aiming.0 = None;
        return;
    }
    if is_asked(Action::Attack) {
        let selected = selection.0.filter(|&unit| {
            let Ok((other, kind, .., is_shielded)) = targets.characters.get(unit) else {
                return false;
            };
            let me = targets.player.single();
            !is_safe(kind, is_shielded)
                && me.is_ok_and(|me| side_of(me.into(), other.into()) == Side::Hostile)
        });
        if let Some(enemy) = selected.or(pointer.nearest_enemy) {
            aiming.0 = None;
            selection.0 = Some(enemy);
            tracked.is_target = false;
            commands.write(PlayerCommand::Attack(enemy));
        } else {
            notices.write(Notice("Nessun nemico da attaccare"));
        }
    }
    let is_for_me = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let rune = inventory.weapon_rune(is_riding);
    if is_asked(Action::Food) {
        match inventory.equipped(Worn::Food) {
            None => {
                notices.write(Notice("Nessun cibo nello slot"));
            }
            Some(_) if is_fighting => {
                notices.write(Notice("Non puoi mangiare in combattimento"));
            }
            Some(food) => {
                commands.write(PlayerCommand::Consume {
                    place: Place::Equipped(Worn::Food),
                    item: food.id,
                });
            }
        }
    }
    // The potion that only gives something is drunk without a spell.
    if is_asked(Action::Potion) {
        match inventory.equipped(Worn::Potion) {
            None => {
                notices.write(Notice("Nessuna pozione nello slot"));
            }
            Some(potion) if potion.id.def().gives.is_some() => {
                commands.write(PlayerCommand::Consume {
                    place: Place::Equipped(Worn::Potion),
                    item: potion.id,
                });
            }
            Some(_) => {}
        }
    }
    let spell_keys = SpellKey::ALL
        .map(|key| (Action::Spell(key), inventory.spell(key, is_riding)))
        .into_iter()
        .chain([(Action::Potion, inventory.potion_spell(is_riding))]);
    for (action, spell) in spell_keys {
        let code = settings.keys.of(action);
        if keys.just_pressed(code) {
            let Some(spell) = spell else {
                // An empty potion slot was already told above.
                if action != Action::Potion {
                    notices.write(Notice(if is_riding {
                        "Smonta per usare le tue spell"
                    } else {
                        "Nessun oggetto per questa spell"
                    }));
                } else if is_riding
                    && inventory
                        .equipped(Worn::Potion)
                        .is_some_and(|potion| potion.id.def().gives.is_none())
                {
                    notices.write(Notice("Smonta per usare la pozione"));
                }
                continue;
            };
            let def = spell.runic_def(rune);
            let on_me = is_for_me.then(|| aim_at_oneself(def, me, my_place.0));
            if let Some(Err(notice)) = on_me {
                notices.write(notice);
                continue;
            }
            let targeting = def.targeting;
            let two_points = targeting == Targeting::TwoPoints;
            // Aimed with two points, casting at once takes a second press.
            // What lasts while the key is down starts as it goes down.
            let starts_now = on_me.is_some()
                || def.held
                || targeting == Targeting::Caster
                || settings.cast_mode == CastMode::Click
                    && (!two_points || aiming.0 == Some(spell) && anchor.0.is_some());
            let mut ready = cast::check(spell, rune, cooldowns, Some(mana), statuses, shove);
            if ready == Err(Refusal::Cooldown) && cooldowns.remaining(spell) <= CAST_BUFFER {
                // Ignore only the cooldown, not the mana check that follows it.
                let ready_keys = Cooldowns::default();
                ready = cast::check(spell, rune, &ready_keys, Some(mana), statuses, shove);
            }
            // What is on can be switched off anywhere.
            if is_shielded && is_in_battle && !cooldowns.is_on(spell) {
                notices.write(Notice("Esci dalla base per lanciare le spell"));
            } else if let Err(reason) = ready {
                notices.write(Notice(reason.text()));
            } else if starts_now {
                aiming.0 = None;
                let aim = on_me.unwrap_or_else(|| anchored(def, pointer.aim(def), anchor.0));
                cast(spell, aim, &mut commands, &mut notices);
            } else {
                aiming.0 = Some(spell);
                // With confirmation the first point is the first click.
                anchor.0 = pointer
                    .ground
                    .filter(|_| two_points && settings.cast_mode != CastMode::Confirm);
            }
        }
        // Both can happen in the same frame, when the key is only tapped.
        if keys.just_released(code)
            && settings.cast_mode == CastMode::Release
            && let Some(spell) = spell
            && aiming.0 == Some(spell)
        {
            aiming.0 = None;
            let def = spell.runic_def(rune);
            let aim = anchored(def, pointer.aim(def), anchor.0);
            cast(spell, aim, &mut commands, &mut notices);
        }
        if keys.just_released(code)
            && let Some(spell) = spell
            && spell.def().held
        {
            commands.write(PlayerCommand::ReleaseSpell { spell });
        }
    }
    // The equipment, or the saddle, can change while a spell is being aimed.
    if aiming
        .0
        .is_some_and(|spell| !inventory.knows(spell, is_riding))
    {
        aiming.0 = None;
    }
}

type MountOwner<'w, 's> = Single<
    'w,
    's,
    (
        &'static Inventory,
        &'static Statuses,
        Has<Riding>,
        Has<Calling>,
        Has<InCombat>,
        Has<Casting>,
        Has<Channeling>,
        &'static Position,
    ),
    (With<LocalPlayer>, Without<Dead>),
>;

/// Why the animal cannot come now. The rules decide what happens: here they only
/// find an explanation.
fn why_on_foot(owner: &MountOwner) -> Option<Notice> {
    let (inventory, statuses, _, _, is_fighting, is_casting, is_channeling, at) = **owner;
    if Slot::at(at.0).is_some() {
        Some(Notice("Nei dungeon si va a piedi"))
    } else if inventory.mount().is_none() {
        Some(Notice("Nessuna cavalcatura equipaggiata"))
    } else if is_fighting {
        Some(Notice("Non puoi salire in combattimento"))
    } else if statuses.is_stunned() {
        Some(Notice("Sei stordito"))
    } else if is_casting || is_channeling {
        Some(Notice("Stai lanciando una spell"))
    } else {
        None
    }
}

fn use_mount(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    player: MountOwner,
    mut aiming: ResMut<Aiming>,
    mut commands: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
) {
    if !keys.just_pressed(settings.keys.of(Action::Mount)) {
        return;
    }
    let (_, _, is_riding, is_calling, ..) = *player;
    if !is_riding
        && !is_calling
        && let Some(problem) = why_on_foot(&player)
    {
        notices.write(problem);
        return;
    }
    aiming.0 = None;
    commands.write(PlayerCommand::Mount);
}

pub fn cast(
    spell: SpellId,
    aim: Result<Aim, Notice>,
    commands: &mut MessageWriter<PlayerCommand>,
    notices: &mut MessageWriter<Notice>,
) {
    match aim {
        Ok(aim) => {
            commands.write(PlayerCommand::Cast { spell, aim });
        }
        Err(notice) => {
            notices.write(notice);
        }
    }
}

/// Notches of the wheel in this frame. Up is closer, down is farther.
pub fn notches(scroll: &AccumulatedMouseScroll) -> f32 {
    let turned = scroll.delta.y;
    if turned == 0.0 {
        return 0.0;
    }
    match scroll.unit {
        // A slow notch is worth only a tenth of a line on macOS, a fast one many.
        MouseScrollUnit::Line if cfg!(target_os = "macos") => turned.signum(),
        MouseScrollUnit::Line => turned.clamp(-1.0, 1.0),
        MouseScrollUnit::Pixel => turned / SWIPE,
    }
}

fn use_wheel(
    scroll: Res<AccumulatedMouseScroll>,
    pointer: Res<Pointer>,
    mut closeness: ResMut<Closeness>,
) {
    let turned = notches(&scroll);
    if turned != 0.0 && !pointer.is_on_interface {
        closeness.add(turned);
    }
}

#[derive(Default)]
struct Held {
    since: f32,
    first_click: Option<(Entity, f64)>,
    /// The button went down to walk, not to cancel a spell or on something.
    is_walking: bool,
}

/// What a click on a portal or on a chest asks for, or why it asks nothing.
fn use_fixture(
    entity: Entity,
    fixtures: &Query<(&Fixture, Option<&DungeonChest>)>,
    is_fighting: bool,
) -> Result<PlayerCommand, Notice> {
    let Ok((fixture, chest)) = fixtures.get(entity) else {
        return Ok(PlayerCommand::Use(entity));
    };
    let is_locked = chest.is_some_and(|chest| !chest.0.is_unlocked);
    let problem = match fixture {
        Fixture::Passage {
            way: Way::Shortcut,
            is_open: false,
            ..
        } => "Nessuno è ancora arrivato a un altro piano",
        Fixture::Passage { is_open: false, .. } => {
            "Prima vanno sconfitti tutti i nemici di questo piano"
        }
        Fixture::Passage { .. } if is_fighting => "Non puoi cambiare piano in combattimento",
        _ if fixture.is_passage() && is_fighting => {
            "Non puoi attraversare un portale in combattimento"
        }
        Fixture::SmallChest if is_locked => "La cassa si apre senza nemici vicini",
        _ if is_locked => "La cassa si apre solo quando cade il boss",
        _ => return Ok(PlayerCommand::Use(entity)),
    };
    Err(Notice(problem))
}

/// What a left click on a tree or on a rock asks for, or why it asks nothing.
fn gather(harvest: Harvest, map: &Map, inventory: &Inventory) -> Result<PlayerCommand, Notice> {
    match harvest {
        Harvest::Giant => Err(Notice("Questo albero è troppo grande")),
        Harvest::Nothing => Err(Notice("Non è rimasto niente")),
        Harvest::Vein(at) => match missing_tool(map, inventory, at) {
            Some(notice) => Err(notice),
            None if is_too_full(map, inventory, at) => Err(FULL_BAG),
            None => Ok(PlayerCommand::Gather(at)),
        },
    }
}

fn use_mouse(
    time: Res<Time>,
    real: Res<Time<Real>>,
    settings: Res<Settings>,
    buttons: Res<ButtonInput<MouseButton>>,
    map: Res<Map>,
    pointer: Res<Pointer>,
    (chest, fixtures): (Res<Chest>, Query<(&Fixture, Option<&DungeonChest>)>),
    player: Single<
        (
            &Inventory,
            Has<Dead>,
            Has<AtChest>,
            Has<InCombat>,
            Has<Riding>,
        ),
        With<LocalPlayer>,
    >,
    owner: Option<MountOwner>,
    (mut aiming, mut anchor, mut building): (ResMut<Aiming>, ResMut<Anchor>, ResMut<Building>),
    (mut selection, mut tracked): (ResMut<Selection>, ResMut<Tracked>),
    mut held: Local<Held>,
    mut commands: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
    mut clicks: MessageWriter<Clicked>,
) {
    let (inventory, is_dead, is_at_chest, is_fighting, is_riding) = *player;
    if is_dead || !buttons.pressed(MouseButton::Right) {
        held.is_walking = false;
    }
    if is_dead {
        return;
    }
    let Some(ground) = pointer.ground else {
        return;
    };
    let is_blocked = pointer.is_on_interface;
    let left = buttons.just_pressed(MouseButton::Left) && !is_blocked;
    let right = buttons.just_pressed(MouseButton::Right) && !is_blocked;
    let previous = if buttons.just_pressed(MouseButton::Left) || right {
        held.first_click.take()
    } else {
        None
    };

    if let Some(spell) = aiming.0 {
        if right {
            aiming.0 = None;
            return;
        }
        if left {
            let def = spell.runic_def(inventory.weapon_rune(is_riding));
            if def.targeting == Targeting::TwoPoints && anchor.0.is_none() {
                anchor.0 = Some(ground);
                return;
            }
            let aim = anchored(def, pointer.aim(def), anchor.0);
            if aim.is_ok() {
                aiming.0 = None;
            }
            cast(spell, aim, &mut commands, &mut notices);
            return;
        }
    } else if left || right {
        // Any other click forgets what was about to be built.
        let pending = building.0.take();
        // The skull is small and only shows over who lies there: it comes first.
        if let Some(person) = pointer.finishable.filter(|_| pointer.is_on_skull) {
            held.is_walking = false;
            commands.write(PlayerCommand::Finish(person));
        } else if let Some(sack) = pointer.sack.filter(|_| pointer.enemy.is_none()) {
            commands.write(PlayerCommand::OpenSack(sack));
        } else if pointer.is_on_chest {
            if chest.is_unlocked || is_at_chest {
                commands.write(PlayerCommand::OpenChest);
            } else {
                notices.write(Notice("La cassa si apre solo quando il drago è sconfitto"));
            }
        } else if let Some(fixture) = pointer.fixture.filter(|_| pointer.enemy.is_none()) {
            match use_fixture(fixture, &fixtures, is_fighting) {
                Ok(order) => {
                    commands.write(order);
                }
                Err(notice) => {
                    notices.write(notice);
                }
            }
        } else if pointer.is_on_vault && pointer.enemy.is_none() {
            commands.write(PlayerCommand::OpenVault);
        } else if let Some(npc) = pointer.crafter.filter(|_| pointer.enemy.is_none()) {
            commands.write(PlayerCommand::Talk(npc));
        } else if let Some(owner) = owner.filter(|_| left && pointer.is_on_animal) {
            let (_, _, _, is_calling, ..) = *owner;
            // One more click must not send back an animal on its way.
            if !is_calling {
                match why_on_foot(&owner) {
                    Some(problem) => {
                        notices.write(problem);
                    }
                    None => {
                        commands.write(PlayerCommand::Mount);
                    }
                }
            }
        } else if let Some(spot) = pointer.siege.filter(|spot| {
            pointer.enemy.is_none() && pointer.character.is_none() && spot.takes(left)
        }) {
            held.is_walking = false;
            match (spot.deed, spot.target) {
                (Err(reason), _) => {
                    notices.write(Notice(reason));
                }
                (Ok(Deed::Build(_)), StructureRef::Piece(slot)) => {
                    // The second click on the same slot confirms.
                    if pending == Some(slot) {
                        commands.write(PlayerCommand::Build(slot));
                    } else {
                        building.0 = Some(slot);
                    }
                }
                (Ok(Deed::Strike), target) => {
                    commands.write(PlayerCommand::Strike(target));
                }
                (Ok(Deed::Pass), StructureRef::Piece(slot)) => {
                    commands.write(PlayerCommand::PassGate(slot));
                }
                (Ok(Deed::Claim), _) => {
                    commands.write(PlayerCommand::Claim);
                }
                _ => {}
            }
        } else if left {
            // On the empty ground nobody is selected any more.
            selection.0 = pointer.character;
            tracked.is_target = false;
            if let Some(enemy) = pointer
                .enemy
                .filter(|unit| Some(*unit) == pointer.character)
            {
                let now = real.elapsed_secs_f64();
                let double =
                    previous.is_some_and(|(first, at)| first == enemy && now - at <= DOUBLE_CLICK);
                if settings.attacks_on_first_click || double {
                    held.is_walking = false;
                    commands.write(PlayerCommand::Attack(enemy));
                } else {
                    held.first_click = Some((enemy, now));
                }
            } else if pointer.character.is_none()
                && let Some(harvest) = pointer.harvest
            {
                // Only this button: in a thick wood the other one, which walks,
                // falls on a tree almost every time.
                match gather(harvest, &map, inventory) {
                    Ok(order) => {
                        commands.write(order);
                    }
                    Err(notice) => {
                        notices.write(notice);
                    }
                }
            }
        } else if let Some(enemy) = pointer.enemy {
            selection.0 = Some(enemy);
            tracked.is_target = false;
            commands.write(PlayerCommand::Attack(enemy));
        } else {
            held.is_walking = true;
            held.since = 0.0;
            clicks.write(Clicked(ground));
            commands.write(PlayerCommand::MoveTo(ground));
        }
        return;
    }

    // Goes on while a spell is being aimed, so that the character never freezes.
    if held.is_walking {
        held.since += time.delta_secs();
        if held.since >= REPEAT {
            held.since = 0.0;
            commands.write(PlayerCommand::KeepMoving(ground));
        }
    }
}
