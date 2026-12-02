use crate::cargo_fixture::CargoFixture;

#[test]
fn accepts_explicit_crates_io_publication_policy() {
    let fixture = CargoFixture::package("example", "1.0.0", "publish = [\"crates-io\"]");

    let output = fixture.publish("example", "1.0.0");

    assert_eq!(output.status.code(), Some(3));

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        stderr.contains("https://crates.io/api/v1/crates/example/1.0.0"),
        "{stderr}"
    );

    assert!(!String::from_utf8_lossy(&output.stdout).contains("publication_state=complete"));
}
