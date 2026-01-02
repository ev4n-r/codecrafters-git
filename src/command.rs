use crate::flags::CatFileFlag;
use std::fs;

pub enum Command {
    CatFile { flag: Option<CatFileFlag> },
    Init,
    Unknown(String),
}

impl Command {
    pub fn run(&self) {
        match self {
            Command::CatFile { flag } => match flag {
                Some(CatFileFlag::P) => {
                    println!("P!")
                }
                Some(CatFileFlag::Unknown(other)) => {
                    println!("Unknown cat-file flag: {}", other);
                }
                None => {
                    println!("No flag provided for cat-files!")
                }
            },
            Command::Init => {
                fs::create_dir(".git").unwrap();
                fs::create_dir(".git/objects").unwrap();
                fs::create_dir(".git/refs").unwrap();
                fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
                println!("Initialized git directory")
            }
            Command::Unknown(cmd) => {
                if cmd.is_empty() {
                    println!("No arguments provided!");
                } else {
                    println!("unknown command: {}", cmd);
                }
            }
        }
    }
}
