use drago_macros::command;

/// Alone it goes back to the start, with a name it creates enemies.
#[command(
    key = "spawn",
    usage = "/spawn [nemico] [quanti]",
    help = "Ti riporta alla partenza, o crea dei nemici",
    is_test = true
)]
pub struct Spawn {}
