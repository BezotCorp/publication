use clap::Args;
use semver::Version;

#[derive(Args)]
pub(crate) struct CheckArguments {
    #[arg(long)]
    version: Version,

    #[arg(long)]
    github: Option<String>,

    #[arg(long)]
    crates_io: Option<String>,

    #[arg(long, requires = "github")]
    tag: Option<String>,

    #[arg(long, requires = "github")]
    require_immutable: bool,

    #[arg(long, requires = "github")]
    allow_prerelease: bool,

    #[arg(long, requires = "github")]
    asset: Vec<String>,
}

impl CheckArguments {
    pub(crate) fn version(&self) -> &Version {
        &self.version
    }

    pub(crate) fn github(&self) -> Option<&str> {
        self.github.as_deref()
    }

    pub(crate) fn crates_io(&self) -> Option<&str> {
        self.crates_io.as_deref()
    }

    pub(crate) fn tag(&self) -> Option<&str> {
        self.tag.as_deref()
    }

    pub(crate) fn require_immutable(&self) -> bool {
        self.require_immutable
    }

    pub(crate) fn allow_prerelease(&self) -> bool {
        self.allow_prerelease
    }

    pub(crate) fn assets(&self) -> &[String] {
        &self.asset
    }
}
