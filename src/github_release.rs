use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct GithubRelease {
    id: u64,
    tag_name: String,
    target_commitish: String,
    draft: bool,
    prerelease: bool,
    immutable: Option<bool>,
}

impl GithubRelease {
    pub(crate) fn id(&self) -> u64 {
        self.id
    }

    pub(crate) fn tag_name(&self) -> &str {
        &self.tag_name
    }

    pub(crate) fn target_commitish(&self) -> &str {
        &self.target_commitish
    }

    pub(crate) fn draft(&self) -> bool {
        self.draft
    }

    pub(crate) fn prerelease(&self) -> bool {
        self.prerelease
    }

    pub(crate) fn immutable(&self) -> Option<bool> {
        self.immutable
    }
}
