use drago_macros::command;

/// What the siege test needs: a side to fight for, and a way to start over
/// without waiting for anything.
#[command(
    key = "assedio",
    usage = "/assedio lupi|corvi [recluta], /assedio esci|kit|vai|reset",
    help = "Prova l'assedio: schieramento, equipaggiamento, viaggio e ripristino",
    is_test = true
)]
pub struct Siege {}
