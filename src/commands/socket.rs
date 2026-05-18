use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
};

use crate::{Config, commands::protocol::IPCCommand};

/// Drop it immidiately after issuing command
pub struct CommandsSocket {
    stream: UnixStream,
}

impl CommandsSocket {
    const FILE: &str = ".socket.sock";

    pub fn aquire(cfg: &Config) -> anyhow::Result<Self> {
        let path = cfg.socket_path(CommandsSocket::FILE);

        let stream = UnixStream::connect(path)?;

        Ok(CommandsSocket { stream })
    }

    pub fn send(mut self, cmd: IPCCommand) -> anyhow::Result<String> {
        let data = cmd.into_bytes();
        self.stream.write_all(&data)?;
        let mut response = String::new();
        self.stream.read_to_string(&mut response)?;
        Ok(response)
    }
}
