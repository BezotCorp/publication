#[path = "support/execute.rs"]
mod support;

use support::execute;

#[test]
fn rejects_missing_destination() {
    let output = execute(&["check", "--version", "1.0.0"]);

    assert_eq!(output.status.code(), Some(3));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("At least one destination is required")
    );
}

#[test]
fn rejects_invalid_version() {
    let output = execute(&[
        "check",
        "--version",
        "invalid",
        "--github",
        "owner/repository",
    ]);

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn rejects_invalid_repository() {
    let output = execute(&["check", "--version", "1.0.0", "--github", "../repository"]);

    assert_eq!(output.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Expected a GitHub owner/repository"));
}

#[test]
fn rejects_invalid_crate_name() {
    let output = execute(&["check", "--version", "1.0.0", "--crates-io", "invalid/name"]);

    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn validates_all_destinations_before_network_access() {
    let output = execute(&[
        "check",
        "--version",
        "1.0.0",
        "--github",
        "owner/repository",
        "--crates-io",
        "invalid/name",
    ]);

    assert_eq!(output.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Invalid crate name"));
}

#[test]
fn rejects_duplicate_expected_assets() {
    let output = execute(&[
        "check",
        "--version",
        "1.0.0",
        "--github",
        "owner/repository",
        "--asset",
        "archive.tar.gz",
        "--asset",
        "archive.tar.gz",
    ]);

    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn rejects_github_policy_without_github_destination() {
    let output = execute(&[
        "check",
        "--version",
        "1.0.0",
        "--crates-io",
        "example",
        "--require-immutable",
    ]);

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn rejects_empty_tag() {
    let output = execute(&[
        "check",
        "--version",
        "1.0.0",
        "--github",
        "owner/repository",
        "--tag",
        "",
    ]);

    assert_eq!(output.status.code(), Some(3));
}
