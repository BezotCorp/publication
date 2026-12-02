use crate::cargo_fixture::CargoFixture;

#[test]
fn rejects_missing_cargo_manifest() {
    let fixture = CargoFixture::new();

    let output = fixture.publish("example", "1.0.0");

    assert_eq!(output.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Cargo.toml"));
}
