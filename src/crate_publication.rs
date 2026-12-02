use std::{thread, time::Duration};

use semver::Version;

use crate::{
    cargo_package::CargoPackage, crate_package::CratePackage, crates_io::CratesIo,
    destination_report::DestinationReport, http_client, publication_state::PublicationState,
    registry_error::RegistryError,
};

pub(crate) struct CratePublication {
    cargo: CargoPackage,
    registry: CratesIo,
    package: CratePackage,
}

impl CratePublication {
    pub(crate) fn prepare(
        name: String,
        version: Version,
        commit: Option<&str>,
    ) -> Result<Self, String> {
        let cargo = CargoPackage::discover(name, version)?;

        if let Some(commit) = commit {
            cargo.verify_source(commit)?;
        }

        let registry = CratesIo::new(http_client::create()?);

        let initial = registry.check(cargo.name(), cargo.version())?;

        if initial.state() == PublicationState::Invalid {
            return Err(Self::invalid(&initial));
        }

        let package = CratePackage::prepare(&cargo)?;

        if let Some(commit) = commit {
            cargo.verify_source(commit)?;
        }

        let publication = Self {
            cargo,
            registry,
            package,
        };

        publication.preflight()?;

        Ok(publication)
    }

    fn inspect(&self) -> Result<DestinationReport, RegistryError> {
        self.registry.check_integrity(
            self.cargo.name(),
            self.cargo.version(),
            Some(self.package.checksum()),
        )
    }

    fn invalid(report: &DestinationReport) -> String {
        format!(
            "Invalid crate publication: {}",
            report.diagnostics().join("; ")
        )
    }

    pub(crate) fn preflight(&self) -> Result<DestinationReport, String> {
        self.package.verify()?;

        let report = self.inspect()?;

        match report.state() {
            PublicationState::Complete | PublicationState::Absent => Ok(report),
            _ => Err(Self::invalid(&report)),
        }
    }

    pub(crate) fn publish(&self, commit: Option<&str>) -> Result<DestinationReport, String> {
        if let Some(commit) = commit {
            self.cargo.verify_source(commit)?;
        }

        let report = self.preflight()?;

        if report.state() == PublicationState::Complete {
            return Ok(report);
        }

        self.package.verify()?;

        let publication = self.cargo.publish();

        let mut last_observation = "Published version is not visible".to_owned();

        for attempt in 0..12 {
            match self.inspect() {
                Ok(report) => match report.state() {
                    PublicationState::Complete => {
                        self.package.verify()?;

                        if let Some(commit) = commit {
                            self.cargo.verify_source(commit)?;
                        }

                        return Ok(report);
                    }
                    PublicationState::Absent => {
                        last_observation = "Published version is not visible".into();
                    }
                    _ => return Err(Self::invalid(&report)),
                },
                Err(RegistryError::Temporary(error)) => {
                    last_observation = error;
                }
                Err(RegistryError::Invalid(error)) => {
                    return Err(error);
                }
            }

            if attempt < 11 {
                thread::sleep(Duration::from_secs(5));
            }
        }

        match publication {
            Ok(()) => Err(format!(
                "Crate publication could not be confirmed: {last_observation}"
            )),
            Err(error) => Err(format!(
                "Crate publication failed and could not be confirmed: \
                 {error}; last registry observation: {last_observation}"
            )),
        }
    }
}
