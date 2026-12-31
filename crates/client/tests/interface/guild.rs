//! The window of the guild, its chat channel and its invitations.

use bevy_replicon::prelude::FromClient;
use drago_client::{
    guilds::{
        Guild, GuildCommand, GuildId, GuildInvitation, GuildMember, GuildTag, GuildView, OwnGuild,
        RoleId,
    },
    ui::guild::{GuildWindow, Page},
};

use super::*;

/// Numbers of the members of [`guild`].
const ANNA: u64 = 1;
const BRUNO: u64 = 2;
const DARIO: u64 = 3;

/// Everything asked about guilds.
#[derive(Resource, Default)]
struct GuildAsked(Vec<GuildCommand>);

fn start_with_guilds() -> Game {
    let mut game = start_online();
    game.app.init_resource::<GuildAsked>().add_systems(
        Update,
        |mut inbox: MessageReader<FromClient<GuildCommand>>, mut asked: ResMut<GuildAsked>| {
            asked.0.extend(inbox.read().map(|it| it.message.clone()));
        },
    );
    game.steps(2);
    game
}

/// Anna leads, Bruno is an officer and Dario a recruit.
fn guild() -> Guild {
    let now = drago_client::market::now();
    let person = |id, name: &str| GuildMember::new(id, name, RoleId::RECRUIT, now);
    let mut guild = Guild::new(
        GuildId(1),
        "Lupi di Brina",
        6,
        ItemId::RunicLongbow,
        person(ANNA, "Anna"),
        now,
    )
    .unwrap();
    guild.join(person(BRUNO, "Bruno"), "Anna").unwrap();
    guild.join(person(DARIO, "Dario"), "Anna").unwrap();
    guild.set_role(ANNA, BRUNO, RoleId::OFFICER).unwrap();
    guild
}

fn see_as(game: &mut Game, guild: &Guild, me: u64) {
    let view = GuildView::of(guild, me, |id| id != DARIO);
    game.resource_mut::<OwnGuild>().view = view;
    game.steps(3);
}

/// Opens the window of a member of the guild.
fn open_as(me: u64) -> Game {
    let mut game = start_with_guilds();
    see_as(&mut game, &guild(), me);
    game.press(KeyCode::KeyG);
    game.steps(3);
    game
}

#[test]
fn open_founding_window_shows_member_tabs_after_creation() {
    let mut game = start_with_guilds();
    game.press(KeyCode::KeyG);
    game.steps(3);
    assert!(game.shows("Crea la gilda"));

    // Apply the server's new guild view while the founding window is still open.
    see_as(&mut game, &guild(), ANNA);
    assert!(game.shows("Lupi di Brina"));
    for tab in ["Membri", "Ruoli", "Cassa", "Registro"] {
        assert!(game.shows(tab), "{tab}");
    }
}

#[test]
fn g_opens_and_closes_the_window_and_escape_closes_it() {
    let mut game = open_as(BRUNO);
    assert!(game.resource::<GuildWindow>().is_open);
    assert!(game.shows("Lupi di Brina"));
    assert!(game.shows("IN LINEA 2"));
    assert!(game.shows("VIA 1"));

    game.press(KeyCode::KeyG);
    game.steps(3);
    assert!(!game.resource::<GuildWindow>().is_open);
    assert!(!game.shows("IN LINEA 2"));

    game.press(KeyCode::KeyG);
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(!game.resource::<GuildWindow>().is_open);
}

#[test]
fn only_what_is_allowed_is_offered() {
    let mut game = open_as(DARIO);
    game.click_text("Bruno");
    game.steps(3);
    for word in [
        "Espelli",
        "Cambia ruolo",
        "Dai il comando",
        "Registro",
        "Sciogli",
    ] {
        assert!(!game.shows(word), "{word}");
    }
    assert!(game.shows("Esci"));
}

#[test]
fn expelling_asks_once_more_in_place() {
    let mut game = open_as(BRUNO);
    game.click_text("Dario");
    game.steps(3);
    game.click_text("Espelli");
    game.steps(3);
    assert!(game.resource::<GuildAsked>().0.is_empty());
    assert!(game.shows("Espellere Dario dalla gilda?"));

    game.click_text("Sì, espelli");
    game.steps(3);
    let expel = GuildCommand::Expel { member: DARIO };
    assert_eq!(game.resource::<GuildAsked>().0, [expel]);
}

#[test]
fn g_is_a_letter_while_writing_and_news_keep_what_was_written() {
    let mut game = open_as(BRUNO);
    game.click_text("Invita un membro");
    let send = text_entity(&mut game, "Invia invito");
    assert!((comfort::window_around(&game, send).center() - Vec2::new(640., 360.)).length() < 2.);
    game.steps(3);
    game.press(KeyCode::KeyG);
    game.write("gino");
    game.steps(3);
    assert!(game.resource::<GuildWindow>().is_open);
    assert_eq!(game.resource::<GuildWindow>().invite, "gino");

    // News that change the page build it again, with the text where it was.
    let mut changed = guild();
    changed.set_message(ANNA, "Stasera al drago").unwrap();
    see_as(&mut game, &changed, BRUNO);
    assert!(game.shows("Stasera al drago"));
    assert!(game.shows("gino_"));

    game.press(KeyCode::Enter);
    game.steps(3);
    let invite = GuildCommand::Invite {
        name: "gino".to_owned(),
    };
    assert_eq!(game.resource::<GuildAsked>().0, [invite]);
}

#[test]
fn friends_invitation_is_centered_and_sends_the_typed_name() {
    let mut game = start_online();
    game.press(KeyCode::KeyO);
    game.click_text("Aggiungi amico");
    game.steps(3);
    let send = text_entity(&mut game, "Invia richiesta");
    assert!((comfort::window_around(&game, send).center() - Vec2::new(640., 360.)).length() < 2.);
    game.write("Gino");
    game.click_text("Invia richiesta");
    game.steps(3);
    assert!(
        game.resource::<Asked>()
            .0
            .contains(&SocialCommand::FriendRequest {
                name: "Gino".to_owned()
            })
    );
}

#[test]
fn gold_dialog_accepts_exact_input_and_dragging() {
    let mut game = open_as(ANNA);
    let mut funded = guild();
    funded.treasury = 400;
    see_as(&mut game, &funded, ANNA);
    game.click_text("Cassa");
    game.click_text("Deposita");
    game.steps(3);
    game.write("17");
    game.click_text("Conferma");
    game.steps(3);
    assert_eq!(
        game.resource::<GuildAsked>().0,
        [GuildCommand::DepositGold { amount: 17 }]
    );
    game.click_text("Preleva");
    game.steps(3);
    let caption = text_entity(&mut game, "Seleziona un importo");
    let dialog = comfort::window_around(&game, caption);
    assert!((dialog.center() - Vec2::new(640., 360.)).length() < 2.);
    let parent = game.get::<ChildOf>(caption).parent();
    let children = game.app.world().get::<Children>(parent).unwrap();
    let index = children
        .into_iter()
        .position(|&child| child == caption)
        .unwrap();
    let track = area(&game, children[index - 1]);
    game.drag(track.center() - Vec2::X * 100., track.center());
    game.click_text("Conferma");
    game.steps(3);
    assert_eq!(
        game.resource::<GuildAsked>().0.last(),
        Some(&GuildCommand::WithdrawGold { amount: 200 })
    );
}

#[test]
fn a_permission_is_turned_on_with_a_click() {
    let mut game = open_as(ANNA);
    game.click_text("Ruoli");
    game.steps(3);
    assert_eq!(game.resource::<GuildWindow>().chosen.page, Page::Roles);
    assert!(game.shows("Espellere"));
    game.click_text("+ Ruolo");
    game.steps(3);
    let add = GuildCommand::AddRole {
        name: "Nuovo ruolo".to_owned(),
        color: 0,
    };
    assert_eq!(game.resource::<GuildAsked>().0, [add]);
}

#[test]
fn who_has_no_guild_answers_an_invitation() {
    let mut game = start_with_guilds();
    game.resource_mut::<OwnGuild>().invitation = Some(GuildInvitation {
        by: "Anna".to_owned(),
        guild: "Lupi di Brina".to_owned(),
        color: 6,
        emblem: ItemId::RunicLongbow,
        left: 30.0,
    });
    game.steps(3);
    assert!(game.shows("Anna ti invita nella gilda"));
    game.click_text("Accetta");
    game.steps(3);
    let answer = GuildCommand::Answer { accepts: true };
    assert_eq!(game.resource::<GuildAsked>().0, [answer]);
    assert!(!game.shows("ti invita"));
}

#[test]
fn tab_reaches_the_guild_channel_only_with_a_guild() {
    let mut game = start_with_guilds();
    game.press(KeyCode::Enter);
    game.press(KeyCode::Tab);
    game.press(KeyCode::Tab);
    game.steps(3);
    assert!(game.shows("Globale:"));

    let player = game.player();
    let tag = GuildTag {
        id: GuildId(1),
        name: "Lupi di Brina".to_owned(),
        color: 6,
        emblem: ItemId::RunicLongbow,
    };
    game.app.world_mut().entity_mut(player).insert(tag);
    game.press(KeyCode::Tab);
    game.press(KeyCode::Tab);
    game.steps(3);
    assert!(game.shows("Gilda:"));
}
