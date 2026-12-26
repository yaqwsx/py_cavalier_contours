# Changelog

All notable user-visible changes are documented here. The project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## 0.1.0 - 2026-12-26

First public release. Rust core: `cavalier_contours` commit
[`5268bea`](https://github.com/jbuckmccready/cavalier_contours/commit/5268bea41b6877ffbffca0de1e71506f470c8d44)
(upstream 0.9.0 plus one offset fix).

### Added

- `touching_loops` and `coincident_segments` options for `Polyline.offset()`.
- Production packaging metadata, installation and geometry documentation.
- Interactive examples for core polyline and shape operations.
- Wrappers for orientation, point queries, containment, intersection queries,
  arc linearization, start rotation, and shapes with holes.
- Deterministic native-resource cleanup through `close()` and context managers.
- Branch-coverage reporting and a 90% Python coverage gate.

### Changed

- The package is versioned independently of the Rust library. Each release
  records the Rust core it contains.
- Update the Rust core from 0.7.0. Polyline offsets are more robust for
  degenerate and heavily overlapping inputs.
- Remove `slice_join_eps` from `Polyline.offset()`, following upstream.
  `Shape.offset()` keeps it.

### Fixed

- Return finite offsets for polylines with repeated vertices.
- Build with current Cargo versions, which changed the build directory layout.
- Preserve every polyline returned by multi-result boolean and offset operations.
- Convert all native error statuses and null handles into Python exceptions.
- Reject non-finite geometry inputs and invalid numerical tolerances.
- Clean up partial native allocations when Python or FFI operations fail.
- Validate shape inputs and support sequence-compatible polyline insertion.
- Cover overlapping intersections, self-intersections, start rotation, boolean
  holes, copy/lifecycle behavior, and native ABI result extraction.
