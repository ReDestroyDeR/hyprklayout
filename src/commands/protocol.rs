use std::fmt::Display;

pub enum IPCCommand {
    SwitchLayout { device: Device, cmd: SwitchCommand },
}

impl IPCCommand {
    pub fn into_bytes(self) -> Vec<u8> {
        let str = format!("{self}");
        str.into_bytes()
    }
}

impl Display for IPCCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IPCCommand::SwitchLayout { device, cmd } => {
                write!(f, "/switchxkblayout {device} {cmd}")
            }
        }
    }
}

pub enum Device {
    All,
    Current,
    Id(String),
}

impl Display for Device {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Device::All => "all",
            Device::Current => "current",
            Device::Id(id) => id.as_str(),
        })
    }
}

impl From<String> for Device {
    fn from(value: String) -> Self {
        match value.to_ascii_lowercase().as_str() {
            "all" => Self::All,
            "current" => Self::Current,
            _ => Self::Id(value),
        }
    }
}

pub enum SwitchCommand {
    Next,
    ID(u64),
}

impl Display for SwitchCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SwitchCommand::Next => f.write_str("next"),
            SwitchCommand::ID(id) => f.write_str(&id.to_string()),
        }
    }
}
