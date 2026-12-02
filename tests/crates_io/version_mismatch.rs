use crate::cargo_fixture::CargoFixture;

#[test]
fn rejects_mismatched_cargo_version() {
    let fixture = CargoFixture::package("example", "1.0.0", "");

    let output = fixture.publish("example", "2.0.0");

    assert_eq!(output.status.code(), Some(3));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("Cargo version 1.0.0 does not match 2.0.0")
    );
}
