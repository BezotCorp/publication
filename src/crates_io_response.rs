use serde::Deserialize;

use crate::crates_io_version::CratesIoVersion;

#[derive(Deserialize)]
pub(crate) struct CratesIoResponse {
    version: CratesIoVersion,
}

impl CratesIoResponse {
    pub(crate) fn version(&self) -> &CratesIoVersion {
        &self.version
    }
}
