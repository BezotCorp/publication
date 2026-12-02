use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct GithubAsset {
    name: String,
    state: String,
    digest: Option<String>,
}

impl GithubAsset {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn state(&self) -> &str {
        &self.state
    }

    pub(crate) fn digest(&self) -> Option<&str> {
        self.digest.as_deref()
    }

    pub(crate) fn is_uploaded(&self) -> bool {
        self.state == "uploaded"
    }
}
