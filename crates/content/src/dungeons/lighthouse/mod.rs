use drago_macros::dungeon;

pub mod archive;
pub mod cisterns;
pub mod gallery;
pub mod lamp_room;
pub mod stairwell;

/// Dark but for its braziers. The light is a help and a danger. One goes up from
/// the cellars to the lamp.
///
/// In its maps every `5` is a brazier. `,` are planks, `.` wet stone.
#[dungeon(
    key = "lighthouse",
    name = "Il Faro Spento",
    hint = "Chi sta nella luce vede. E viene visto.",
    floors = [Cisterns, Stairwell, Archive, Gallery, LampRoom],
    boss = GreatMoth,
    arena = 13.0,
)]
pub struct Lighthouse {}
