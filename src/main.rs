use std::{
    env::{self},
    fs::File,
};

use anyhow::Context;

use crate::commands::{
    protocol::{Device, IPCCommand},
    socket::CommandsSocket,
};

const XGD_ENV: &str = "XDG_RUNTIME_DIR";
const HIS_ENV: &str = "HYPRLAND_INSTANCE_SIGNATURE";

mod commands;
mod state_machine;

pub struct Config {
    pub keyboard: Device,
    pub timeout_ms: u128,
    pub n_layouts: usize,
    xgd: String,
    his: String,
}

impl Config {
    pub fn resolve() -> anyhow::Result<Self> {
        let args: Vec<String> = env::args().collect();
        if args.len() != 4 {
            // - 2 for or
            let spaces = " ".repeat((args[0].len() - 2).max(0));
            eprintln!(
                "Usage: {} <keyboard-name> <timeout-ms> <kb_layout>",
                args[0]
            );
            eprintln!("       {}or <all>", spaces);
            eprintln!("       {}or <current>", spaces);
            std::process::exit(1);
        }

        let keyboard = Device::from(args[1].clone());
        let timeout_ms_str = &args[2];
        let kb_layout = &args[3];
        let xgd = env::var(XGD_ENV)?;
        let his = env::var(HIS_ENV)?;

        let timeout_ms =
            u128::from_str_radix(timeout_ms_str, 10).with_context(|| "parsing timeout_ms")?;
        let n_layouts = kb_layout.split(',').count();

        Ok(Self {
            keyboard,
            timeout_ms,
            n_layouts,
            xgd,
            his,
        })
    }

    pub fn socket_path(&self, sock: &str) -> String {
        format!("{}/hypr/{}/{sock}", self.xgd, self.his)
    }
}

const LOCK_FILE: &str = "/tmp/hyprklayout.lock";

fn main() -> anyhow::Result<()> {
    let lock = File::create(LOCK_FILE).with_context(|| "open lock file")?;
    lock.lock()
        .with_context(|| format!("aquire lock on {}", LOCK_FILE))?;

    let cfg = Config::resolve()?;
    let mut last = state_machine::LayoutSwitch::load()
        .inspect_err(|e| eprintln!("Failed to load last. Maybe first run? {e:?}"))
        .unwrap_or_default();
    let switch_cmd = last.next(&cfg);

    let cmd_result = {
        let commands = CommandsSocket::aquire(&cfg)?;
        commands.send(IPCCommand::SwitchLayout {
            device: cfg.keyboard,
            cmd: switch_cmd,
        })?
    };

    println!("{}", cmd_result);

    last.save()?;

    Ok(())
}
