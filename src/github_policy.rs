pub(crate) struct GithubPolicy {
    require_immutable: bool,
    allow_prerelease: bool,
    expected_assets: Vec<String>,
}

impl GithubPolicy {
    pub(crate) fn new(
        require_immutable: bool,
        allow_prerelease: bool,
        expected_assets: Vec<String>,
    ) -> Self {
        Self {
            require_immutable,
            allow_prerelease,
            expected_assets,
        }
    }

    pub(crate) fn require_immutable(&self) -> bool {
        self.require_immutable
    }

    pub(crate) fn allow_prerelease(&self) -> bool {
        self.allow_prerelease
    }

    pub(crate) fn expected_assets(&self) -> &[String] {
        &self.expected_assets
    }
}
