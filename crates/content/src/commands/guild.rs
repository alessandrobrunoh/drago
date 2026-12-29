use drago_macros::command;

/// Joins one of the two guilds of the siege test, or leaves it.
#[command(
    key = "gilda",
    usage = "/gilda lupi|corvi [recluta], /gilda esci",
    help = "Entra in una gilda di prova o la lascia",
    is_test = true
)]
pub struct Guild {}
