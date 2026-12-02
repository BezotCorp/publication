use std::process::{Command, Output};

use super::workspace::Workspace;

pub(crate) struct CargoFixture {
    workspace: Workspace,
}

impl CargoFixture {
    pub(crate) fn new() -> Self {
        let workspace = Workspace::new();

        workspace.write(".cargo/config.toml", "[net]\noffline = true\n");

        Self { workspace }
    }

    pub(crate) fn package(name: &str, version: &str, publication_policy: &str) -> Self {
        let fixture = Self::new();

        fixture.workspace.write(
            "Cargo.toml",
            &format!(
                "[package]\n\
                 name = \"{name}\"\n\
                 version = \"{version}\"\n\
                 edition = \"2024\"\n\
                 {publication_policy}\n\
                 [workspace]\n"
            ),
        );

        fixture.workspace.write("src/main.rs", "fn main() {}\n");

        let output = Command::new("cargo")
            .current_dir(fixture.workspace.root())
            .args(["generate-lockfile", "--offline"])
            .output()
            .expect("Generate fixture lockfile");

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        fixture
    }

    pub(crate) fn execute(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_publication"))
            .current_dir(self.workspace.root())
            .args(arguments)
            .env("CARGO_NET_OFFLINE", "true")
            .env_remove("CARGO_REGISTRY_TOKEN")
            .env_remove("CARGO_REGISTRIES_CRATES_IO_TOKEN")
            .env("HTTPS_PROXY", "http://127.0.0.1:0")
            .env("HTTP_PROXY", "http://127.0.0.1:0")
            .env("ALL_PROXY", "http://127.0.0.1:0")
            .env("https_proxy", "http://127.0.0.1:0")
            .env("http_proxy", "http://127.0.0.1:0")
            .env("all_proxy", "http://127.0.0.1:0")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .output()
            .expect("Execute publication")
    }

    pub(crate) fn publish(&self, name: &str, version: &str) -> Output {
        self.execute(&["publish", "--version", version, "--crates-io", name])
    }
}
