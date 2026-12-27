//! What brought the player down: the last blows, with who gave them.

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::{
    actors::{ActorKind, Player},
    combat::{cast::CombatEvent, damage::Dead, effects::Cause},
    dungeons::masquerade::Guise,
    online::LocalPlayer,
    render::atlas::Atlas,
    ui::{GOLD, INK, SLOT, TEXT, label, panel, style::Surface, text_button},
};

/// Seconds before the fall that are told.
const MEMORY: f32 = 10.0;
/// The mortal blow can arrive a little after the fall.
const LATE: f32 = 0.5;
/// Seconds on the screen after waking up.
const STAY: f32 = 15.0;
const MOST_LINES: usize = 5;

#[derive(Clone, Debug, PartialEq)]
struct Blow {
    /// Missing for what an effect does when nobody is behind it any more.
    who: Option<String>,
    how: &'static str,
    amount: f32,
    /// Seconds since it arrived.
    age: f32,
}

/// The blows of the same kind, together.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    text: String,
    amount: f32,
}

#[derive(Resource, Default)]
pub(super) struct Recap {
    blows: VecDeque<Blow>,
    /// Seconds since the fall, while the player is down.
    fallen: Option<f32>,
    lines: Vec<Line>,
    /// Seconds left on the screen.
    left: f32,
}

impl Recap {
    /// Time goes on. `is_down` is how the player is now.
    fn pass(&mut self, seconds: f32, is_down: bool) {
        if !is_down {
            if self.fallen.take().is_some() {
                // What killed once is not told again.
                self.blows.clear();
            }
            self.left = (self.left - seconds).max(0.0);
            for blow in &mut self.blows {
                blow.age += seconds;
            }
            self.blows.retain(|blow| blow.age <= MEMORY);
            return;
        }
        match &mut self.fallen {
            Some(fallen) => *fallen += seconds,
            None => {
                self.fallen = Some(0.0);
                self.lines.clear();
            }
        }
    }

    fn is_listening(&self) -> bool {
        self.fallen.is_none_or(|fallen| fallen <= LATE)
    }

    fn write(&mut self) {
        if self.fallen.is_some() && self.is_listening() {
            self.lines = grouped(&self.blows);
            self.left = STAY;
        }
    }

    fn visible(&self) -> &[Line] {
        if self.left > 0.0 { &self.lines } else { &[] }
    }
}

/// The last kinds of blow, the most recent first.
fn grouped(blows: &VecDeque<Blow>) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for blow in blows.iter().rev() {
        let text = match &blow.who {
            Some(who) => format!("{who}: {}", blow.how),
            None => blow.how.to_owned(),
        };
        if let Some(line) = lines.iter_mut().find(|line| line.text == text) {
            line.amount += blow.amount;
        } else if lines.len() < MOST_LINES {
            lines.push(Line {
                text,
                amount: blow.amount,
            });
        }
    }
    lines
}

type Names<'w, 's> = Query<
    'w,
    's,
    (
        &'static ActorKind,
        Option<&'static Player>,
        Option<&'static Guise>,
    ),
>;

/// The name as everybody reads it: that of the mask, for who wears one.
fn name_of(names: &Names, entity: Entity) -> Option<String> {
    let (kind, player, guise) = names.get(entity).ok()?;
    Some(match (guise, player) {
        (Some(guise), _) => guise.0.clone(),
        (_, Some(player)) if !player.name.is_empty() => player.name.clone(),
        _ => {
            let name = kind.def().name;
            name.split(',').next().unwrap_or(name).to_owned()
        }
    })
}

pub(super) fn remember(
    time: Res<Time>,
    player: Single<(Entity, Has<Dead>), With<LocalPlayer>>,
    names: Names,
    mut events: MessageReader<CombatEvent>,
    mut recap: ResMut<Recap>,
) {
    let (me, is_down) = *player;
    recap.pass(time.delta_secs(), is_down);
    for event in events.read() {
        let CombatEvent::Damaged {
            source,
            cause,
            target,
            amount,
            ..
        } = event
        else {
            continue;
        };
        if *target != me || !recap.is_listening() {
            continue;
        }
        // Now, because later who struck may be gone.
        let who = source.and_then(|source| name_of(&names, source));
        let how = match cause {
            Cause::Spell(spell) => spell.def().name,
            Cause::Attack => "attacco",
            Cause::Status(status) => status.def().name,
            Cause::Reflection => "danni riflessi",
        };
        recap.blows.push_back(Blow {
            who,
            how,
            amount: *amount,
            age: 0.0,
        });
    }
    recap.write();
}

pub(super) fn forget(mut recap: ResMut<Recap>) {
    *recap = Recap::default();
}

#[derive(Component)]
pub(super) struct Frame;

/// Its place, empty until there is something to tell.
pub(super) fn frame() -> impl Bundle {
    (
        Frame,
        // Over the red screen of who is down.
        GlobalZIndex(1),
        Pickable::IGNORE,
    )
}

pub(super) fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    recap: Res<Recap>,
    frame: Single<(Entity, Ref<Frame>)>,
    mut drawn: Local<Vec<Line>>,
) {
    let (frame, place) = frame.into_inner();
    if place.is_added() {
        drawn.clear();
    }
    let lines = recap.visible();
    if *drawn == lines {
        return;
    }
    *drawn = lines.to_vec();
    let mut frame = commands.entity(frame);
    frame.despawn_children();
    if lines.is_empty() {
        return;
    }
    frame.with_children(|frame| {
        frame
            .spawn(panel(Node {
                width: percent(100),
                ..default()
            }))
            .with_children(|panel| {
                panel
                    .spawn((
                        Node {
                            padding: UiRect::axes(px(8), px(4)),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Surface::Ribbon,
                        BackgroundColor(INK),
                        Pickable::IGNORE,
                    ))
                    .with_children(|row| {
                        row.spawn(label(&atlas, "Ti ha sconfitto", 21.0, TEXT));
                        text_button(row, &atlas, "X", SLOT).observe(
                            |_: On<PointerClick>, mut recap: ResMut<Recap>| recap.left = 0.0,
                        );
                    });
                for line in lines {
                    row(panel, |row| {
                        row.spawn((
                            Node {
                                flex_grow: 1.0,
                                flex_basis: px(0),
                                ..default()
                            },
                            label(&atlas, line.text.clone(), 18.0, TEXT),
                        ));
                        let amount = format!("{:.0}", line.amount.ceil());
                        row.spawn(label(&atlas, amount, 18.0, GOLD));
                    });
                }
            });
    });
}

fn row(parent: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    parent
        .spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(fill);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blow(who: &str, how: &'static str, amount: f32) -> Blow {
        Blow {
            who: Some(who.to_owned()),
            how,
            amount,
            age: 0.0,
        }
    }

    #[test]
    fn blows_of_the_same_kind_are_one_line() {
        let mut recap = Recap::default();
        for (who, how) in [
            ("Uno", "attacco"),
            ("Uno", "Fuoco"),
            ("Due", "attacco"),
            ("Uno", "attacco"),
        ] {
            recap.blows.push_back(blow(who, how, 10.0));
        }
        recap.pass(0.1, true);
        recap.write();
        let lines: Vec<_> = recap
            .visible()
            .iter()
            .map(|line| (line.text.as_str(), line.amount))
            .collect();
        assert_eq!(
            lines,
            [
                ("Uno: attacco", 20.0),
                ("Due: attacco", 10.0),
                ("Uno: Fuoco", 10.0)
            ]
        );
    }

    #[test]
    fn old_blows_are_forgotten_and_late_ones_still_count() {
        let mut recap = Recap::default();
        recap.blows.push_back(blow("Vecchio", "attacco", 5.0));
        recap.pass(MEMORY + 0.1, false);
        assert!(recap.blows.is_empty());

        recap.pass(0.1, true);
        recap.write();
        assert!(recap.visible().is_empty());
        recap.pass(0.2, true);
        assert!(recap.is_listening());
        recap.blows.push_back(blow("Ultimo", "attacco", 5.0));
        recap.write();
        assert_eq!(recap.visible().len(), 1);
        recap.pass(LATE, true);
        assert!(!recap.is_listening());
    }

    #[test]
    fn it_stays_for_a_while_after_waking_up() {
        let mut recap = Recap::default();
        recap.blows.push_back(blow("Uno", "attacco", 5.0));
        recap.pass(0.1, true);
        recap.write();
        // However long one stays down.
        recap.pass(100.0, true);
        recap.pass(STAY - 1.0, false);
        assert_eq!(recap.visible().len(), 1);
        assert!(recap.blows.is_empty());
        recap.pass(1.5, false);
        assert!(recap.visible().is_empty());
    }
}
