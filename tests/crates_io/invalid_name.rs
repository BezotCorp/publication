use crate::cargo_fixture::CargoFixture;

#[test]
fn rejects_invalid_crate_name() {
    let fixture = CargoFixture::new();

    let output = fixture.publish("invalid/name", "1.0.0");

    assert_eq!(output.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Invalid crate name"));
}
