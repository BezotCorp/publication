use clap::Subcommand;

use crate::{check_arguments::CheckArguments, publish_arguments::PublishArguments};

#[derive(Subcommand)]
pub(crate) enum Command {
    Check(CheckArguments),
    Publish(PublishArguments),
}
