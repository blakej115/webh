mod cli;
mod commands;

use clap::Parser;
use cli::Cli;
use cli::Command;

fn main() {
    let args = Cli::parse();

    match args.command {
        Command::Sync => commands::sync::run(),
    }
}
