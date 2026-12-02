use crate::{
    check_arguments::CheckArguments, crates_io::CratesIo, github::Github,
    github_policy::GithubPolicy, http_client, publication_report::PublicationReport,
};

pub(crate) fn execute(arguments: CheckArguments) -> Result<PublicationReport, String> {
    if arguments.github().is_none() && arguments.crates_io().is_none() {
        return Err("At least one destination is required".into());
    }

    let policy = GithubPolicy::new(
        arguments.require_immutable(),
        arguments.allow_prerelease(),
        arguments.assets().to_vec(),
    );

    let default_tag = arguments.version().to_string();
    let tag = arguments.tag().unwrap_or(&default_tag);

    if let Some(repository) = arguments.github() {
        Github::validate_repository(repository)?;
        Github::validate_policy(&policy)?;
        Github::validate_tag(tag)?;
    }

    if let Some(name) = arguments.crates_io() {
        CratesIo::validate_name(name)?;
    }

    let mut destinations = Vec::new();

    if let Some(repository) = arguments.github() {
        destinations.push(Github::new(repository)?.check(tag, &policy)?);
    }

    if let Some(name) = arguments.crates_io() {
        destinations.push(CratesIo::new(http_client::create()?).check(name, arguments.version())?);
    }

    PublicationReport::new(destinations)
}
