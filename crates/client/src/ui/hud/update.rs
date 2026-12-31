//! Keeps the pieces equal to the state of the game.

use bevy::prelude::*;

use super::{
    BagText, CallBar, CallFill, CallText, DangerBand, DragonBar, DragonName, DragonReturn,
    FightText, HealthFill, HealthNotches, HealthText, MountHint, MountIcon, MountShade, MountSlot,
    MountTime, NEWS_TIME, NOTICE_TIME, NoticeText, RING, SpellBlock, SpellCasts, SpellFlash,
    SpellGlow, SpellIcon, SpellRune, SpellShade, SpellSlot, SpellTime, SpellWindow, ZoneHint,
    ZoneName,
};
use crate::{
    actors::{
        ActorKind, Position,
        dragon::{Dragon, DragonPhase, DragonState},
    },
    combat::{
        cast::{self, Cooldowns, Refusal},
        damage::{Dead, Health, Shielded},
        fight::InCombat,
        mana::Mana,
        shove::Shove,
        status::{Statuses, id_of},
    },
    config::{BAG_SLOTS, COMBAT_TIME, DRAGON_RESPAWN},
    dungeons::{Boss, Closing, Dungeon, Slot, Storey, Using},
    input::{Aiming, Notice},
    items::inventory::{Inventory, Place, SpellKey},
    mounts::{Calling, Riding},
    online::LocalPlayer,
    render::{
        atlas::{item_icon, rune_color, rune_icon, spell_icon, status_icon},
        dungeons::Unseen,
    },
    ui::{
        GOLD, MUTED, RED,
        dungeon::floor_text,
        runic::rune_on,
        set_text, shown,
        statuses::{Subject, Subjects},
        style::{Notches, set_arc, set_clock, set_notches},
    },
    world::{grid::Map, island::is_in_the_sky},
};

/// Tint of the spells that cost more than the mana left.
const NO_MANA: Color = Color::srgb_u8(78, 146, 255);
const BLOCKED: Color = Color::srgb_u8(92, 82, 86);
/// Part of the health under which the screen turns red.
const DANGER: f32 = 0.3;
const FLASH_TIME: f32 = 0.3;
/// Thickness of the lines on a bar, as a part of its width.
const NOTCH: f32 = 0.006;

pub(super) fn update_health(
    player: Single<&Health, With<LocalPlayer>>,
    subjects: Subjects,
    health: Query<&Health>,
    mut fills: Query<(&HealthFill, &mut Node)>,
    mut lines: Query<(&HealthNotches, &mut Notches, &mut BackgroundGradient)>,
    mut text: Single<&mut Text, With<HealthText>>,
) {
    for (fill, mut node) in &mut fills {
        let health = subjects.entity(fill.0).and_then(|id| health.get(id).ok());
        let width = percent(health.map_or(0.0, Health::fraction) * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
    for (owner, mut lines, mut gradient) in &mut lines {
        let health = subjects.entity(owner.0).and_then(|id| health.get(id).ok());
        if let Some(health) = health {
            set_notches(&mut lines, &mut gradient, health.max, NOTCH);
        }
    }
    set_text(
        &mut text,
        format!("{:.0} / {:.0}", player.current.ceil(), player.max),
    );
}

/// Red around the screen of who has little health left, more and more.
pub(super) fn update_danger(
    player: Single<(&Health, Has<Dead>), With<LocalPlayer>>,
    mut bands: Query<(&mut Visibility, &mut BorderColor), With<DangerBand>>,
) {
    let (health, is_dead) = *player;
    let strength = 1.0 - health.fraction() / DANGER;
    let is_shown = !is_dead && strength > 0.0;
    for (mut visibility, mut color) in &mut bands {
        visibility.set_if_neq(shown(is_shown));
        if is_shown {
            let alpha = 0.1 + 0.18 * strength;
            color.set_if_neq(BorderColor::all(RED.with_alpha(alpha)));
        }
    }
}

pub(super) fn update_fight(
    player: Single<Option<&InCombat>, With<LocalPlayer>>,
    text: Single<(&mut Visibility, &mut Text), With<FightText>>,
) {
    let (mut visibility, mut text) = text.into_inner();
    visibility.set_if_neq(shown(player.is_some()));
    if let Some(combat) = *player {
        let left = combat.remaining().ceil();
        set_text(&mut text, format!("In combattimento: {left:.0}"));
    }
}

type Waiting = (
    &'static Inventory,
    &'static Cooldowns,
    Has<Riding>,
    Has<Dead>,
);

pub(super) fn flash_ready(
    time: Res<Time>,
    player: Single<Waiting, With<LocalPlayer>>,
    mut flashes: Query<(&mut SpellFlash, &mut BackgroundColor)>,
) {
    let (inventory, cooldowns, is_riding, is_dead) = *player;
    for (mut flash, mut color) in &mut flashes {
        // Who wakes up finds everything ready: that is no news.
        let now = inventory
            .spell(flash.key, is_riding)
            .filter(|_| !is_dead)
            .map(|spell| (spell, !cooldowns.is_ready(spell)));
        let is_news =
            now.is_some_and(|(spell, is_waiting)| !is_waiting && flash.last == Some((spell, true)));
        flash.last = now;
        flash.left = if is_news {
            FLASH_TIME
        } else {
            (flash.left - time.delta_secs()).max(0.0)
        };
        let alpha = 0.75 * flash.left / FLASH_TIME;
        color.set_if_neq(BackgroundColor(Color::WHITE.with_alpha(alpha)));
    }
}

type SpellOwner = (
    &'static Inventory,
    &'static Cooldowns,
    &'static Mana,
    &'static Statuses,
    Option<&'static Shove>,
    Has<Riding>,
);

pub(super) fn update_spells(
    aiming: Res<Aiming>,
    player: Single<SpellOwner, With<LocalPlayer>>,
    mut slots: Query<(&SpellSlot, &mut Node, &mut BorderColor)>,
    mut icons: Query<(&SpellIcon, &mut ImageNode, &mut Visibility), Without<SpellBlock>>,
    mut blocks: Query<(&SpellBlock, &mut ImageNode, &mut Visibility)>,
    mut shades: Query<(&SpellShade, &mut BackgroundGradient)>,
    mut times: Query<(&SpellTime, &mut Text)>,
) {
    let (inventory, cooldowns, mana, statuses, shove, is_riding) = *player;
    let rune = inventory.weapon_rune(is_riding);
    let blocked = SpellKey::ALL.map(|key| {
        let spell = inventory.spell(key, is_riding)?;
        let refusal = cast::check(spell, rune, cooldowns, Some(mana), statuses, shove).err()?;
        let status = statuses.iter().find(|status| match refusal {
            Refusal::Stunned => status.def.stun,
            Refusal::Silenced => status.def.silence,
            Refusal::Rooted => status.def.root,
            Refusal::Frozen => status.def.untouchable,
            _ => false,
        })?;
        id_of(status.def)
    });
    for (slot, mut node, mut border) in &mut slots {
        let spell = inventory.spell(slot.0, is_riding);
        // In the saddle only the spells of the animal are left.
        set_display(&mut node, spell.is_some() || !is_riding);
        let is_aimed = spell.is_some() && spell == aiming.0;
        let color = match spell.and_then(|spell| rune_on(spell, rune)) {
            _ if is_aimed => Color::WHITE,
            Some(rune) => rune_color(rune),
            None if spell.is_some() => RING,
            None => RING.with_alpha(0.35),
        };
        border.set_if_neq(BorderColor::all(color));
    }
    for (icon, mut image, mut visibility) in &mut icons {
        let spell = inventory.spell(icon.0, is_riding);
        visibility.set_if_neq(shown(spell.is_some()));
        let rect = spell.map(|spell| spell_icon(spell).rect());
        if rect.is_some() && image.rect != rect {
            image.rect = rect;
        }
        let color = if blocked[icon.0 as usize].is_some() {
            BLOCKED
        } else if spell.is_some_and(|spell| !mana.affords(spell.runic_def(rune))) {
            NO_MANA
        } else {
            Color::WHITE
        };
        if image.color != color {
            image.color = color;
        }
    }
    for (block, mut image, mut visibility) in &mut blocks {
        let reason = blocked[block.0 as usize];
        visibility.set_if_neq(shown(reason.is_some()));
        let rect = reason.map(|id| status_icon(id).rect());
        if image.rect != rect {
            image.rect = rect;
        }
    }
    let left = |key: SpellKey| {
        let spell = inventory.spell(key, is_riding);
        spell.map_or((0.0, 0.0), |spell| {
            (cooldowns.remaining(spell), cooldowns.share_left(spell))
        })
    };
    for (shade, mut slice) in &mut shades {
        set_clock(&mut slice, left(shade.0).1);
    }
    for (time, mut text) in &mut times {
        set_text(&mut text, countdown(left(time.0).0));
    }
}

type RunicOwner = (&'static Inventory, &'static Cooldowns, Has<Riding>);

/// What only the spells of the runic weapons have: a rune, a light that stays on
/// and a sequence to finish.
pub(super) fn update_runic_spells(
    time: Res<Time>,
    player: Single<RunicOwner, With<LocalPlayer>>,
    mut runes: Query<(&SpellRune, &mut ImageNode, &mut Visibility)>,
    mut glows: Query<
        (
            &SpellGlow,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Visibility,
        ),
        Without<SpellRune>,
    >,
    mut casts: Query<(&SpellCasts, &mut Text)>,
    mut windows: Query<(&SpellWindow, &mut BorderGradient)>,
) {
    let (inventory, cooldowns, is_riding) = *player;
    let rune = inventory.weapon_rune(is_riding);
    for (badge, mut image, mut visibility) in &mut runes {
        let spell = inventory.spell(badge.0, is_riding);
        let rune = spell.and_then(|spell| rune_on(spell, rune));
        visibility.set_if_neq(shown(rune.is_some()));
        let rect = rune.map(|rune| rune_icon(rune).rect());
        if rect.is_some() && image.rect != rect {
            image.rect = rect;
        }
    }
    for (glow, mut inside, mut border, mut visibility) in &mut glows {
        let is_on = inventory
            .spell(glow.0, is_riding)
            .is_some_and(|spell| cooldowns.is_on(spell));
        visibility.set_if_neq(shown(is_on));
        if is_on {
            // It breathes: a still light would look like a selected spell.
            let breath = 0.5 + 0.5 * (time.elapsed_secs() * 4.0).sin();
            let color = rune.map_or(Color::WHITE, rune_color).lighter(0.2);
            inside.set_if_neq(BackgroundColor(color.with_alpha(0.12 + 0.2 * breath)));
            border.set_if_neq(BorderColor::all(color.with_alpha(0.65 + 0.35 * breath)));
        }
    }
    let left = |key: SpellKey| {
        let spell = inventory.spell(key, is_riding)?;
        cooldowns.recast_left(spell)
    };
    // The same corner and arc tell how long a toggle still stays on.
    let toggled = |key: SpellKey| {
        let spell = inventory.spell(key, is_riding)?;
        cooldowns.toggle_left(spell)
    };
    for (count, mut text) in &mut casts {
        let value = match (left(count.0), toggled(count.0)) {
            (Some(left), _) => left.casts.to_string(),
            (None, Some(toggle)) => countdown(toggle.seconds),
            (None, None) => String::new(),
        };
        set_text(&mut text, value);
    }
    for (window, mut arc) in &mut windows {
        let share = match (left(window.0), toggled(window.0)) {
            (Some(left), _) => left.share,
            (None, Some(toggle)) => toggle.share,
            (None, None) => 0.0,
        };
        set_arc(&mut arc, GOLD, share);
    }
}

/// Seconds left before something can be used again.
pub(super) fn countdown(seconds: f32) -> String {
    match seconds {
        0.0 => String::new(),
        s if s < 1.0 => format!("{s:.1}").replace('.', ","),
        s => format!("{:.0}", s.ceil()),
    }
}

fn set_display(node: &mut Mut<Node>, is_shown: bool) {
    let display = if is_shown {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
}

type Rider = (
    &'static Inventory,
    Option<&'static Riding>,
    Option<&'static InCombat>,
);

/// The slot of the animal: in a fight it counts the seconds to wait on foot.
pub(super) fn update_mount(
    player: Single<Rider, With<LocalPlayer>>,
    mut slot: Single<&mut Node, With<MountSlot>>,
    mut icon: Single<&mut ImageNode, With<MountIcon>>,
    mut shade: Single<&mut BackgroundGradient, With<MountShade>>,
    mut time: Single<&mut Text, With<MountTime>>,
    mut hint: Single<&mut Visibility, With<MountHint>>,
) {
    let (inventory, riding, combat) = *player;
    let animal = riding.map(|riding| riding.animal).or(inventory.mount());
    set_display(&mut slot, animal.is_some());
    let rect = animal.map(|animal| item_icon(animal).rect());
    if rect.is_some() && icon.rect != rect {
        icon.rect = rect;
    }
    let left = combat
        .filter(|_| riding.is_none())
        .map_or(0.0, InCombat::remaining);
    set_clock(&mut shade, left / COMBAT_TIME);
    set_text(&mut time, countdown(left));
    hint.set_if_neq(shown(riding.is_some()));
}

pub(super) fn update_call(
    player: Single<(Option<&Calling>, Option<&Using>), With<LocalPlayer>>,
    mut bar: Single<&mut Node, With<CallBar>>,
    mut fill: Single<&mut Node, (With<CallFill>, Without<CallBar>)>,
    mut text: Single<&mut Text, With<CallText>>,
) {
    let (progress, value) = match *player {
        (Some(calling), _) => {
            let name = calling.animal.def().name;
            (calling.progress(), format!("{name} in arrivo"))
        }
        (_, Some(using)) => (using.progress(), "Resta fermo...".to_owned()),
        _ => {
            set_display(&mut bar, false);
            return;
        }
    };
    set_display(&mut bar, true);
    fill.width = percent(progress * 100.0);
    set_text(&mut text, value);
}

/// The dragon, or the boss of a dungeon, once it fights.
type Fighting = (
    Or<(With<Dragon>, With<Boss>)>,
    Without<Shielded>,
    Without<Dead>,
    Without<Unseen>,
);

pub(super) fn update_dragon(
    state: Res<DragonState>,
    fighting: Query<(), Fighting>,
    subjects: Subjects,
    kinds: Query<&ActorKind>,
    dungeons: Query<(&Dungeon, Option<&Closing>)>,
    player: Single<&Position, With<LocalPlayer>>,
    mut bar: Single<&mut Visibility, With<DragonBar>>,
    mut name: Single<&mut Text, With<DragonName>>,
    mut text: Single<&mut Text, (With<DragonReturn>, Without<DragonName>)>,
) {
    // The points of the battle are shown in the same place.
    let is_above = is_in_the_sky(player.0);
    let is_fighting = !fighting.is_empty();
    bar.set_if_neq(shown(is_fighting && !is_above));
    let boss = subjects.entity(Subject::Boss);
    if let Some(kind) = boss.and_then(|boss| kinds.get(boss).ok()) {
        set_text(&mut name, kind.def().name.to_owned());
    }
    if let Some(storey) = Storey::at(player.0) {
        let mut copies = dungeons.iter();
        let here = copies.find(|(dungeon, _)| dungeon.slot == storey.slot);
        let news = here
            .filter(|_| !is_fighting)
            .map_or_else(String::new, |(dungeon, closing)| {
                news_of(dungeon, storey, closing)
            });
        set_text(&mut text, news);
        return;
    }
    let value = match state.phase {
        DragonPhase::Alive | DragonPhase::Dying => String::new(),
        _ if is_above => String::new(),
        DragonPhase::Gone | DragonPhase::Warning => {
            let left = (DRAGON_RESPAWN - state.since_death).max(0.0).ceil();
            format!("La cassa è aperta. Il drago torna tra {left:.0} s")
        }
    };
    set_text(&mut text, value);
}

/// What is left to do on a floor of a dungeon, for who is there.
fn news_of(dungeon: &Dungeon, storey: Storey, closing: Option<&Closing>) -> String {
    match (closing, dungeon.left_on(storey.level)) {
        (Some(closing), _) => {
            let left = closing.0.max(0.0).ceil() as u32;
            format!("Il dungeon si chiude tra {}:{:02}", left / 60, left % 60)
        }
        (None, 0) if storey.is_last() => {
            let boss = storey.slot.dungeon().def().boss.def().name;
            format!("La strada è libera: {boss} ti aspetta")
        }
        (None, 0) => "Piano libero: la strada è aperta".to_owned(),
        (None, 1) => "Un solo nemico su questo piano".to_owned(),
        (None, left) => format!("Nemici rimasti su questo piano: {left}"),
    }
}

pub(super) fn update_bag(
    player: Single<&Inventory, With<LocalPlayer>>,
    text: Single<(&mut Text, &mut TextColor), With<BagText>>,
) {
    let is_in_bag = |(place, _): &(Place, _)| matches!(place, Place::Bag(_));
    let taken = player.items().filter(is_in_bag).count();
    let (mut text, mut color) = text.into_inner();
    set_text(&mut text, format!("Borsa {taken}/{BAG_SLOTS}"));
    let is_full = taken == BAG_SLOTS;
    color.set_if_neq(TextColor(if is_full { RED } else { MUTED }));
}

pub(super) fn update_zone(
    map: Res<Map>,
    player: Single<&Position, With<LocalPlayer>>,
    mut text: Single<&mut Text, With<ZoneName>>,
    hint: Single<(&mut Node, &mut Text), (With<ZoneHint>, Without<ZoneName>)>,
) {
    let (mut hint, mut hint_text) = hint.into_inner();
    let is_arrived = map.arena.contains(player.0);
    let is_above = is_in_the_sky(player.0);
    let is_safe = map.is_safe(player.0);
    let storey = Storey::at(player.0);
    let display = if is_arrived || is_above {
        Display::None
    } else {
        Display::Flex
    };
    if hint.display != display {
        hint.display = display;
    }
    let advice = match storey {
        Some(storey) => floor_text(storey),
        None if is_safe => "Zona sicura".to_owned(),
        None => "Segui il sentiero fino al drago".to_owned(),
    };
    set_text(&mut hint_text, advice);
    let name = if let Some(storey) = storey {
        storey.slot.dungeon().def().name
    } else if is_arrived {
        "Tana di Vharok"
    } else if is_above {
        "Isola dei Venti"
    } else if is_safe {
        "Città"
    } else {
        map.tile_at(player.0).map_or("", |tile| tile.zone().name())
    };
    set_text(&mut text, name.to_owned());
}

/// What the player reads when crossing the border of the city. It is not a
/// [`Notice`]: those come with the sound of a mistake.
fn news_of_the_border(map: &Map, at: Vec2, was_safe: &mut Option<bool>) -> Option<&'static str> {
    // Who goes to a battle, or into a dungeon, does not walk out of the city.
    if is_in_the_sky(at) || Slot::at(at).is_some() {
        return None;
    }
    let is_safe = map.is_safe(at);
    let before = was_safe.replace(is_safe)?;
    match (before, is_safe) {
        (false, true) => Some("Entri in città: qui nessuno può ferirti"),
        (true, false) => Some("Esci dalla città: ora puoi essere attaccato"),
        _ => None,
    }
}

pub(super) fn update_notice(
    time: Res<Time>,
    map: Res<Map>,
    player: Single<&Position, With<LocalPlayer>>,
    mut was_safe: Local<Option<bool>>,
    mut notices: MessageReader<Notice>,
    notice: Single<(&mut NoticeText, &mut Text)>,
) {
    let (mut notice, mut text) = notice.into_inner();
    let news = news_of_the_border(&map, player.0, &mut was_safe);
    if let Some(Notice(value)) = notices.read().last() {
        notice.0 = NOTICE_TIME;
        set_text(&mut text, (*value).to_owned());
    } else if let Some(news) = news {
        notice.0 = NEWS_TIME;
        set_text(&mut text, news.to_owned());
    } else if notice.0 > 0.0 {
        notice.0 -= time.delta_secs();
        if notice.0 <= 0.0 {
            set_text(&mut text, String::new());
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::combat::spells::SpellId;

    #[test]
    fn a_spell_flashes_only_when_its_wait_ends() {
        let mut world = World::new();
        world.init_resource::<Time>();
        let inventory = Inventory::default();
        let spell = inventory.spell(SpellKey::Q, false).expect("a weapon");
        let mut waiting = Cooldowns::default();
        waiting.start(spell, None);
        let player = world
            .spawn((LocalPlayer, inventory, Cooldowns::default()))
            .id();
        let flash = world
            .spawn((
                SpellFlash {
                    key: SpellKey::Q,
                    last: None,
                    left: 0.0,
                },
                BackgroundColor(Color::NONE),
            ))
            .id();
        let mut lights = |cooldowns: &Cooldowns, is_dead: bool| {
            world.entity_mut(player).insert(cooldowns.clone());
            if is_dead {
                world.entity_mut(player).insert(Dead);
            } else {
                world.entity_mut(player).remove::<Dead>();
            }
            world.run_system_once(flash_ready).unwrap();
            world.get::<SpellFlash>(flash).unwrap().left > 0.0
        };
        let ready = Cooldowns::default();
        assert!(!lights(&ready, false), "it was ready from the start");
        assert!(!lights(&waiting, false));
        // Waking up makes everything ready.
        assert!(!lights(&waiting, true));
        assert!(!lights(&ready, false));

        assert!(!lights(&waiting, false));
        assert!(lights(&ready, false));
        // The spell of another item is not the one that was waiting.
        world
            .get_mut::<SpellFlash>(flash)
            .map(|mut flash| {
                flash.left = 0.0;
                flash.last = Some((SpellId::Meteor, true));
            })
            .unwrap();
        world.run_system_once(flash_ready).unwrap();
        assert_eq!(world.get::<SpellFlash>(flash).unwrap().left, 0.0);
    }

    #[test]
    fn the_screen_is_red_only_for_who_is_about_to_fall() {
        let mut world = World::new();
        let player = world.spawn((LocalPlayer, Health::full(100.0))).id();
        let band = world
            .spawn((DangerBand, Visibility::Hidden, BorderColor::default()))
            .id();
        let mut strength = |health: f32| {
            world.get_mut::<Health>(player).unwrap().current = health;
            world.run_system_once(update_danger).unwrap();
            let is_shown = *world.get::<Visibility>(band).unwrap() != Visibility::Hidden;
            is_shown.then(|| world.get::<BorderColor>(band).unwrap().top.alpha())
        };
        assert_eq!(strength(31.0), None);
        let (some, little) = (strength(29.0).unwrap(), strength(5.0).unwrap());
        assert!(some < little);
        world.entity_mut(player).insert(Dead);
        world.run_system_once(update_danger).unwrap();
        assert_eq!(*world.get::<Visibility>(band).unwrap(), Visibility::Hidden);
    }
}
