use crate::cargo_fixture::CargoFixture;

#[test]
fn registry_failure_is_not_reported_as_absence() {
    let fixture = CargoFixture::new();

    let output = fixture.execute(&["check", "--version", "1.0.0", "--crates-io", "example"]);

    assert_eq!(output.status.code(), Some(3));

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(!stdout.contains("publication_state=absent"));
    assert!(!stdout.contains("publication_state=complete"));
    assert!(!output.stderr.is_empty());
}
