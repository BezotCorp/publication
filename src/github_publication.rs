use std::{collections::HashSet, path::Path};

use serde_json::Value;

use crate::destination_report::DestinationReport;

use crate::{
    artifact::Artifact, github::Github, github_asset::GithubAsset, github_policy::GithubPolicy,
    github_release::GithubRelease, github_transport, process, publication_state::PublicationState,
};

pub(crate) struct GithubPublication {
    github: Github,
    tag: String,
    commit: String,
    require_immutable: bool,
}

impl GithubPublication {
    pub(crate) fn new(
        repository: String,
        tag: String,
        commit: String,
        require_immutable: bool,
    ) -> Result<Self, String> {
        Github::validate_tag(&tag)?;

        if commit.len() != 40 || !commit.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("Expected a complete Git commit SHA".into());
        }

        Ok(Self {
            github: Github::new(&repository)?,
            tag,
            commit: commit.to_ascii_lowercase(),
            require_immutable,
        })
    }

    fn api(&self, endpoint: &str) -> Result<Value, String> {
        github_transport::api(self.github.repository(), endpoint)
    }

    fn verify_commit(&self) -> Result<(), String> {
        let commit = self.api(&format!("commits/{}", self.commit))?;

        if commit["sha"].as_str() != Some(self.commit.as_str()) {
            return Err("Remote commit does not match".into());
        }

        Ok(())
    }

    fn verify_tag(&self, allow_absent: bool) -> Result<(), String> {
        let reference = format!("refs/tags/{}", self.tag);

        let references: Vec<Value> =
            github_transport::paginate(self.github.repository(), "git/matching-refs/tags/")?;

        let mut matching = references
            .iter()
            .filter(|value| value["ref"].as_str() == Some(reference.as_str()));

        let Some(tag) = matching.next() else {
            if allow_absent {
                return Ok(());
            }

            return Err("Release tag was not found".into());
        };

        if matching.next().is_some() {
            return Err("Duplicate remote tag".into());
        }

        let mut object = tag["object"].clone();
        let mut visited = HashSet::new();

        loop {
            let sha = object["sha"].as_str().ok_or("Missing tag object SHA")?;

            if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err("Invalid tag object SHA".into());
            }

            match object["type"].as_str() {
                Some("commit") => {
                    if sha != self.commit {
                        return Err("Release tag does not match source commit".into());
                    }

                    return Ok(());
                }
                Some("tag") => {
                    if !visited.insert(sha.to_owned()) || visited.len() > 32 {
                        return Err("Invalid annotated tag chain".into());
                    }

                    let annotated = self.api(&format!("git/tags/{sha}"))?;

                    if annotated["sha"].as_str() != Some(sha) {
                        return Err("Unexpected annotated tag identity".into());
                    }

                    object = annotated["object"].clone();
                }
                _ => {
                    return Err("Invalid tag object type".into());
                }
            }
        }
    }

    fn policy(&self, artifacts: &[Artifact]) -> GithubPolicy {
        GithubPolicy::new(
            self.require_immutable,
            false,
            artifacts
                .iter()
                .map(|artifact| artifact.name().to_owned())
                .collect(),
        )
    }

    fn verify_assets(
        &self,
        release: &GithubRelease,
        artifacts: &[Artifact],
        allow_missing: bool,
    ) -> Result<HashSet<String>, String> {
        let assets = self.github.assets(release)?;
        let policy = self.policy(artifacts);

        let report = self.github.evaluate(release, &assets, &policy);

        if report.state() == PublicationState::Invalid {
            return Err(report.diagnostics().join("; "));
        }

        let mut verified = HashSet::new();

        for asset in &assets {
            let artifact = artifacts
                .iter()
                .find(|artifact| artifact.name() == asset.name())
                .ok_or_else(|| format!("Unexpected release asset: {}", asset.name()))?;

            Self::verify_asset(asset, artifact)?;
            verified.insert(asset.name().to_owned());
        }

        if !allow_missing && verified.len() != artifacts.len() {
            return Err("Release assets are incomplete".into());
        }

        Ok(verified)
    }

    fn verify_asset(asset: &GithubAsset, artifact: &Artifact) -> Result<(), String> {
        let expected = format!("sha256:{}", artifact.digest());

        if !asset.is_uploaded() || asset.digest() != Some(expected.as_str()) {
            return Err(format!(
                "Release asset integrity mismatch: {}",
                artifact.name()
            ));
        }

        Ok(())
    }

    fn verify_source(&self, release: &GithubRelease) -> Result<(), String> {
        if release.draft() && release.target_commitish() != self.commit {
            return Err("Draft source commit does not match".into());
        }

        self.verify_tag(release.draft())
    }

    pub(crate) fn preflight(&self, artifacts: &[Artifact]) -> Result<(), String> {
        self.github.verify_access()?;
        self.verify_commit()?;

        Github::validate_policy(&self.policy(artifacts))?;

        for artifact in artifacts {
            artifact.verify()?;
        }

        if let Some(release) = self.github.release(&self.tag)? {
            self.verify_source(&release)?;
            self.verify_assets(&release, artifacts, release.draft())?;

            if !release.draft() {
                return Ok(());
            }
        }

        if self.require_immutable
            && self.api("immutable-releases")?["enabled"].as_bool() != Some(true)
        {
            return Err("Repository immutable releases are not enabled".into());
        }

        self.verify_tag(true)
    }

    pub(crate) fn publish(
        &self,
        artifacts: &[Artifact],
        notes: &Path,
    ) -> Result<DestinationReport, String> {
        self.github.verify_access()?;
        self.verify_commit()?;

        let policy = self.policy(artifacts);
        Github::validate_policy(&policy)?;

        for artifact in artifacts {
            artifact.verify()?;
        }

        let existing = self.github.release(&self.tag)?;

        if let Some(release) = &existing {
            self.verify_source(release)?;

            if !release.draft() {
                self.verify_assets(release, artifacts, false)?;

                return Ok(DestinationReport::new(
                    format!("github:{}", self.github.repository()),
                    PublicationState::Complete,
                    Vec::new(),
                ));
            }
        }

        if self.require_immutable
            && self.api("immutable-releases")?["enabled"].as_bool() != Some(true)
        {
            return Err("Repository immutable releases are not enabled".into());
        }

        self.verify_tag(true)?;

        let release = match existing {
            Some(release) => release,
            None => {
                process::execute(
                    github_transport::command()
                        .args(["release", "create"])
                        .arg(&self.tag)
                        .args(["--repo", self.github.repository()])
                        .args(["--target", &self.commit])
                        .arg("--draft")
                        .arg("--notes-file")
                        .arg(notes),
                )?;

                self.github
                    .release(&self.tag)?
                    .ok_or("Created release was not found")?
            }
        };

        if !release.draft() {
            return Err("Expected a draft release before uploading".into());
        }

        self.verify_source(&release)?;

        let existing = self.verify_assets(&release, artifacts, true)?;

        for artifact in artifacts {
            if existing.contains(artifact.name()) {
                continue;
            }

            artifact.verify()?;

            process::execute(
                github_transport::command()
                    .args(["release", "upload"])
                    .arg(&self.tag)
                    .arg(artifact.path())
                    .args(["--repo", self.github.repository()]),
            )?;

            artifact.verify()?;
        }

        let current = self
            .github
            .release(&self.tag)?
            .ok_or("Draft release disappeared")?;

        if current.id() != release.id() || !current.draft() {
            return Err("Draft release changed".into());
        }

        self.verify_source(&current)?;
        self.verify_assets(&current, artifacts, false)?;

        process::execute(
            github_transport::command()
                .args(["release", "edit"])
                .arg(&self.tag)
                .args(["--repo", self.github.repository()])
                .arg("--draft=false"),
        )?;

        let published = self
            .github
            .release(&self.tag)?
            .ok_or("Published release was not found")?;

        if published.id() != release.id() || published.draft() {
            return Err("Release finalization failed".into());
        }

        self.verify_source(&published)?;
        self.verify_assets(&published, artifacts, false)?;

        Ok(DestinationReport::new(
            format!("github:{}", self.github.repository()),
            PublicationState::Complete,
            Vec::new(),
        ))
    }
}
