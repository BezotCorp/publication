use std::path::{Path, PathBuf};

use clap::Args;
use semver::Version;

#[derive(Args)]
pub(crate) struct PublishArguments {
    #[arg(long)]
    version: Version,

    #[arg(long)]
    github: Option<String>,

    #[arg(long)]
    crates_io: Option<String>,

    #[arg(long, requires = "github")]
    tag: Option<String>,

    #[arg(long, requires = "github")]
    commit: Option<String>,

    #[arg(long, requires = "github")]
    notes: Option<PathBuf>,

    #[arg(long, requires = "github")]
    asset: Vec<PathBuf>,

    #[arg(long, requires = "github")]
    require_immutable: bool,
}

impl PublishArguments {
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

    pub(crate) fn commit(&self) -> Option<&str> {
        self.commit.as_deref()
    }

    pub(crate) fn notes(&self) -> Option<&Path> {
        self.notes.as_deref()
    }

    pub(crate) fn assets(&self) -> &[PathBuf] {
        &self.asset
    }

    pub(crate) fn require_immutable(&self) -> bool {
        self.require_immutable
    }
}
