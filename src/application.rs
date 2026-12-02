use std::process::ExitCode;

use clap::Parser;

use crate::{
    check, cli::Cli, command::Command, publication_report::PublicationReport,
    publication_state::PublicationState, publish,
};

fn report(result: Result<PublicationReport, String>) -> ExitCode {
    match result {
        Ok(report) => {
            for destination in report.destinations() {
                println!("{}={}", destination.destination(), destination.state());

                for diagnostic in destination.diagnostics() {
                    eprintln!("{}: {diagnostic}", destination.destination());
                }
            }

            println!("publication_state={}", report.state());

            match report.state() {
                PublicationState::Complete => ExitCode::SUCCESS,
                PublicationState::Absent | PublicationState::Partial => ExitCode::from(1),
                PublicationState::Invalid => ExitCode::from(3),
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(3)
        }
    }
}

pub(crate) fn execute() -> ExitCode {
    match Cli::parse().into_command() {
        Command::Check(arguments) => report(check::execute(arguments)),
        Command::Publish(arguments) => report(publish::execute(arguments)),
    }
}
