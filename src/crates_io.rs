use reqwest::{StatusCode, blocking::Client};
use semver::Version;

use crate::{registry_error::RegistryError, sha256};

use crate::{
    crates_io_response::CratesIoResponse, crates_io_version::CratesIoVersion,
    destination_report::DestinationReport, publication_state::PublicationState,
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

    fn lookup(
        &self,
        name: &str,
        version: &Version,
    ) -> Result<Option<CratesIoResponse>, RegistryError> {
        Self::validate_name(name).map_err(RegistryError::Invalid)?;

        let response = self
            .client
            .get(format!("https://crates.io/api/v1/crates/{name}/{version}"))
            .send()
            .map_err(|error| {
                let message = error.to_string();

                if error.is_timeout() || error.is_connect() {
                    RegistryError::Temporary(message)
                } else {
                    RegistryError::Invalid(message)
                }
            })?;

        match response.status() {
            StatusCode::NOT_FOUND => return Ok(None),
            StatusCode::OK => {}
            status
                if status.is_server_error()
                    || status == StatusCode::TOO_MANY_REQUESTS
                    || status == StatusCode::REQUEST_TIMEOUT =>
            {
                return Err(RegistryError::Temporary(format!(
                    "crates.io returned HTTP {status}"
                )));
            }
            status => {
                return Err(RegistryError::Invalid(format!(
                    "crates.io returned HTTP {status}"
                )));
            }
        }

        let response: CratesIoResponse = response.json().map_err(|error| {
            RegistryError::Invalid(format!("Invalid crates.io response: {error}"))
        })?;

        let published = response.version();

        if published.crate_name() != name || published.num() != version.to_string() {
            return Err(RegistryError::Invalid(
                "crates.io returned an unexpected crate or version".into(),
            ));
        }

        Ok(Some(response))
    }

    fn evaluate(
        name: &str,
        published: &CratesIoVersion,
        expected_checksum: Option<&str>,
    ) -> DestinationReport {
        let mut diagnostics = Vec::new();

        if published.yanked() {
            diagnostics.push("Published version is yanked".into());
        }

        let checksum = published.checksum();

        if !sha256::is_valid(checksum) {
            diagnostics.push("Invalid published crate checksum".into());
        }

        if let Some(expected) = expected_checksum
            && !checksum.eq_ignore_ascii_case(expected)
        {
            diagnostics.push(format!(
                "Crate checksum mismatch: expected {expected}, received {checksum}"
            ));
        }

        let state = if diagnostics.is_empty() {
            PublicationState::Complete
        } else {
            PublicationState::Invalid
        };

        DestinationReport::new(format!("crates.io:{name}"), state, diagnostics)
    }

    pub(crate) fn check(&self, name: &str, version: &Version) -> Result<DestinationReport, String> {
        self.check_integrity(name, version, None)
            .map_err(String::from)
    }

    pub(crate) fn check_integrity(
        &self,
        name: &str,
        version: &Version,
        expected_checksum: Option<&str>,
    ) -> Result<DestinationReport, RegistryError> {
        let Some(response) = self.lookup(name, version)? else {
            return Ok(DestinationReport::new(
                format!("crates.io:{name}"),
                PublicationState::Absent,
                Vec::new(),
            ));
        };

        Ok(Self::evaluate(name, response.version(), expected_checksum))
    }
}
