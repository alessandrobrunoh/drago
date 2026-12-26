//! Keeps the pieces equal to the state of the game.

use bevy::prelude::*;

use super::{
    CallBar, CallFill, CallText, Chip, DeathScreen, DeathTime, DragonBar, DragonReturn, FightText,
    HealthFill, HealthText, MountHint, MountIcon, MountShade, MountSlot, MountTime, NOTICE_TIME,
    NoticeText, Owner, SpellIcon, SpellShade, SpellSlot, SpellTime, ZoneHint, ZoneName,
};
use crate::{
    actors::{
        Position,
        dragon::{Dragon, DragonPhase, DragonState},
        player::Respawning,
    },
    combat::{
        cast::Cooldowns,
        damage::{Dead, Health, Shielded},
        fight::InCombat,
        mana::Mana,
        status::Statuses,
    },
    config::{COMBAT_TIME, DRAGON_RESPAWN},
    input::{Aiming, Notice},
    items::inventory::{Inventory, SpellKey},
    mounts::{Calling, Riding},
    online::LocalPlayer,
    render::atlas::{item_icon, spell_icon},
    ui::{BUFF, DEBUFF, EDGE, GOLD, ICON, set_text, shown},
    world::{grid::Map, island::is_in_the_sky},
};

/// Tint of the spells that cost more than the mana left.
const NO_MANA: Color = Color::srgb(0.3, 0.4, 0.85);

pub(super) fn update_health(
    player: Single<&Health, With<LocalPlayer>>,
    dragon: Query<&Health, With<Dragon>>,
    mut fills: Query<(&HealthFill, &mut Node)>,
    mut text: Single<&mut Text, With<HealthText>>,
) {
    for (fill, mut node) in &mut fills {
        let health = match fill.0 {
            Owner::Player => Some(*player),
            Owner::Dragon => dragon.iter().next(),
        };
        let width = percent(health.map_or(0.0, Health::fraction) * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
    set_text(
        &mut text,
        format!("{:.0} / {:.0}", player.current.ceil(), player.max),
    );
}

pub(super) fn update_fight(
    player: Single<Has<InCombat>, With<LocalPlayer>>,
    mut text: Single<&mut Visibility, With<FightText>>,
) {
    text.set_if_neq(shown(*player));
}

pub(super) fn update_statuses(
    player: Single<&Statuses, With<LocalPlayer>>,
    dragon: Query<&Statuses, With<Dragon>>,
    mut chips: Query<(&Chip, &mut Text, &mut TextColor, &mut Node)>,
) {
    for (chip, mut text, mut color, mut node) in &mut chips {
        let statuses = match chip.owner {
            Owner::Player => Some(*player),
            Owner::Dragon => dragon.iter().next(),
        };
        let status = statuses.and_then(|statuses| statuses.iter().nth(chip.index));
        // Empty places would push the others off center.
        let display = if status.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        if let Some(status) = status {
            let left = status.remaining.ceil();
            set_text(&mut text, format!("{} {left:.0}", status.def.name));
            let wanted = if status.def.is_debuff { DEBUFF } else { BUFF };
            color.set_if_neq(TextColor(wanted));
        }
    }
}

pub(super) fn update_spells(
    aiming: Res<Aiming>,
    player: Single<(&Inventory, &Cooldowns, &Mana, Has<Riding>), With<LocalPlayer>>,
    mut slots: Query<(&SpellSlot, &mut Node, &mut BorderColor), Without<SpellShade>>,
    mut icons: Query<(&SpellIcon, &mut ImageNode, &mut Visibility)>,
    mut shades: Query<(&SpellShade, &mut Node)>,
    mut times: Query<(&SpellTime, &mut Text)>,
) {
    let (inventory, cooldowns, mana, is_riding) = *player;
    for (slot, mut node, mut border) in &mut slots {
        let spell = inventory.spell(slot.0, is_riding);
        // In the saddle only the spells of the animal are left.
        set_display(&mut node, spell.is_some() || !is_riding);
        let is_aimed = spell.is_some() && spell == aiming.0;
        border.set_if_neq(BorderColor::all(if is_aimed { GOLD } else { EDGE }));
    }
    for (icon, mut image, mut visibility) in &mut icons {
        let spell = inventory.spell(icon.0, is_riding);
        visibility.set_if_neq(shown(spell.is_some()));
        let rect = spell.map(|spell| spell_icon(spell).rect());
        if rect.is_some() && image.rect != rect {
            image.rect = rect;
        }
        let color = if spell.is_some_and(|spell| !mana.affords(spell)) {
            NO_MANA
        } else {
            Color::WHITE
        };
        if image.color != color {
            image.color = color;
        }
    }
    let left = |key: SpellKey| {
        let spell = inventory.spell(key, is_riding);
        spell.map_or((0.0, 0.0), |spell| {
            let seconds = cooldowns.remaining(spell);
            (seconds, seconds / spell.def().cooldown)
        })
    };
    for (shade, mut node) in &mut shades {
        let height = px((left(shade.0).1 * ICON).ceil());
        if node.height != height {
            node.height = height;
        }
    }
    for (time, mut text) in &mut times {
        set_text(&mut text, countdown(left(time.0).0));
    }
}

/// Seconds left before something can be used again.
fn countdown(seconds: f32) -> String {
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
    mut shade: Single<&mut Node, (With<MountShade>, Without<MountSlot>)>,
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
    let height = px((left / COMBAT_TIME * ICON).ceil());
    if shade.height != height {
        shade.height = height;
    }
    set_text(&mut time, countdown(left));
    hint.set_if_neq(shown(riding.is_some()));
}

pub(super) fn update_call(
    player: Single<Option<&Calling>, With<LocalPlayer>>,
    mut bar: Single<&mut Node, With<CallBar>>,
    mut fill: Single<&mut Node, (With<CallFill>, Without<CallBar>)>,
    mut text: Single<&mut Text, With<CallText>>,
) {
    set_display(&mut bar, player.is_some());
    if let Some(calling) = *player {
        fill.width = percent(calling.progress() * 100.0);
        let name = calling.animal.def().name;
        set_text(&mut text, format!("{name} in arrivo"));
    }
}

pub(super) fn update_dragon(
    state: Res<DragonState>,
    fighting: Query<(), (With<Dragon>, Without<Shielded>, Without<Dead>)>,
    player: Single<&Position, With<LocalPlayer>>,
    mut bar: Single<&mut Visibility, With<DragonBar>>,
    mut text: Single<&mut Text, With<DragonReturn>>,
) {
    // The points of the battle are shown in the same place.
    let is_above = is_in_the_sky(player.0);
    bar.set_if_neq(shown(!fighting.is_empty() && !is_above));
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

pub(super) fn update_zone(
    map: Res<Map>,
    player: Single<&Position, With<LocalPlayer>>,
    mut text: Single<&mut Text, With<ZoneName>>,
    mut hint: Single<&mut Node, With<ZoneHint>>,
) {
    let is_arrived = map.arena.contains(player.0);
    let is_above = is_in_the_sky(player.0);
    let display = if is_arrived || is_above {
        Display::None
    } else {
        Display::Flex
    };
    if hint.display != display {
        hint.display = display;
    }
    let name = if is_arrived {
        "Tana di Vharok"
    } else if is_above {
        "Isola dei Venti"
    } else {
        map.tile_at(player.0).map_or("", |tile| tile.zone().name())
    };
    set_text(&mut text, name.to_owned());
}

pub(super) fn update_notice(
    time: Res<Time>,
    mut notices: MessageReader<Notice>,
    notice: Single<(&mut NoticeText, &mut Text)>,
) {
    let (mut notice, mut text) = notice.into_inner();
    if let Some(Notice(value)) = notices.read().last() {
        notice.0 = NOTICE_TIME;
        set_text(&mut text, (*value).to_owned());
    } else if notice.0 > 0.0 {
        notice.0 -= time.delta_secs();
        if notice.0 <= 0.0 {
            set_text(&mut text, String::new());
        }
    }
}

pub(super) fn update_death(
    player: Single<Option<&Respawning>, With<LocalPlayer>>,
    mut screen: Single<&mut Visibility, With<DeathScreen>>,
    mut text: Single<&mut Text, With<DeathTime>>,
) {
    screen.set_if_neq(shown(player.is_some()));
    if let Some(waiting) = *player {
        let left = waiting.0.max(0.0).ceil();
        set_text(&mut text, format!("Ti risvegli tra {left:.0}"));
    }
}
