use std::collections::HashSet;

use crate::{
    artifact::Artifact, crate_publication::CratePublication, github_publication::GithubPublication,
    publish_arguments::PublishArguments,
};

pub(crate) fn execute(arguments: PublishArguments) -> Result<(), String> {
    if arguments.github().is_none() && arguments.crates_io().is_none() {
        return Err("At least one destination is required".into());
    }

    let mut names = HashSet::new();
    let mut artifacts = Vec::new();

    for path in arguments.assets() {
        let artifact = Artifact::read(path)?;

        if !names.insert(artifact.name().to_owned()) {
            return Err(format!("Duplicate artifact: {}", artifact.name()));
        }

        artifacts.push(artifact);
    }

    let github = if let Some(repository) = arguments.github() {
        let commit = arguments
            .commit()
            .ok_or("GitHub publication requires --commit")?;

        let notes = arguments
            .notes()
            .ok_or("GitHub publication requires --notes")?;

        if !notes.is_file() {
            return Err("Release notes file was not found".into());
        }

        let publication = GithubPublication::new(
            repository.to_owned(),
            arguments
                .tag()
                .map(str::to_owned)
                .unwrap_or_else(|| arguments.version().to_string()),
            commit.to_owned(),
            arguments.require_immutable(),
        )?;

        Some((publication, notes))
    } else {
        None
    };

    let crate_publication = arguments
        .crates_io()
        .map(|name| CratePublication::new(name.to_owned(), arguments.version().clone()))
        .transpose()?;

    if let Some((publication, notes)) = github {
        publication.publish(&artifacts, notes)?;
    }

    if let Some(publication) = crate_publication {
        publication.publish()?;
    }

    Ok(())
}
