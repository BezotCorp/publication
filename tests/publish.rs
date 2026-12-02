#[path = "support/execute.rs"]
mod support;

use support::execute;

#[test]
fn rejects_missing_destination() {
    let output = execute(&["publish", "--version", "1.0.0"]);

    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn rejects_missing_version() {
    let output = execute(&["publish", "--github", "owner/repository"]);

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn rejects_missing_source_commit() {
    let output = execute(&[
        "publish",
        "--version",
        "1.0.0",
        "--github",
        "owner/repository",
    ]);

    assert_eq!(output.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&output.stderr).contains("requires --commit"));
}

#[test]
fn rejects_missing_artifact() {
    let output = execute(&[
        "publish",
        "--version",
        "1.0.0",
        "--github",
        "owner/repository",
        "--asset",
        "nonexistent-publication-artifact.bin",
    ]);

    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn rejects_github_policy_without_github() {
    let output = execute(&[
        "publish",
        "--version",
        "1.0.0",
        "--crates-io",
        "bezotcorp-publication",
        "--require-immutable",
    ]);

    assert_eq!(output.status.code(), Some(2));
}
