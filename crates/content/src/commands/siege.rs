use drago_macros::command;

/// What the siege test needs to start over without waiting for anything.
#[command(
    key = "assedio",
    usage = "/assedio kit|vai|reset",
    help = "Dà l'equipaggiamento, porta al territorio o lo riporta all'inizio",
    is_test = true
)]
pub struct Siege {}
