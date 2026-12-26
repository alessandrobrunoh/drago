use drago_macros::command;

#[command(
    key = "leave",
    aliases = ["esci"],
    usage = "/leave",
    help = "Lascia il gruppo",
)]
pub struct Leave {}
