//! The dialog that takes some pieces of a pile: they stay beside it, or go to
//! the other window.

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

use super::{InventoryWindow, hands::Hands, vault::off_button, view::icon_node};
use crate::{
    items::{
        catalog::ItemId,
        chest::{AtChest, Chest},
        inventory::{Inventory, Item, Place},
        sack::AtSack,
        tabs::OpenTab,
        vault::AtVault,
    },
    online::LocalPlayer,
    render::atlas::{Atlas, Sheet, item_icon},
    state::AppState,
    ui::{GOLD, GREEN, INK, SLOT, label, panel, style::heading, text_button},
};

/// The pile that is being split, if any.
#[derive(Resource, Default, Debug)]
pub struct Splitting(pub Option<Split>);

/// How many pieces were chosen so far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Split {
    pub place: Place,
    pub item: ItemId,
    pub amount: u8,
    /// Pieces of the pile.
    pub count: u8,
    /// The next digit is added to the number, and does not replace it.
    is_typing: bool,
}

impl Split {
    /// Half of the pile, to begin with.
    pub(super) fn new(place: Place, item: Item) -> Self {
        Self {
            place,
            item: item.id,
            amount: item.count / 2,
            count: item.count,
            is_typing: false,
        }
    }

    /// The most that can be chosen: all of it only if it can go elsewhere.
    fn most(&self, is_at_vault: bool) -> u8 {
        if is_at_vault {
            self.count
        } else {
            self.count.saturating_sub(1)
        }
    }

    fn choose(&mut self, amount: u8, is_at_vault: bool) {
        self.amount = amount.min(self.most(is_at_vault));
    }

    /// Whether some pieces would stay behind.
    fn can_divide(&self) -> bool {
        (1..self.count).contains(&self.amount)
    }
}

/// Covers the screen, so that clicks do not reach what is behind.
#[derive(Component)]
pub(super) struct Question;

/// Digits write the number, and Enter does what the first button does.
pub(super) fn write(mut keys: MessageReader<KeyboardInput>, mut hands: Hands) {
    let Some(mut split) = hands.splitting.0 else {
        keys.clear();
        return;
    };
    let is_at_vault = hands.is_at_vault();
    for key in keys.read().filter(|key| key.state.is_pressed()) {
        match key.logical_key {
            Key::Enter if !key.repeat => {
                // All of the pile cannot be divided, only moved.
                let across = is_at_vault && split.amount == split.count;
                if across || split.can_divide() {
                    hands.splitting.0 = Some(split);
                    hands.split(across);
                    return;
                }
            }
            Key::Backspace => {
                split.amount /= 10;
                split.is_typing = true;
            }
            _ => {
                let typed = key.text.as_deref().unwrap_or_default().chars();
                for digit in typed.filter_map(|letter| letter.to_digit(10)) {
                    let before = if split.is_typing { split.amount } else { 0 };
                    let number = u32::from(before) * 10 + digit;
                    split.choose(number.min(u32::from(u8::MAX)) as u8, is_at_vault);
                    split.is_typing = true;
                }
            }
        }
    }
    if hands.splitting.0 != Some(split) {
        hands.splitting.0 = Some(split);
    }
}

type Owner = (
    &'static Inventory,
    Has<AtVault>,
    Option<&'static OpenTab>,
    Has<AtChest>,
    Has<AtSack>,
);

/// Draws the dialog again when something changes, and closes it when the pile is
/// not there any more.
pub(super) fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    window: Res<InventoryWindow>,
    player: Single<Owner, With<LocalPlayer>>,
    mut splitting: ResMut<Splitting>,
    mut shown: Local<Option<(Split, bool)>>,
    drawn: Query<Entity, With<Question>>,
) {
    let (inventory, is_at_vault, open, is_at_chest, is_at_sack) = *player;
    let is_open = window.is_open || is_at_vault || is_at_chest || is_at_sack;
    let wanted = splitting.0.filter(|_| is_open).and_then(|mut split| {
        let item = match (split.place, open) {
            (Place::Tab(_), Some(open)) if is_at_vault => inventory.get_beside(split.place, open),
            (Place::Vault(_), _) if !is_at_vault => None,
            _ => inventory.get(split.place, &Chest::default()),
        }?;
        if item.id != split.item || item.count < 2 {
            return None;
        }
        split.count = item.count;
        split.choose(split.amount, is_at_vault);
        Some(split)
    });
    if splitting.0 != wanted {
        splitting.0 = wanted;
    }
    let wanted = wanted.map(|split| (split, is_at_vault));
    if *shown == wanted && (wanted.is_none() || !drawn.is_empty()) {
        return;
    }
    *shown = wanted;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if let Some((split, is_at_vault)) = wanted {
        spawn(&mut commands, &atlas, split, is_at_vault);
    }
}

fn spawn(commands: &mut Commands, atlas: &Atlas, split: Split, is_at_vault: bool) {
    let row = || {
        (
            Node {
                column_gap: px(12),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        )
    };
    commands
        .spawn((
            Question,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.5)),
            GlobalZIndex(15),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen
                .spawn(panel(Node {
                    width: px(400),
                    align_items: AlignItems::Center,
                    ..default()
                }))
                .with_children(|panel| {
                    panel.spawn(row()).with_children(|title| {
                        title.spawn((
                            icon_node(),
                            atlas.picture(Sheet::Effects, item_icon(split.item)),
                            Pickable::IGNORE,
                        ));
                        title.spawn(heading(atlas, split.item.def().name));
                    });
                    panel.spawn(row()).with_children(|number| {
                        text_button(number, atlas, "-", SLOT).observe(step(false, is_at_vault));
                        let text = format!("{} / {}", split.amount, split.count);
                        number.spawn(label(atlas, text, 30.0, GOLD));
                        text_button(number, atlas, "+", SLOT).observe(step(true, is_at_vault));
                    });
                    panel.spawn(row()).with_children(|shortcuts| {
                        let half = split.count / 2;
                        text_button(shortcuts, atlas, "Metà", SLOT).observe(set(half, is_at_vault));
                        let most = split.most(is_at_vault);
                        text_button(shortcuts, atlas, "Massimo", SLOT)
                            .observe(set(most, is_at_vault));
                    });
                    panel.spawn(row()).with_children(|answers| {
                        if split.can_divide() {
                            text_button(answers, atlas, "Dividi", GREEN.darker(0.08))
                                .observe(confirm(false));
                        } else {
                            off_button(answers, atlas, "Dividi");
                        }
                        if is_at_vault {
                            if split.amount > 0 {
                                text_button(answers, atlas, "Sposta", GREEN.darker(0.08))
                                    .observe(confirm(true));
                            } else {
                                off_button(answers, atlas, "Sposta");
                            }
                        }
                        text_button(answers, atlas, "Annulla", SLOT).observe(
                            |_: On<PointerClick>, mut splitting: ResMut<Splitting>| {
                                splitting.0 = None;
                            },
                        );
                    });
                });
        });
}

/// One piece more or less, never none.
fn step(is_more: bool, is_at_vault: bool) -> impl Fn(On<PointerClick>, ResMut<Splitting>) {
    move |_, mut splitting| {
        if let Some(split) = splitting.0.as_mut() {
            let amount = if is_more {
                split.amount.saturating_add(1)
            } else {
                split.amount.saturating_sub(1).max(1)
            };
            split.choose(amount, is_at_vault);
            split.is_typing = false;
        }
    }
}

fn set(amount: u8, is_at_vault: bool) -> impl Fn(On<PointerClick>, ResMut<Splitting>) {
    move |_, mut splitting| {
        if let Some(split) = splitting.0.as_mut() {
            split.choose(amount, is_at_vault);
            split.is_typing = false;
        }
    }
}

fn confirm(across: bool) -> impl Fn(On<PointerClick>, Hands) {
    move |click, mut hands| {
        if click.button == PointerButton::Primary {
            hands.split(across);
        }
    }
}
