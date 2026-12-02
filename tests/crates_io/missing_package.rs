use crate::cargo_fixture::CargoFixture;

#[test]
fn rejects_missing_cargo_package() {
    let fixture = CargoFixture::package("example", "1.0.0", "");

    let output = fixture.publish("another-package", "1.0.0");

    assert_eq!(output.status.code(), Some(3));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Requested Cargo package was not found")
    );
}
