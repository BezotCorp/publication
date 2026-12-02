# Publication

Secure and reliable artifact publication.

Publication is a command-line tool for inspecting and publishing
versioned artifacts to GitHub Releases and crates.io.

It does not select release versions, build application binaries,
deploy applications, or manage infrastructure.

## Installation

```sh
cargo install bezotcorp-publication --locked
```

GitHub operations require the GitHub CLI (`gh`) and authenticated
write access to the destination repository.

Publishing Rust crates requires Cargo and valid crates.io
publication credentials.

## Inspect a publication

```sh
publication check \
  --version 1.0.0 \
  --github owner/repository \
  --asset application.tar.gz \
  --asset SHA256SUMS.txt \
  --require-immutable
```

Check a Rust crate:

```sh
publication check \
  --version 1.0.0 \
  --crates-io example
```

Both destinations can be requested in the same command.

GitHub checks inspect draft releases as well as published releases.
Write access is required to avoid incorrectly reporting hidden
drafts as absent.

When expected asset names are supplied, the remote asset set must
match those names. Uploaded assets must expose SHA-256 digests.

A check confirms remote publication state. It does not establish
that remote artifacts match a particular local build.

## Publish artifacts

```sh
publication publish \
  --version 1.0.0 \
  --github owner/repository \
  --commit "$RELEASE_COMMIT" \
  --notes release-notes.md \
  --asset application.tar.gz \
  --asset SHA256SUMS.txt \
  --require-immutable
```

The default release tag is the supplied version. Use `--tag` to
select another tag.

GitHub publication:

- Validates the destination and source commit.
- Rejects an existing tag pointing to a different commit.
- Creates a draft when the release does not exist.
- Verifies existing assets before resuming an interrupted release.
- Uploads missing assets without overwriting existing assets.
- Compares remote SHA-256 digests against local artifact digests.
- Verifies the draft before finalizing it.
- Verifies the published release again after finalization.

Mutable releases are supported by default. Use
`--require-immutable` when immutable releases are required.

An invalid release is never silently replaced or deleted.

## Publish a Rust crate

```sh
publication publish \
  --version 1.0.0 \
  --crates-io example
```

Run this command from the Cargo project or workspace containing
the requested package.

Publication verifies the declared package version and publication
eligibility, invokes Cargo with the locked dependency graph and
explicitly selects crates.io.

Publication prepares the Cargo package before publishing to any
requested destination and records its SHA-256 checksum.

An existing crate version is accepted only if it is not yanked
and its registry checksum matches the prepared package.

Cargo remains responsible for uploading the crate. Cargo may
regenerate the archive during publication, so the prepared
checksum is an expected checksum, not a guarantee of the bytes
that Cargo will send.

Publication confirms the registry checksum after the upload and
verifies that the local archive has not changed. A mismatch is
reported as an error. It cannot undo a crate version already
accepted by crates.io.

If Cargo reports an error, Publication inspects the registry
before reporting failure. Temporary connection errors, server
errors and rate limits during reconciliation are retried.
Invalid registry responses and checksum conflicts are rejected.

The `check` command validates the remote checksum format but does
not compare it against a local package. Byte-for-byte comparison
is performed by the `publish` command.

When GitHub and crates.io are requested together, the local Cargo
package must belong to a clean Git repository whose HEAD matches
the requested release commit.

All requested destinations are inspected before remote mutation.
This preflight does not reserve a remote version or prevent
concurrent changes.

## Publication states

| State      | Meaning                                                   |
| ---------- | --------------------------------------------------------- |
| `absent`   | No matching publication exists.                           |
| `partial`  | A recoverable draft or incomplete destination set exists. |
| `complete` | All requested destinations satisfy their checks.          |
| `invalid`  | A publication violates the requested policy.              |

## Exit codes

| Code | Meaning                                          |
| ---- | ------------------------------------------------ |
| `0`  | Publication complete.                            |
| `1`  | Publication absent or partial during inspection. |
| `2`  | Invalid command-line arguments.                  |
| `3`  | Invalid publication or operational failure.      |

Successful inspection and publication print destination states
and the aggregate `publication_state` to standard output. Diagnostics are written
to standard error.

## Recovery

Repeat the publication command with the original source commit
and original artifacts.

Existing GitHub assets are reused only when their digests match.
Conflicting tags or assets cause publication to stop.

Publication across multiple destinations is not atomic.
GitHub is published before crates.io after both destinations
have passed preflight.

Repeat the command with the original source, artifacts and
Cargo toolchain to resume an interrupted publication.

Recovery requires reproducing the original crate archive.
If the archive cannot be reproduced, Publication refuses to
confirm the existing crate version.

A failed command does not imply that no remote mutation occurred.
Inspect the destinations before attempting recovery.

## Development

```sh
./scripts/local/bootstrap.sh
./scripts/tests/test-integration.sh
```

Integration tests execute the actual publication binary.
GitHub publication scenarios use isolated temporary directories
and a stateful substitute for the GitHub CLI.

## License

Apache License 2.0.
