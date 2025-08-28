mod cli;
mod commands;

use clap::Parser;
use cli::Cli;
use cli::Command;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Sfile { source, dest } => commands::sfile::run(source, dest),
        Command::Sfolder { source, dest } => commands::sfolder::run(source, dest),
        Command::Mfile { source, dest } => commands::mfile::run(source, dest),
        Command::Mfolder { source, dest } => commands::mfolder::run(source, dest),
    }
}
