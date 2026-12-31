//! The window of the guild, on the left under the portrait, and the box of an
//! invitation. One keeps walking and fighting while it is open.
//!
//! The window is built again only when what is on its page changes: the news of
//! the guild arrive often, and most say nothing that is on the screen. What one
//! writes is put in its field without building anything, and the lists stay
//! where one had moved them.

mod chest;
mod founding;
mod invitation;
mod journal;
mod members;
mod parts;
mod roles;
mod when;

use bevy::{
    ecs::system::SystemParam,
    input::{
        InputSystems,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};

use super::{
    SLOT, TAB_COLORS, TEXT, button, button_frame,
    chat::{self, Chat, is_not_writing},
    framed,
    inventory::{TabDialog, VaultWindow},
    label, look_picker,
    settings::SettingsWindow,
    style::Surface,
    world_map::WorldMap,
};
use crate::{
    config::{GUILD_MESSAGE, GUILD_NAME, GUILD_PRICE, ROLE_NAME, TAB_NAME},
    gold::Gold,
    guilds::{GuildCommand, GuildView, OwnGuild, Permission, RoleId, is_guild_name, is_name},
    input::Aiming,
    items::{
        catalog::ItemId,
        tabs::{TabId, TabList, TabLook, VaultCommand, WhichTab},
        vault::AtVault,
    },
    keys::Action,
    net::Online,
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    settings::{Settings, Theme},
    social::{Companions, SocialCommand},
    state::AppState,
};

pub use chest::AccessBox;
pub use journal::{LogList, LogRow};
pub use roles::PermissionBox;

/// Seconds that an answer of the server stays in the window.
const ANSWER_TIME: f32 = 6.0;
/// The longest name of a character that can be written to invite.
const LONGEST_PERSON: usize = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Members,
    Roles,
    Chest,
    Log,
}

/// Which lines of the log are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    People,
    Chest,
}

/// Something that cannot be taken back, asked once more where it was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sure {
    Expel(u64),
    GiveCommand(u64),
    Leave,
    Disband,
    RemoveRole(RoleId),
}

/// What one is in the middle of doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    None,
    /// The roles that the chosen member can get.
    PickRole,
    Sure(Sure),
    Message,
    InviteMember,
    GoldTransfer {
        withdraw: bool,
    },
    Emblem {
        color: u8,
        emblem: ItemId,
    },
    Tab {
        id: TabId,
        color: u8,
        icon: ItemId,
    },
}

/// Somewhere to write.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Invite,
    Message,
    RoleName,
    GuildName,
    TabName,
    GoldAmount,
}

impl Field {
    fn longest(self) -> usize {
        match self {
            Self::Invite => LONGEST_PERSON,
            Self::Message => GUILD_MESSAGE,
            Self::RoleName => ROLE_NAME,
            Self::GuildName => *GUILD_NAME.end(),
            Self::TabName => TAB_NAME,
            Self::GoldAmount => 19,
        }
    }

    fn placeholder(self) -> &'static str {
        match self {
            Self::Invite => "Nome da invitare",
            Self::Message => "Che cosa devono sapere tutti",
            Self::GuildName => "Il nome della gilda",
            Self::RoleName | Self::TabName => "Nome",
            Self::GoldAmount => "Importo",
        }
    }
}

/// Everything chosen in the window: changing it builds the window again.
#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    pub page: Page,
    pub member: Option<u64>,
    pub role: Option<RoleId>,
    pub tab: Option<TabId>,
    pub filter: Filter,
    pub step: Step,
    /// Of the guild that is being founded.
    pub color: u8,
    pub emblem: ItemId,
    /// What the server said last.
    pub answer: Option<Result<String, String>>,
}

impl Default for Chosen {
    fn default() -> Self {
        Self {
            page: Page::default(),
            member: None,
            role: None,
            tab: None,
            filter: Filter::default(),
            step: Step::default(),
            color: 1,
            emblem: ItemId::RunicSabre,
            answer: None,
        }
    }
}

#[derive(Resource, Debug, Default)]
pub struct GuildWindow {
    pub is_open: bool,
    pub chosen: Chosen,
    pub field: Option<Field>,
    pub invite: String,
    pub message: String,
    /// The new name of a role, while it differs from the old one.
    pub role_name: Option<(RoleId, String)>,
    pub guild_name: String,
    pub tab_name: String,
    pub gold_amount: String,
    answer_left: f32,
    /// The roles there were when a new one was asked, to choose it.
    roles_before: Option<Vec<RoleId>>,
}

impl GuildWindow {
    /// Whether the keyboard is for a field of this window only.
    pub fn is_writing(&self) -> bool {
        self.is_open && self.field.is_some()
    }

    fn turn_to(&mut self, page: Page) {
        self.chosen.page = page;
        self.chosen.step = Step::None;
        self.field = None;
    }

    fn text_mut(&mut self, field: Field, view: Option<&GuildView>) -> Option<&mut String> {
        Some(match field {
            Field::Invite => &mut self.invite,
            Field::Message => &mut self.message,
            Field::GuildName => &mut self.guild_name,
            Field::TabName => &mut self.tab_name,
            Field::GoldAmount => &mut self.gold_amount,
            Field::RoleName => {
                let role = view?.role(self.chosen.role?)?;
                if self.role_name.as_ref().map(|(id, _)| *id) != Some(role.id) {
                    self.role_name = Some((role.id, role.name.clone()));
                }
                &mut self.role_name.as_mut()?.1
            }
        })
    }

    /// What a field shows.
    fn text<'a>(&'a self, field: Field, view: Option<&'a GuildView>) -> &'a str {
        match field {
            Field::Invite => &self.invite,
            Field::Message => &self.message,
            Field::GuildName => &self.guild_name,
            Field::TabName => &self.tab_name,
            Field::GoldAmount => &self.gold_amount,
            Field::RoleName => {
                let role = self.chosen.role;
                match &self.role_name {
                    Some((id, name)) if Some(*id) == role => name,
                    _ => view
                        .zip(role)
                        .and_then(|(view, role)| view.role(role))
                        .map_or("", |role| &role.name),
                }
            }
        }
    }

    /// Whether a new name of the chosen role is waiting to be saved.
    fn is_renamed(&self, view: &GuildView) -> bool {
        self.role_name.as_ref().is_some_and(|(id, name)| {
            Some(*id) == self.chosen.role && view.role(*id).is_some_and(|role| role.name != *name)
        })
    }
}

/// Everything a click can ask.
#[derive(Clone, Debug)]
enum Act {
    Close,
    Turn(Page),
    Write(Field),
    Member(u64),
    Role(RoleId),
    Tab(TabId),
    Filter(Filter),
    Step(Step),
    /// Asks the server, and leaves whatever one was in the middle of.
    Ask(GuildCommand),
    AskParty(String),
    AddRole,
    SendInvite,
    SendMessage,
    Rename,
    Color(u8),
    Emblem(ItemId),
    WriteMessage,
    EditTab(TabId),
    SaveTab,
    MoveTab(TabId, bool),
    BuyTab(u64),
    TransferGold {
        withdraw: bool,
        available: u64,
    },
    OpenGoldTransfer {
        withdraw: bool,
    },
    Accept(bool),
}

/// What a click reaches.
#[derive(SystemParam)]
struct Doing<'w> {
    window: ResMut<'w, GuildWindow>,
    own: ResMut<'w, OwnGuild>,
    vault: ResMut<'w, VaultWindow>,
    guild: MessageWriter<'w, GuildCommand>,
    social: MessageWriter<'w, SocialCommand>,
    tabs: MessageWriter<'w, VaultCommand>,
}

impl Doing<'_> {
    fn apply(&mut self, act: Act) {
        let window = &mut *self.window;
        match act {
            Act::Close => {
                window.is_open = false;
                window.field = None;
            }
            Act::Turn(page) => window.turn_to(page),
            Act::Write(field) => window.field = Some(field),
            Act::Member(id) => {
                let is_same = window.chosen.member == Some(id);
                window.chosen.member = (!is_same).then_some(id);
                window.chosen.step = Step::None;
            }
            Act::Role(id) => {
                window.chosen.role = Some(id);
                window.chosen.step = Step::None;
                window.field = None;
                window.role_name = None;
            }
            Act::Tab(id) => {
                let is_same = window.chosen.tab == Some(id);
                window.chosen.tab = (!is_same).then_some(id);
                window.chosen.step = Step::None;
                window.field = None;
            }
            Act::Filter(filter) => window.chosen.filter = filter,
            Act::Step(step) => {
                window.field = matches!(step, Step::InviteMember).then_some(Field::Invite);
                window.chosen.step = step;
            }
            Act::Ask(command) => {
                window.chosen.step = Step::None;
                window.field = None;
                self.guild.write(command);
            }
            Act::AskParty(name) => {
                self.social.write(SocialCommand::Invite { name });
            }
            Act::AddRole => {
                if let Some(view) = &self.own.view {
                    window.roles_before = Some(view.roles.iter().map(|role| role.id).collect());
                    // Names may repeat, but two "Nuovo ruolo" would confuse.
                    let name = (1..)
                        .map(|number| match number {
                            1 => "Nuovo ruolo".to_owned(),
                            number => format!("Nuovo ruolo {number}"),
                        })
                        .find(|name| view.roles.iter().all(|role| role.name != *name))
                        .unwrap_or_default();
                    self.guild.write(GuildCommand::AddRole { name, color: 0 });
                }
            }
            Act::SendInvite => {
                let name = window.invite.trim().to_owned();
                if !name.is_empty() {
                    window.invite.clear();
                    window.field = None;
                    window.chosen.step = Step::None;
                    self.guild.write(GuildCommand::Invite { name });
                }
            }
            Act::WriteMessage => {
                let view = self.own.view.as_ref();
                window.message = view.map(|view| view.message.clone()).unwrap_or_default();
                window.chosen.step = Step::Message;
                window.field = Some(Field::Message);
            }
            Act::SendMessage => {
                window.chosen.step = Step::None;
                window.field = None;
                let text = window.message.trim().to_owned();
                self.guild.write(GuildCommand::SetMessage { text });
            }
            Act::Rename => {
                let Some(view) = &self.own.view else {
                    return;
                };
                if let Some((id, name)) = &window.role_name
                    && let Some(role) = view.role(*id)
                {
                    let name = name.trim().to_owned();
                    if !is_name(&name, 1..=ROLE_NAME) {
                        window.chosen.answer = Some(Err(
                            "Nome non valido: solo lettere, cifre e spazi".to_owned(),
                        ));
                        window.answer_left = ANSWER_TIME;
                        return;
                    }
                    if name != role.name {
                        self.guild.write(GuildCommand::EditRole {
                            role: role.id,
                            name,
                            color: role.color,
                            permissions: role.permissions,
                        });
                    }
                }
                window.field = None;
            }
            Act::Color(color) => match &mut window.chosen.step {
                Step::Emblem { color: chosen, .. } | Step::Tab { color: chosen, .. } => {
                    *chosen = color;
                }
                _ => window.chosen.color = color,
            },
            Act::Emblem(item) => match &mut window.chosen.step {
                Step::Emblem { emblem, .. } => *emblem = item,
                Step::Tab { icon, .. } => *icon = item,
                _ => window.chosen.emblem = item,
            },
            Act::EditTab(id) => {
                let tabs = self.own.view.as_ref().map(|view| &view.tabs);
                if let Some(tab) = tabs.and_then(|tabs| tabs.iter().find(|tab| tab.id == id)) {
                    window.tab_name.clone_from(&tab.look.name);
                    window.chosen.step = Step::Tab {
                        id,
                        color: tab.look.color,
                        icon: tab.look.icon,
                    };
                }
            }
            Act::SaveTab => {
                if let Step::Tab { id, color, icon } = window.chosen.step {
                    let look = TabLook::new(window.tab_name.trim(), icon, color);
                    if look.is_valid() {
                        window.chosen.step = Step::None;
                        window.field = None;
                        self.tabs.write(VaultCommand::Edit {
                            tab: WhichTab::Guild(id),
                            look,
                        });
                    }
                }
            }
            Act::MoveTab(id, up) => {
                self.tabs.write(VaultCommand::Reorder {
                    tab: WhichTab::Guild(id),
                    up,
                });
            }
            Act::BuyTab(price) => self.vault.dialog = Some(TabDialog::buy(true, price)),
            Act::TransferGold {
                withdraw,
                available,
            } => {
                if window.chosen.step != (Step::GoldTransfer { withdraw }) {
                    return;
                }
                if let Ok(amount @ 1..) = window.gold_amount.parse::<u64>()
                    && amount <= available
                {
                    self.guild.write(if withdraw {
                        GuildCommand::WithdrawGold { amount }
                    } else {
                        GuildCommand::DepositGold { amount }
                    });
                    window.field = None;
                    window.chosen.step = Step::None;
                }
            }
            Act::OpenGoldTransfer { withdraw } => {
                window.gold_amount.clear();
                window.chosen.step = Step::GoldTransfer { withdraw };
                window.field = Some(Field::GoldAmount);
            }
            Act::Accept(accepts) => {
                self.own.invitation = None;
                self.guild.write(GuildCommand::Answer { accepts });
            }
        }
    }
}

/// What a click on something does.
fn on_click(act: Act) -> impl Fn(On<PointerClick>, Doing) {
    move |mut click: On<PointerClick>, mut doing: Doing| {
        click.propagate(false);
        if click.button == PointerButton::Primary {
            doing.apply(act.clone());
        }
    }
}

/// "Invita in gilda", small enough to stand beside the invitation in the party.
pub(super) fn invite_in_guild<'a>(
    parent: &'a mut ChildSpawnerCommands,
    atlas: &Atlas,
) -> EntityCommands<'a> {
    let mut entity = parent.spawn((
        button_frame(SLOT),
        Surface::Button,
        children![(
            label(atlas, "Invita in gilda", 18.0, TEXT),
            TextLayout::no_wrap()
        )],
    ));
    entity.insert(Node {
        border: px(2).all(),
        padding: UiRect::axes(px(5), px(2)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    });
    button(&mut entity, SLOT);
    entity
}

pub(super) struct GuildInterfacePlugin;

impl Plugin for GuildInterfacePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GuildWindow>()
            // Both come with the rules too: here they are what is drawn.
            .init_resource::<OwnGuild>()
            .add_systems(
                PreUpdate,
                use_escape
                    .after(InputSystems)
                    .run_if(in_state(AppState::Playing))
                    .run_if(|chat: Res<Chat>| !chat.is_open()),
            )
            .add_systems(
                Update,
                (
                    use_key.run_if(is_not_writing),
                    // The key that leaves a field must not open the chat.
                    write.after(chat::write),
                    follow_news,
                    rebuild,
                    journal::fill,
                    show_fields,
                    chest::update_slider,
                    invitation::show,
                    invitation::count,
                )
                    .chain()
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut window: ResMut<GuildWindow>, mut own: ResMut<OwnGuild>) {
    *window = GuildWindow::default();
    *own = OwnGuild::default();
}

fn use_key(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    settings_window: Res<SettingsWindow>,
    map: Res<WorldMap>,
    mut window: ResMut<GuildWindow>,
    mut friends: ResMut<super::friends::Open>,
) {
    if !keys.just_pressed(settings.keys.of(Action::Guild)) || settings_window.is_open || map.is_open
    {
        return;
    }
    window.is_open = !window.is_open;
    if window.is_open {
        friends.close();
    }
    window.field = None;
    window.chosen.step = Step::None;
}

/// Escape steps back once: out of a field, out of what one was doing, out of
/// the window.
fn use_escape(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut window: ResMut<GuildWindow>,
    settings: Res<SettingsWindow>,
    map: Res<WorldMap>,
    aiming: Res<Aiming>,
    (vault, splitting): (Res<VaultWindow>, Res<crate::ui::inventory::Splitting>),
) {
    // What is above this window, or a spell being aimed, takes the key first.
    let is_covered = settings.is_open
        || map.is_open
        || aiming.0.is_some()
        || vault.dialog.is_some()
        || vault.is_list_open
        || vault.is_searching
        || splitting.0.is_some();
    if !window.is_open || is_covered || !keys.clear_just_pressed(KeyCode::Escape) {
        return;
    }
    if window.field.take().is_some() {
        if matches!(
            window.chosen.step,
            Step::Message | Step::InviteMember | Step::GoldTransfer { .. }
        ) {
            window.chosen.step = Step::None;
        }
        window.role_name = None;
    } else if window.chosen.step != Step::None {
        window.chosen.step = Step::None;
    } else {
        window.is_open = false;
    }
}

fn write(
    mut keys: MessageReader<KeyboardInput>,
    held: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut doing: Doing,
) {
    let Some(field) = doing.window.field.filter(|_| doing.window.is_open) else {
        keys.clear();
        return;
    };
    // A click anywhere leaves the field. On a field, it enters again when the
    // button is let go.
    if mouse.just_pressed(MouseButton::Left) && mouse.pressed(MouseButton::Left) {
        doing.window.field = None;
        keys.clear();
        return;
    }
    let is_shortcut = held.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    for key in keys.read().filter(|key| key.state.is_pressed()) {
        match key.logical_key {
            Key::Enter => match field {
                Field::Invite => doing.apply(Act::SendInvite),
                Field::Message => doing.apply(Act::SendMessage),
                Field::RoleName => doing.apply(Act::Rename),
                Field::TabName => doing.apply(Act::SaveTab),
                Field::GuildName | Field::GoldAmount => doing.window.field = None,
            },
            Key::Escape | Key::Tab => {}
            Key::Backspace => {
                if let Some(text) = doing.window.text_mut(field, doing.own.view.as_ref()) {
                    text.pop();
                }
            }
            _ if is_shortcut => {}
            _ => {
                let typed = key.text.as_deref().unwrap_or_default();
                if let Some(text) = doing.window.text_mut(field, doing.own.view.as_ref()) {
                    let room = field.longest().saturating_sub(text.chars().count());
                    text.extend(
                        typed
                            .chars()
                            .filter(|it| {
                                !it.is_control()
                                    && (field != Field::GoldAmount || it.is_ascii_digit())
                            })
                            .take(room),
                    );
                }
            }
        }
    }
}

/// Takes the answers of the server, and lets go of what is not there any more.
fn follow_news(
    time: Res<Time<Real>>,
    mut window: ResMut<GuildWindow>,
    mut own: ResMut<OwnGuild>,
    mut was: Local<Option<bool>>,
) {
    if own.answer.is_some() {
        let answer = own.answer.take();
        if window.is_open {
            window.chosen.answer = answer;
            window.answer_left = ANSWER_TIME;
        }
    } else if window.chosen.answer.is_some() {
        window.bypass_change_detection().answer_left -= time.delta_secs();
        if window.answer_left <= 0.0 || !window.is_open {
            window.chosen.answer = None;
        }
    }

    // Founding or entering a guild starts from its members.
    let has_guild = own.view.is_some();
    if *was == Some(false) && has_guild {
        window.turn_to(Page::Members);
    }
    *was = Some(has_guild);

    let Some(view) = &own.view else {
        if window.chosen.step != Step::None {
            window.chosen.step = Step::None;
        }
        return;
    };
    let chosen = &window.chosen;
    let is_member_gone = chosen.member.is_some_and(|id| view.member(id).is_none());
    let is_role_gone = chosen.role.is_none_or(|id| view.role(id).is_none());
    let is_tab_gone = chosen
        .tab
        .is_some_and(|id| view.tabs.iter().all(|tab| tab.id != id));
    let is_page_gone = chosen.page == Page::Log && !view.has(Permission::ReadLog);
    if is_member_gone {
        window.chosen.member = None;
        window.chosen.step = Step::None;
    }
    if is_role_gone {
        // The first one that may be changed, or else the first.
        let role = view.roles.iter().find(|role| view.may_edit(role.id));
        window.chosen.role = role.or(view.roles.first()).map(|role| role.id);
        window.chosen.step = Step::None;
    }
    if is_tab_gone {
        window.chosen.tab = None;
        window.chosen.step = Step::None;
    }
    if is_page_gone {
        window.turn_to(Page::Members);
    }
    if let Some(before) = &window.roles_before
        && let Some(new) = view.roles.iter().find(|role| !before.contains(&role.id))
    {
        window.chosen.role = Some(new.id);
        window.roles_before = None;
        window.role_name = None;
    }
}

/// What the window is made of. The same as the last time, nothing is built.
#[derive(Clone, PartialEq)]
struct Shown {
    chosen: Chosen,
    /// Without what the page does not show.
    view: Option<GuildView>,
    invitation: Option<(String, String, u8, ItemId)>,
    gold: u64,
    is_online: bool,
    theme: Theme,
    /// A new name of a role can be saved, or a guild can be founded.
    is_ready: bool,
    at_vault: bool,
    tab_price: Option<u64>,
    companions: Vec<String>,
    /// Ages are written in days.
    day: u64,
}

/// The guild without what is not on this page, so that news about it change
/// nothing here.
fn on_page(mut view: GuildView, page: Page) -> GuildView {
    for member in &mut view.members {
        // Who is playing was not last seen at any time worth writing.
        if page != Page::Members || member.is_online {
            member.last_seen = 0;
        }
    }
    if page != Page::Chest {
        view.tabs.clear();
    }
    view
}

/// What the window draws from.
struct Painter<'a> {
    atlas: &'a Atlas,
    shown: &'a Shown,
    window: &'a GuildWindow,
    now: u64,
}

impl Painter<'_> {
    fn field(&self, parent: &mut ChildSpawnerCommands, field: Field, node: Node) {
        let text = self.window.text(field, self.shown.view.as_ref());
        let is_writing = self.window.field == Some(field);
        parent
            .spawn((node, Pickable::IGNORE))
            .with_children(|place| {
                look_picker::field(place, self.atlas, text, field.placeholder(), is_writing)
                    .insert((field, TextLayout::no_wrap()))
                    .observe(on_click(Act::Write(field)));
            });
    }
}

#[derive(Component)]
struct Root;

/// A list that moves with the wheel. Built again, it stays where it was.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum List {
    Members,
    Roles,
    Role(Option<RoleId>),
    Chest,
    Log(Filter),
}

type Player = (Ref<'static, Gold>, Has<AtVault>, Option<&'static TabList>);

fn rebuild(
    mut commands: Commands,
    atlas: Res<Atlas>,
    settings: Res<Settings>,
    mouse: Res<ButtonInput<MouseButton>>,
    online: Option<Res<Online>>,
    companions: Res<Companions>,
    window: Res<GuildWindow>,
    own: Res<OwnGuild>,
    player: Option<Single<Player, With<LocalPlayer>>>,
    mut last: Local<Option<Shown>>,
    lists: Query<(&List, &ScrollPosition)>,
    drawn: Query<Entity, With<Root>>,
) {
    let wanted = player.filter(|_| window.is_open).map(|player| {
        let (gold, at_vault, tabs) = player.into_inner();
        let page = window.chosen.page;
        let view = own.view.clone().map(|view| on_page(view, page));
        let is_founding = view.is_none();
        let is_ready = match &view {
            Some(view) => window.is_renamed(view),
            None => is_guild_name(window.guild_name.trim()) && gold.0 >= GUILD_PRICE,
        };
        let is_chest = view.is_some() && page == Page::Chest;
        Shown {
            chosen: window.chosen.clone(),
            invitation: own
                .invitation
                .as_ref()
                .filter(|_| is_founding)
                .map(|it| (it.by.clone(), it.guild.clone(), it.color, it.emblem)),
            gold: if is_founding || is_chest { gold.0 } else { 0 },
            is_online: online.is_some(),
            theme: settings.theme,
            is_ready,
            at_vault: is_chest && at_vault,
            tab_price: tabs.filter(|_| is_chest).and_then(|tabs| tabs.guild_price),
            companions: if view.is_some() && page == Page::Members {
                companions.0.iter().map(|it| it.name.clone()).collect()
            } else {
                Vec::new()
            },
            day: when::now() / when::DAY,
            view,
        }
    });
    if *last == wanted && (wanted.is_none() || !drawn.is_empty()) {
        return;
    }
    // Only news come while the button is down: what the mouse is pressing must
    // still be there when it is let go.
    if mouse.pressed(MouseButton::Left) && last.is_some() && !drawn.is_empty() && wanted.is_some() {
        return;
    }
    let places: Vec<(List, ScrollPosition)> = lists
        .iter()
        .map(|(list, position)| (*list, position.clone()))
        .collect();
    for entity in &drawn {
        commands.entity(entity).try_despawn();
    }
    last.clone_from(&wanted);
    let Some(shown) = wanted else {
        return;
    };
    let place_of = move |list: List| {
        let place = places.iter().find(|(other, _)| *other == list);
        place
            .map(|(_, position)| position.clone())
            .unwrap_or_default()
    };
    let painter = Painter {
        atlas: &atlas,
        shown: &shown,
        window: &window,
        now: when::now(),
    };
    let node = super::left_sidebar();
    commands
        .spawn((
            Root,
            framed(node, Surface::Paper),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|panel| match &shown.view {
            _ if !shown.is_online => founding::alone(&painter, panel),
            None => founding::draw(&painter, panel),
            Some(view) => {
                parts::header(&painter, panel, view);
                if let Step::Emblem { color, emblem } = shown.chosen.step {
                    parts::emblem_editor(&painter, panel, color, emblem);
                } else {
                    parts::message(&painter, panel, view);
                    parts::pages(&painter, panel, view);
                    match shown.chosen.page {
                        Page::Members => members::draw(&painter, panel, view, &place_of),
                        Page::Roles => roles::draw(&painter, panel, view, &place_of),
                        Page::Chest => chest::draw(&painter, panel, view, &place_of),
                        Page::Log => journal::draw(&painter, panel, &place_of),
                    }
                }
                parts::answer(&painter, panel);
            }
        });
    match shown.chosen.step {
        Step::InviteMember => super::dialog(&mut commands, Root, |panel| {
            panel.spawn(super::style::heading(&atlas, "Invita un membro"));
            painter.field(
                panel,
                Field::Invite,
                Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
            );
            panel.spawn(parts::row(8.0)).with_children(|buttons| {
                super::text_button(buttons, &atlas, "Annulla", SLOT)
                    .observe(on_click(Act::Step(Step::None)));
                super::text_button(buttons, &atlas, "Invia invito", parts::go_color())
                    .observe(on_click(Act::SendInvite));
            });
        }),
        Step::GoldTransfer { withdraw } => {
            if let Some(view) = &shown.view {
                super::dialog(&mut commands, Root, |panel| {
                    chest::transfer(&painter, panel, view, withdraw)
                });
            }
        }
        _ => {}
    }
}

/// Puts what is written in the fields, without building the window again.
fn show_fields(
    window: Res<GuildWindow>,
    own: Res<OwnGuild>,
    mut fields: Query<(&Field, &Children, &mut BorderColor, &mut Node)>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    for (&field, children, mut border, mut node) in &mut fields {
        let is_writing = window.field == Some(field);
        let typed = window.text(field, own.view.as_ref());
        let (shown, color) = look_picker::written(typed, field.placeholder(), is_writing);
        border.set_if_neq(BorderColor::all(if is_writing {
            super::GOLD
        } else {
            super::EDGE
        }));
        // The end of a long text is where one is writing.
        let side = if is_writing && typed.chars().count() > 28 {
            JustifyContent::FlexEnd
        } else {
            JustifyContent::FlexStart
        };
        if node.justify_content != side {
            node.justify_content = side;
        }
        if let Some(&child) = children.first()
            && let Ok((mut text, mut ink)) = texts.get_mut(child)
        {
            super::set_text(&mut text, shown);
            ink.set_if_neq(TextColor(color));
        }
    }
}

/// The color of a guild or of a role on a dark background.
fn word_color(color: u8) -> Color {
    TAB_COLORS
        .get(usize::from(color))
        .copied()
        .unwrap_or(TAB_COLORS[0])
}
