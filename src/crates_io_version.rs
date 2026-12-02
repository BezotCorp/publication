use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct CratesIoVersion {
    #[serde(rename = "crate")]
    crate_name: String,
    num: String,
    yanked: bool,
    checksum: String,
}

impl CratesIoVersion {
    pub(crate) fn crate_name(&self) -> &str {
        &self.crate_name
    }

    pub(crate) fn num(&self) -> &str {
        &self.num
    }

    pub(crate) fn yanked(&self) -> bool {
        self.yanked
    }

    pub(crate) fn checksum(&self) -> &str {
        &self.checksum
    }
}
