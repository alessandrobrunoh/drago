use drago_macros::command;

#[command(
    key = "invite",
    aliases = ["invita"],
    usage = "/invite Nome",
    help = "Invita qualcuno nel gruppo",
)]
pub struct Invite {}
