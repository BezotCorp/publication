use crate::cargo_fixture::CargoFixture;

#[test]
fn rejects_package_restricted_to_another_registry() {
    let fixture = CargoFixture::package("example", "1.0.0", "publish = [\"private\"]");

    let output = fixture.publish("example", "1.0.0");

    assert_eq!(output.status.code(), Some(3));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("Cargo package cannot be published to crates.io")
    );
}
