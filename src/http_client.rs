use std::time::Duration;

use reqwest::{blocking::Client, redirect::Policy};

pub(crate) fn create() -> Result<Client, String> {
    Client::builder()
        .user_agent(concat!(
            "bezotcorp-publication/",
            env!("CARGO_PKG_VERSION"),
            " (https://github.com/BezotCorp/publication)"
        ))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .redirect(Policy::none())
        .build()
        .map_err(|error| error.to_string())
}
