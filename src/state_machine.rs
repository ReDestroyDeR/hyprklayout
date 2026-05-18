use std::{
    fs::File,
    io::{Read, Write},
    time::SystemTime,
};

use anyhow::Context;

use crate::{Config, commands};

const STATE_FILE: &str = "/tmp/hyprklayout.state";

#[derive(Debug, PartialEq, Default, Clone)]
pub struct LayoutSwitch {
    current_layout: u64,
    previous_layout: u64,
    last_switch: u128,
    n_inputs: u64,
}

impl LayoutSwitch {
    const SIZE: usize = size_of::<LayoutSwitch>();

    pub fn load() -> anyhow::Result<Self> {
        let mut buf: [u8; LayoutSwitch::SIZE] = [0; LayoutSwitch::SIZE];
        let mut file = File::open(STATE_FILE).with_context(|| "LayoutSwitch::load")?;
        file.read_exact(&mut buf)
            .with_context(|| "LayoutSwitch::load::file.read")?;
        Ok(Self::from(buf))
    }

    pub fn save(self) -> anyhow::Result<()> {
        let mut buf: [u8; LayoutSwitch::SIZE] = self.into();
        let mut file = File::create(STATE_FILE).with_context(|| "LayoutSwitch::save")?;
        file.write_all(&mut buf)?;
        Ok(())
    }

    pub fn next(&mut self, cfg: &Config) -> commands::protocol::SwitchCommand {
        let now = LayoutSwitch::ts();
        let diff = now.saturating_sub(self.last_switch);

        let next = if diff < cfg.timeout_ms {
            let mut occupied = vec![false; cfg.n_layouts];
            occupied[self.current_layout as usize] = true;
            occupied[self.previous_layout as usize] = true;
            occupied
                .into_iter()
                .enumerate()
                .filter(|(_, oc)| !oc)
                .next()
                .map(|(idx, _)| commands::protocol::SwitchCommand::ID(idx as u64))
                .unwrap_or(commands::protocol::SwitchCommand::Next)
        } else {
            commands::protocol::SwitchCommand::ID(self.previous_layout)
        };

        self.previous_layout = self.current_layout;
        self.current_layout = match next {
            commands::protocol::SwitchCommand::Next => {
                self.current_layout.checked_add(1).unwrap_or(0) % cfg.n_layouts as u64
            }
            commands::protocol::SwitchCommand::ID(id) => id,
        };
        self.last_switch = now;

        next
    }

    fn ts() -> u128 {
        SystemTime::UNIX_EPOCH
            .elapsed()
            .expect("Failed to get timestamp")
            .as_millis()
    }
}

impl From<[u8; LayoutSwitch::SIZE]> for LayoutSwitch {
    fn from(bytes: [u8; LayoutSwitch::SIZE]) -> Self {
        let mut c = [0u8; size_of::<u64>()];
        let mut p = [0u8; size_of::<u64>()];
        let mut l = [0u8; size_of::<u128>()];
        let mut n = [0u8; size_of::<u64>()];

        for i in 0..size_of::<u64>() {
            let j = i % size_of::<u64>();
            c[j] = bytes[i];
        }
        for i in size_of::<u64>()..(2 * size_of::<u64>()) {
            let j = i % size_of::<u64>();
            p[j] = bytes[i];
        }
        for i in (2 * size_of::<u64>())..(4 * size_of::<u64>()) {
            let j = i % (size_of::<u64>() * 2);
            l[j] = bytes[i];
        }
        for i in (4 * size_of::<u64>())..(5 * size_of::<u64>()) {
            let j = i % (size_of::<u64>());
            n[j] = bytes[i];
        }

        LayoutSwitch {
            current_layout: u64::from_le_bytes(c),
            previous_layout: u64::from_le_bytes(p),
            last_switch: u128::from_le_bytes(l),
            n_inputs: u64::from_le_bytes(n),
        }
    }
}

impl Into<[u8; LayoutSwitch::SIZE]> for LayoutSwitch {
    fn into(self) -> [u8; LayoutSwitch::SIZE] {
        let mut buf = [0u8; LayoutSwitch::SIZE];
        let c = self.current_layout.to_le_bytes();
        let p = self.previous_layout.to_le_bytes();
        let l = self.last_switch.to_le_bytes();
        let n = self.n_inputs.to_le_bytes();

        for i in 0..size_of::<u64>() {
            buf[i] = c[i % size_of::<u64>()];
        }
        for i in size_of::<u64>()..(2 * size_of::<u64>()) {
            buf[i] = p[i % size_of::<u64>()];
        }
        for i in (2 * size_of::<u64>())..(4 * size_of::<u64>()) {
            buf[i] = l[i % (size_of::<u64>() * 2)];
        }
        for i in (4 * size_of::<u64>())..(5 * size_of::<u64>()) {
            buf[i] = n[i % (size_of::<u64>())];
        }

        buf
    }
}

#[test]
fn serde() {
    let init = LayoutSwitch {
        current_layout: 1024 + 1,
        previous_layout: 64,
        last_switch: 2048 + 128,
        n_inputs: 32 + 6,
    };

    let buf: [u8; LayoutSwitch::SIZE] = init.clone().into();
    let read = LayoutSwitch::from(buf);

    assert_eq!(init, read);
}
