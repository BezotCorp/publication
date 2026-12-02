use std::collections::HashSet;

use serde_json::Value;

use crate::{
    destination_report::DestinationReport, github_asset::GithubAsset, github_policy::GithubPolicy,
    github_release::GithubRelease, github_transport, publication_state::PublicationState,
};

pub(crate) struct Github {
    repository: String,
}

impl Github {
    pub(crate) fn new(repository: &str) -> Result<Self, String> {
        Self::validate_repository(repository)?;

        Ok(Self {
            repository: repository.to_owned(),
        })
    }

    pub(crate) fn repository(&self) -> &str {
        &self.repository
    }

    pub(crate) fn validate_repository(repository: &str) -> Result<(), String> {
        let parts: Vec<_> = repository.split('/').collect();

        if parts.len() != 2
            || parts.iter().any(|part| {
                part.is_empty()
                    || *part == "."
                    || *part == ".."
                    || !part.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
                    })
            })
        {
            return Err("Expected a GitHub owner/repository".into());
        }

        Ok(())
    }

    pub(crate) fn validate_tag(tag: &str) -> Result<(), String> {
        if tag.trim().is_empty() {
            return Err("Release tag must not be empty".into());
        }

        if tag.starts_with('-')
            || tag.starts_with('/')
            || tag.ends_with('/')
            || tag.ends_with('.')
            || tag.contains("..")
            || tag.contains("@{")
            || tag.contains("//")
            || tag == "@"
            || tag
                .split('/')
                .any(|part| part.starts_with('.') || part.ends_with(".lock"))
            || tag.chars().any(|character| {
                character.is_control()
                    || character.is_whitespace()
                    || matches!(character, '~' | '^' | ':' | '?' | '*' | '[' | '\\')
            })
        {
            return Err("Invalid release tag".into());
        }

        Ok(())
    }

    pub(crate) fn validate_policy(policy: &GithubPolicy) -> Result<(), String> {
        let mut names = HashSet::new();

        for name in policy.expected_assets() {
            if name.is_empty()
                || name == "."
                || name == ".."
                || name.starts_with('-')
                || name.contains('/')
                || name.contains('\\')
                || name.contains('#')
                || name.chars().any(char::is_control)
                || !names.insert(name)
            {
                return Err(format!("Invalid or duplicate asset: {name}"));
            }
        }

        Ok(())
    }

    pub(crate) fn verify_access(&self) -> Result<(), String> {
        let repository: Value = github_transport::api(&self.repository, "")?;

        let name = repository["full_name"]
            .as_str()
            .ok_or("Missing GitHub repository identity")?;

        if !name.eq_ignore_ascii_case(&self.repository) {
            return Err("Unexpected GitHub repository".into());
        }

        if repository["permissions"]["push"].as_bool() != Some(true) {
            return Err("GitHub write access is required to inspect drafts".into());
        }

        Ok(())
    }

    pub(crate) fn release(&self, tag: &str) -> Result<Option<GithubRelease>, String> {
        Self::validate_tag(tag)?;

        let releases: Vec<GithubRelease> =
            github_transport::paginate(&self.repository, "releases?per_page=100")?;

        let mut matching = None;

        for release in releases {
            if release.tag_name() == tag && matching.replace(release).is_some() {
                return Err("Duplicate matching releases".into());
            }
        }

        Ok(matching)
    }

    pub(crate) fn assets(&self, release: &GithubRelease) -> Result<Vec<GithubAsset>, String> {
        github_transport::paginate(
            &self.repository,
            &format!("releases/{}/assets?per_page=100", release.id()),
        )
    }

    pub(crate) fn evaluate(
        &self,
        release: &GithubRelease,
        assets: &[GithubAsset],
        policy: &GithubPolicy,
    ) -> DestinationReport {
        let mut diagnostics = Vec::new();
        let mut invalid = false;
        let mut incomplete = false;
        let mut names = HashSet::new();

        if release.draft() {
            diagnostics.push("Release is a draft".into());
        }

        if release.prerelease() && !policy.allow_prerelease() {
            invalid = true;
            diagnostics.push("Prerelease is not allowed".into());
        }

        if policy.require_immutable() && !release.draft() && release.immutable() != Some(true) {
            invalid = true;
            diagnostics.push("Release immutability is not confirmed".into());
        }

        for asset in assets {
            if !names.insert(asset.name()) {
                invalid = true;
                diagnostics.push(format!("Duplicate release asset: {}", asset.name()));
            }

            if !policy.expected_assets().is_empty()
                && !policy
                    .expected_assets()
                    .iter()
                    .any(|name| name == asset.name())
            {
                invalid = true;
                diagnostics.push(format!("Unexpected release asset: {}", asset.name()));
            }

            if !asset.is_uploaded() {
                invalid = true;
                diagnostics.push(format!(
                    "Asset is not fully uploaded: {} ({})",
                    asset.name(),
                    asset.state()
                ));
            }

            if asset.is_uploaded()
                && !asset.digest().is_some_and(|digest| {
                    digest.strip_prefix("sha256:").is_some_and(|hash| {
                        hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
                    })
                })
            {
                invalid = true;
                diagnostics.push(format!("Missing or invalid asset digest: {}", asset.name()));
            }
        }

        for expected in policy.expected_assets() {
            if !names.contains(expected.as_str()) {
                incomplete = true;
                diagnostics.push(format!("Missing release asset: {expected}"));
            }
        }

        if incomplete && !release.draft() {
            invalid = true;
            diagnostics.push("Published release is incomplete".into());
        }

        let state = if invalid {
            PublicationState::Invalid
        } else if release.draft() {
            PublicationState::Partial
        } else {
            PublicationState::Complete
        };

        DestinationReport::new(format!("github:{}", self.repository), state, diagnostics)
    }

    pub(crate) fn check(
        &self,
        tag: &str,
        policy: &GithubPolicy,
    ) -> Result<DestinationReport, String> {
        Self::validate_tag(tag)?;
        Self::validate_policy(policy)?;
        self.verify_access()?;

        let Some(release) = self.release(tag)? else {
            return Ok(DestinationReport::new(
                format!("github:{}", self.repository),
                PublicationState::Absent,
                Vec::new(),
            ));
        };

        let assets = self.assets(&release)?;

        Ok(self.evaluate(&release, &assets, policy))
    }
}
