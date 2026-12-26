/// Something to write in the chat after a `/`. The key is the word to write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandDef {
    /// Other words that do the same.
    pub aliases: &'static [&'static str],
    /// How to write it, with what can follow in square brackets.
    pub usage: &'static str,
    pub help: &'static str,
    /// Only to try the game: a server must allow it, or it does nothing.
    pub is_test: bool,
}

impl CommandDef {
    pub(crate) const PLAIN: Self = Self {
        aliases: &[],
        usage: "",
        help: "",
        is_test: false,
    };

    pub(crate) const fn check(&self) {
        assert!(!self.help.is_empty(), "the help is empty");
        assert!(
            !self.usage.is_empty() && self.usage.as_bytes()[0] == b'/',
            "the usage must start with `/`"
        );
    }
}
