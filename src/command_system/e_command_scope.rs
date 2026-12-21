#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) enum CommandScope {
    #[default]
    Global,
    Editor,
}

impl CommandScope {
    pub(crate) fn parse(value: &str) -> std::io::Result<Self> {
        match value {
            "global" => Ok(Self::Global),
            "editor" => Ok(Self::Editor),
            _ => Err(std::io::Error::other(format!(
                "Unknown shortcut context: {value}"
            ))),
        }
    }
}
