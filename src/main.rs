use crate::args::Args;

mod args;
mod command;
mod flags;

fn main() {
    let args = Args::parse();
    args.command.run();
}
