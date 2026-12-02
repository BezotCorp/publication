use crate::cargo_fixture::CargoFixture;

#[test]
fn rejects_private_cargo_package() {
    let fixture = CargoFixture::package("example", "1.0.0", "publish = false");

    let output = fixture.publish("example", "1.0.0");

    assert_eq!(output.status.code(), Some(3));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("Cargo package cannot be published to crates.io")
    );
}
