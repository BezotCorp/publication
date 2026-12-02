use std::{path::PathBuf, process::Command};

use semver::Version;
use serde_json::Value;

use crate::{crates_io::CratesIo, process};

pub(crate) struct CargoPackage {
    name: String,
    version: Version,
    manifest: PathBuf,
    target_directory: PathBuf,
}

impl CargoPackage {
    pub(crate) fn discover(name: String, version: Version) -> Result<Self, String> {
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

        let mut matching = packages
            .iter()
            .filter(|package| package["name"].as_str() == Some(name.as_str()));

        let package = matching
            .next()
            .ok_or("Requested Cargo package was not found")?;

        if matching.next().is_some() {
            return Err("Ambiguous Cargo package".into());
        }

        let declared = package["version"]
            .as_str()
            .ok_or("Missing Cargo package version")?;

        if declared != version.to_string() {
            return Err(format!("Cargo version {declared} does not match {version}"));
        }

        match package.get("publish") {
            Some(Value::Null) => {}
            Some(Value::Array(registries))
                if registries.iter().all(Value::is_string)
                    && registries
                        .iter()
                        .any(|registry| registry.as_str() == Some("crates-io")) => {}
            Some(Value::Array(_)) => {
                return Err("Cargo package cannot be published to crates.io".into());
            }
            _ => {
                return Err("Invalid Cargo publication policy".into());
            }
        }

        let manifest = PathBuf::from(
            package["manifest_path"]
                .as_str()
                .ok_or("Missing Cargo manifest path")?,
        );

        let target_directory = PathBuf::from(
            metadata["target_directory"]
                .as_str()
                .ok_or("Missing Cargo target directory")?,
        );

        if !manifest.is_absolute() || !manifest.is_file() {
            return Err("Invalid Cargo manifest path".into());
        }

        if !target_directory.is_absolute() {
            return Err("Invalid Cargo target directory".into());
        }

        Ok(Self {
            name,
            version,
            manifest,
            target_directory,
        })
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn version(&self) -> &Version {
        &self.version
    }

    pub(crate) fn archive_path(&self) -> PathBuf {
        self.target_directory
            .join("package")
            .join(format!("{}-{}.crate", self.name, self.version))
    }

    fn command(&self, operation: &str) -> Command {
        let mut command = Command::new("cargo");

        command
            .args([
                operation,
                "--locked",
                "--registry",
                "crates-io",
                "--manifest-path",
            ])
            .arg(&self.manifest)
            .arg("--package")
            .arg(&self.name);

        command
    }

    pub(crate) fn prepare(&self) -> Result<(), String> {
        process::execute(&mut self.command("package"))?;
        Ok(())
    }

    pub(crate) fn publish(&self) -> Result<(), String> {
        process::execute(&mut self.command("publish"))?;
        Ok(())
    }

    pub(crate) fn verify_source(&self, expected: &str) -> Result<(), String> {
        let directory = self
            .manifest
            .parent()
            .ok_or("Missing Cargo package directory")?;

        let commit = process::execute(Command::new("git").current_dir(directory).args([
            "rev-parse",
            "--verify",
            "HEAD",
        ]))?;

        if !commit.trim().eq_ignore_ascii_case(expected) {
            return Err("Local Cargo source does not match release commit".into());
        }

        let status = process::execute(Command::new("git").current_dir(directory).args([
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ]))?;

        if !status.is_empty() {
            return Err("Combined publication requires a clean source repository".into());
        }

        Ok(())
    }
}
