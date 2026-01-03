use crate::flags::{CatFileFlag, HashObjectFlag};
use std::fs;

pub enum Command {
    CatFile { flag: Option<CatFileFlag> },
    Init,
    HashObject { flag: Option<HashObjectFlag> },
    Unknown(String),
}

impl Command {
    pub fn run(&self) {
        match self {
            Command::CatFile { flag } => match flag {
                Some(CatFileFlag::P) => {
                    println!("P!")
                }
                Some(CatFileFlag::Unknown(f)) => {
                    println!("Unknown cat-file flag: {}", f);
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
            Command::HashObject { flag } => match flag {
                Some(HashObjectFlag::W) => {
                    println!("H!")
                }
                Some(HashObjectFlag::Unknown(f)) => {
                    println!("Unknown hash-object flag: {}", f)
                }
                None => {
                    println!("No flag provided for hash-object!")
                }
            },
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
