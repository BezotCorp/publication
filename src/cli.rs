use clap::Parser;

use crate::command::Command;

#[derive(Parser)]
#[command(name = "publication", version, about)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Command,
}

impl Cli {
    pub(crate) fn into_command(self) -> Command {
        self.command
    }
}
