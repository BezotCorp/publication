#![cfg(unix)]

#[path = "support/github_fixture.rs"]
mod github_fixture;

use github_fixture::GithubFixture;

#[test]
fn reports_absent_release() {
    let fixture = GithubFixture::new("absent");
    let output = fixture.check();

    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("publication_state=absent"));
}

#[test]
fn reports_partial_release() {
    let fixture = GithubFixture::new("draft");
    let output = fixture.check();

    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("publication_state=partial"));
}

#[test]
fn publishes_absent_release() {
    let fixture = GithubFixture::new("absent");
    let output = fixture.publish();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    assert_eq!(fixture.state(), "complete");
    assert!(fixture.check().status.success());

    let calls = fixture.calls();

    assert_eq!(calls.matches("release create").count(), 1);
    assert_eq!(calls.matches("release upload").count(), 1);
    assert_eq!(calls.matches("release edit").count(), 1);
}

#[test]
fn resumes_existing_draft() {
    let fixture = GithubFixture::new("draft");
    let output = fixture.publish();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    assert_eq!(fixture.state(), "complete");
    assert!(!fixture.calls().contains("release create"));
}

#[test]
fn resumes_after_failed_upload() {
    let fixture = GithubFixture::new("absent");

    fixture.enable("upload-failure");

    assert_eq!(fixture.publish().status.code(), Some(3));
    assert_eq!(fixture.state(), "draft");

    fixture.disable("upload-failure");

    assert!(fixture.publish().status.success());
    assert_eq!(fixture.state(), "complete");
    assert_eq!(fixture.calls().matches("release create").count(), 1);
}

#[test]
fn resumes_without_reuploading_existing_asset() {
    let fixture = GithubFixture::new("absent");

    fixture.enable("finalization-failure");

    assert_eq!(fixture.publish().status.code(), Some(3));
    assert_eq!(fixture.state(), "draft");

    fixture.disable("finalization-failure");

    assert!(fixture.publish().status.success());
    assert_eq!(fixture.state(), "complete");

    assert_eq!(fixture.calls().matches("release upload").count(), 1);
}

#[test]
fn repeated_publication_is_idempotent() {
    let fixture = GithubFixture::new("absent");

    assert!(fixture.publish().status.success());
    assert!(fixture.publish().status.success());

    let calls = fixture.calls();

    assert_eq!(calls.matches("release create").count(), 1);
    assert_eq!(calls.matches("release upload").count(), 1);
    assert_eq!(calls.matches("release edit").count(), 1);
}

#[test]
fn rejects_wrong_existing_tag_before_publication() {
    let fixture = GithubFixture::new("absent");
    fixture.enable("wrong-tag");

    assert_eq!(fixture.publish().status.code(), Some(3));
    assert_eq!(fixture.state(), "absent");
    assert!(!fixture.calls().contains("release create"));
}

#[test]
fn rejects_existing_asset_with_wrong_digest() {
    let fixture = GithubFixture::new("draft");
    fixture.enable("wrong-digest");

    assert_eq!(fixture.publish().status.code(), Some(3));
    assert_eq!(fixture.state(), "draft");
    assert!(!fixture.calls().contains("release upload"));
    assert!(!fixture.calls().contains("release edit"));
}

#[test]
fn rejects_unexpected_release_asset() {
    let fixture = GithubFixture::new("draft");
    fixture.enable("unexpected-asset");

    assert_eq!(fixture.check().status.code(), Some(3));
    assert_eq!(fixture.publish().status.code(), Some(3));
    assert_eq!(fixture.state(), "draft");
    assert!(!fixture.calls().contains("release edit"));
}

#[test]
fn rejects_incomplete_published_release() {
    let fixture = GithubFixture::new("complete");

    assert_eq!(fixture.check().status.code(), Some(3));
    assert_eq!(fixture.publish().status.code(), Some(3));
    assert!(!fixture.calls().contains("release upload"));
}

#[test]
fn rejects_mutable_release_when_immutability_is_required() {
    let fixture = GithubFixture::new("mutable");
    fixture.enable("uploaded");

    assert_eq!(fixture.check().status.code(), Some(3));
}

#[test]
fn accepts_mutable_release_without_immutable_policy() {
    let fixture = GithubFixture::new("mutable");
    fixture.enable("uploaded");

    let output = fixture.execute(&[
        "check",
        "--version",
        "1.0.0",
        "--github",
        "test/repository",
        "--asset",
        "artifact.bin",
    ]);

    assert!(output.status.success());
}

#[test]
fn refuses_to_infer_absence_without_write_access() {
    let fixture = GithubFixture::new("absent");
    fixture.enable("read-only");

    assert_eq!(fixture.check().status.code(), Some(3));
    assert_eq!(fixture.publish().status.code(), Some(3));
    assert!(!fixture.calls().contains("release create"));
}

#[test]
fn api_failure_is_not_reported_as_absence() {
    let fixture = GithubFixture::new("absent");
    fixture.enable("api-failure");

    let output = fixture.check();

    assert_eq!(output.status.code(), Some(3));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("publication_state=absent"));

    assert_eq!(fixture.publish().status.code(), Some(3));
    assert_eq!(fixture.state(), "absent");
}
