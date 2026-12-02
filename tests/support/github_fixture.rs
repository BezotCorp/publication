#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

const COMMIT: &str = "0123456789012345678901234567890123456789";

pub(crate) struct GithubFixture {
    root: PathBuf,
}

impl GithubFixture {
    pub(crate) fn new(state: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "publication-github-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));

        fs::create_dir(&root).expect("Create fixture directory");

        let executable = root.join("gh");

        fs::write(&executable, include_str!("../fixtures/github.sh"))
            .expect("Write GitHub substitute");

        fs::set_permissions(&executable, fs::Permissions::from_mode(0o700))
            .expect("Set executable permissions");

        fs::write(root.join("state"), state).expect("Initialize release state");

        fs::write(root.join("notes.md"), "Release notes\n").expect("Write release notes");

        fs::write(root.join("artifact.bin"), b"abc").expect("Write artifact");

        Self { root }
    }

    pub(crate) fn execute(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_publication"))
            .args(arguments)
            .current_dir(&self.root)
            .env_clear()
            .env("PATH", &self.root)
            .env("HOME", &self.root)
            .env("PUBLICATION_FIXTURE", &self.root)
            .output()
            .expect("Execute publication")
    }

    pub(crate) fn check(&self) -> Output {
        self.execute(&[
            "check",
            "--version",
            "1.0.0",
            "--github",
            "test/repository",
            "--require-immutable",
            "--asset",
            "artifact.bin",
        ])
    }

    pub(crate) fn publish(&self) -> Output {
        self.execute(&[
            "publish",
            "--version",
            "1.0.0",
            "--github",
            "test/repository",
            "--require-immutable",
            "--commit",
            COMMIT,
            "--notes",
            "notes.md",
            "--asset",
            "artifact.bin",
        ])
    }

    pub(crate) fn state(&self) -> String {
        fs::read_to_string(self.root.join("state")).expect("Read release state")
    }

    pub(crate) fn calls(&self) -> String {
        fs::read_to_string(self.root.join("calls")).expect("Read GitHub calls")
    }

    pub(crate) fn enable(&self, flag: &str) {
        fs::write(self.root.join(flag), "").expect("Enable fixture flag");
    }

    pub(crate) fn disable(&self, flag: &str) {
        fs::remove_file(self.root.join(flag)).expect("Disable fixture flag");
    }
}

impl Drop for GithubFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
