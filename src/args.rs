use crate::flags::CatFileFlag;
use std::env;

use crate::command::Command;

pub struct Args {
    pub command: Command,
}

impl Args {
    pub fn parse() -> Self {
        let mut args = env::args().skip(1);

        let command = match args.next().as_deref() {
            Some("cat-file") => {
                let mut flag = None;
                while let Some(arg) = args.next() {
                    flag = match arg.as_str() {
                        "-p" => Some(CatFileFlag::P),
                        other => Some(CatFileFlag::Unknown(other.to_string())),
                    }
                }
                Command::CatFile { flag }
            }
            Some("hash-object") => Command::HashObject { flag: None },
            Some("init") => Command::Init,
            Some(other) => Command::Unknown(other.to_string()),
            None => Command::Unknown(String::new()),
        };

        Self { command }
    }
}
