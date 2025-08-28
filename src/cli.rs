use clap::{Parser, Subcommand};

#[derive(Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Sfile {
        #[arg(required = true)]
        source: String,
        
        #[arg(required = true)]
        dest: String,
    },
    Sfolder {
        #[arg(required = true)]
        source: String,
        
        #[arg(required = true)]
        dest: String,
    },
    Mfile {
        #[arg(required = true)]
        source: String,
        
        #[arg(required = true)]
        dest: String,
    },
    Mfolder {
        #[arg(required = true)]
        source: String,
        
        #[arg(required = true)]
        dest: String,
    },
}
