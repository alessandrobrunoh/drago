use drago_macros::command;

#[command(
    key = "aiuto",
    aliases = ["help"],
    usage = "/aiuto",
    help = "Elenca i comandi",
)]
pub struct Help {}
