use drago_macros::npc;

/// Brings into a dungeon at once, to try them all without looking for a portal.
/// It must leave the city before the game opens to everybody.
#[npc(
    key = "dungeon_guide",
    name = "Caronte",
    trade = "Porta nei dungeon, per prova",
    is_free = true,
    opens_dungeons = true
)]
pub struct DungeonGuide {}
