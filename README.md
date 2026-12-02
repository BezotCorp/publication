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

An already published, non-yanked version is treated as complete.
This does not currently establish byte-for-byte equivalence with
a locally generated crate package.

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

Inspection prints destination states and the aggregate
`publication_state` to standard output. Diagnostics are written
to standard error.

## Recovery

Repeat the publication command with the original source commit
and original artifacts.

Existing GitHub assets are reused only when their digests match.
Conflicting tags or assets cause publication to stop.

Publication across multiple destinations is not atomic.
A subsequent invocation can resume an interrupted publication.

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
