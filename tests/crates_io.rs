#[path = "support/workspace.rs"]
mod workspace;

#[path = "support/cargo_fixture.rs"]
mod cargo_fixture;

#[path = "crates_io/invalid_name.rs"]
mod invalid_name;

#[path = "crates_io/missing_manifest.rs"]
mod missing_manifest;

#[path = "crates_io/missing_package.rs"]
mod missing_package;

#[path = "crates_io/version_mismatch.rs"]
mod version_mismatch;

#[path = "crates_io/private_package.rs"]
mod private_package;

#[path = "crates_io/empty_registry_policy.rs"]
mod empty_registry_policy;

#[path = "crates_io/alternative_registry.rs"]
mod alternative_registry;

#[path = "crates_io/unavailable_registry.rs"]
mod unavailable_registry;

#[path = "crates_io/public_registry_policy.rs"]
mod public_registry_policy;

#[path = "crates_io/default_registry_policy.rs"]
mod default_registry_policy;
