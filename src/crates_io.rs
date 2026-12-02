use reqwest::{StatusCode, blocking::Client};
use semver::Version;

use crate::{
    crates_io_response::CratesIoResponse, destination_report::DestinationReport,
    publication_state::PublicationState,
};

pub(crate) struct CratesIo {
    client: Client,
}

impl CratesIo {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    pub(crate) fn validate_name(name: &str) -> Result<(), String> {
        if name.is_empty()
            || name.len() > 64
            || !name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(format!("Invalid crate name: {name}"));
        }

        Ok(())
    }

    pub(crate) fn check(&self, name: &str, version: &Version) -> Result<DestinationReport, String> {
        Self::validate_name(name)?;

        let destination = format!("crates.io:{name}");

        let response = self
            .client
            .get(format!("https://crates.io/api/v1/crates/{name}/{version}"))
            .send()
            .map_err(|error| error.to_string())?;

        match response.status() {
            StatusCode::NOT_FOUND => {
                return Ok(DestinationReport::new(
                    destination,
                    PublicationState::Absent,
                    Vec::new(),
                ));
            }
            StatusCode::OK => {}
            status => {
                return Err(format!("crates.io returned HTTP {status}"));
            }
        }

        let response: CratesIoResponse = response
            .json()
            .map_err(|error| format!("Invalid crates.io response: {error}"))?;

        let published = response.version();

        if published.crate_name() != name || published.num() != version.to_string() {
            return Err("crates.io returned an unexpected crate or version".into());
        }

        let (state, diagnostics) = if published.yanked() {
            (
                PublicationState::Invalid,
                vec!["Published version is yanked".into()],
            )
        } else {
            (PublicationState::Complete, Vec::new())
        };

        Ok(DestinationReport::new(destination, state, diagnostics))
    }
}
