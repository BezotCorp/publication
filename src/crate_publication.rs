use std::process::Command;

use semver::Version;
use serde_json::Value;

use crate::{crates_io::CratesIo, http_client, process, publication_state::PublicationState};

pub(crate) struct CratePublication {
    name: String,
    version: Version,
}

impl CratePublication {
    pub(crate) fn new(name: String, version: Version) -> Result<Self, String> {
        CratesIo::validate_name(&name)?;

        let output = process::execute(Command::new("cargo").args([
            "metadata",
            "--locked",
            "--no-deps",
            "--format-version",
            "1",
        ]))?;

        let metadata: Value = serde_json::from_str(&output).map_err(|error| error.to_string())?;

        let packages = metadata["packages"]
            .as_array()
            .ok_or("Missing Cargo packages")?;

        let package = packages
            .iter()
            .find(|package| package["name"].as_str() == Some(&name))
            .ok_or("Requested Cargo package was not found")?;

        let declared = package["version"]
            .as_str()
            .ok_or("Missing Cargo package version")?;

        if declared != version.to_string() {
            return Err(format!("Cargo version {declared} does not match {version}"));
        }

        if package["publish"].as_array().is_some_and(|registries| {
            !registries
                .iter()
                .any(|registry| registry.as_str() == Some("crates-io"))
        }) {
            return Err("Cargo package cannot be published".into());
        }

        Ok(Self { name, version })
    }

    pub(crate) fn publish(&self) -> Result<(), String> {
        let registry = CratesIo::new(http_client::create()?);

        let report = registry.check(&self.name, &self.version)?;

        match report.state() {
            PublicationState::Complete => return Ok(()),
            PublicationState::Absent => {}
            _ => return Err("Existing crate publication is invalid".into()),
        }

        process::execute(
            Command::new("cargo")
                .args([
                    "publish",
                    "--locked",
                    "--registry",
                    "crates-io",
                    "--package",
                ])
                .arg(&self.name),
        )?;

        for attempt in 0..12 {
            let report = registry.check(&self.name, &self.version)?;

            match report.state() {
                PublicationState::Complete => return Ok(()),
                PublicationState::Absent => {}
                _ => return Err("Published crate is invalid".into()),
            }

            if attempt < 11 {
                std::thread::sleep(std::time::Duration::from_secs(5));
            }
        }

        Err("Crate publication could not be confirmed".into())
    }
}
