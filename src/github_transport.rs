use std::process::Command;

use serde::de::DeserializeOwned;

use crate::process;

pub(crate) fn command() -> Command {
    let mut command = Command::new("gh");

    command
        .env("GH_HOST", "github.com")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1");

    command
}

pub(crate) fn api<T: DeserializeOwned>(repository: &str, endpoint: &str) -> Result<T, String> {
    let output = process::execute(
        command()
            .arg("api")
            .args(["--hostname", "github.com"])
            .arg(format!("repos/{repository}/{endpoint}").trim_end_matches('/')),
    )?;

    serde_json::from_str(&output).map_err(|error| error.to_string())
}

pub(crate) fn paginate<T: DeserializeOwned>(
    repository: &str,
    endpoint: &str,
) -> Result<Vec<T>, String> {
    let output = process::execute(
        command()
            .args(["api", "--paginate", "--slurp"])
            .args(["--hostname", "github.com"])
            .arg(format!("repos/{repository}/{endpoint}")),
    )?;

    let pages: Vec<Vec<T>> = serde_json::from_str(&output).map_err(|error| error.to_string())?;

    if pages.is_empty() {
        return Err("Missing GitHub response pages".into());
    }

    Ok(pages.into_iter().flatten().collect())
}
