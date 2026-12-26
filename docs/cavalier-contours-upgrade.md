# cavalier_contours upgrade plan

## Current state

Both `cavalier_contours` and `cavalier_contours_ffi` are pinned to upstream
`master` commit `5268bea41b6877ffbffca0de1e71506f470c8d44` from 2026-10-21. It is the
0.9.0 release plus one fix.

The 0.9.0 release itself is not used because it splits an open channel offset
by exactly half its width into two polylines. Version 0.7.0 and the pinned
commit return one. `test_channel_offset_by_half_width_stays_connected` in
`test/test_boolean.py` covers this case.

The version of this package is independent of the upstream version; see
[SUPPORT.md](../SUPPORT.md#versioning).

## Upgrade sequence

1. Keep upstream versions deterministic. Upgrade both Rust crates to the same
   tag or full commit and update `Cargo.lock` in one isolated change.
2. Review the upstream changelog and the generated C header diff. Any changed
   C option struct, result ownership rule, error code, or function signature
   requires an explicit Python wrapper review.
3. Remove the strict `xfail` marker from every regression fixed by the upgrade.
4. Run all Python tests, Rust ABI tests, branch coverage, Ruff, Mypy, Clippy,
   rustfmt, and the Rust 1.88 MSRV check.
5. Build and install both wheel and sdist artifacts in clean environments.
   Run the hosted CPython/platform wheel matrix before merging.
6. Compare representative boolean, intersection, arc, shape-with-hole, and
   offset results against the previous dependency. Record intentional numeric
   or topology changes in `CHANGELOG.md`.

## Next dependency change

When upstream publishes a release containing the pinned commit, prefer the
crates.io versions so source builds do not need to fetch a Git repository:

```toml
cavalier_contours = "=<new-version>"
cavalier_contours_ffi = "=<same-new-version>"
```

Do not mix versions of the core and FFI crates.

## Merge gates

- No unexpected dependency changes in `Cargo.lock`.
- The repeated-position offset has finite area and length.
- Python branch coverage remains at least 90%.
- All Python and Rust tests pass in debug and release artifact builds.
- Rust 1.88 remains sufficient, or the support-policy change is documented.
- `THIRD_PARTY_NOTICES.md` matches the output of `cargo tree -e normal`.
- Wheel and sdist metadata, installation, and import checks pass.
- Hosted Linux, Windows, and macOS wheel jobs pass.

## Future upgrade monitoring

Check the upstream release page and changelog before each project release.
Test unreleased upstream commits in a non-blocking scheduled CI lane when they
contain geometry fixes relevant to this wrapper; production dependencies must
remain pinned to a reviewed tag or full commit.
