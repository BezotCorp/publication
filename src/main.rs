mod application;
mod artifact;
mod cargo_package;
mod check;
mod check_arguments;
mod cli;
mod command;
mod crate_package;
mod crate_publication;
mod crates_io;
mod crates_io_response;
mod crates_io_version;
mod destination_report;
mod github;
mod github_asset;
mod github_policy;
mod github_publication;
mod github_release;
mod github_transport;
mod http_client;
mod process;
mod publication_report;
mod publication_state;
mod publish;
mod publish_arguments;
mod registry_error;
mod sha256;

fn main() -> std::process::ExitCode {
    application::execute()
}
