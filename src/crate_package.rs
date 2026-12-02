use std::path::PathBuf;

use crate::{cargo_package::CargoPackage, sha256};

pub(crate) struct CratePackage {
    path: PathBuf,
    checksum: String,
}

impl CratePackage {
    pub(crate) fn prepare(package: &CargoPackage) -> Result<Self, String> {
        package.prepare()?;

        let path = package.archive_path();
        let checksum = sha256::fingerprint(&path)?;

        Ok(Self { path, checksum })
    }

    pub(crate) fn checksum(&self) -> &str {
        &self.checksum
    }

    pub(crate) fn verify(&self) -> Result<(), String> {
        if sha256::fingerprint(&self.path)? != self.checksum {
            return Err(format!(
                "Prepared crate package changed: {}",
                self.path.display()
            ));
        }

        Ok(())
    }
}
