# Changelog

All notable changes to `carp-cli` (Python bindings, `packages/carp-python`) will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

For changes across the whole workspace, see the [root changelog](../../CHANGELOG.md).

## [Unreleased]

### Added

- `Client.deployment_counts(study_id)` for aggregate deployment status counts.
- `Client.data_uploads(study_id)` for study-level data stream and measurement upload totals.
- `Client.data_stream_status(deployment)` for per-stream sequence counts and open/closed state.
- `original_name` filter argument on `Client.files(study_id, original_name=None, query=None)`.

### Changed

- Raised minimum supported Python version from 3.9 to 3.11 (`abi3-py311`, `requires-python = ">=3.11"`).
- `Client.create_export(...)` now returns the queued export dictionary instead of `None`, and raises `ValueError` when more than one deployment ID is passed (matching CAWS 2.7).
- `Client.download_file(study_id, file_id, to=None)` now fetches single-file metadata via `GET /api/studies/{study-id}/files/{id}` instead of listing every file in the study.

### Fixed

- Inherited `carp-client` wire-format fixes for CAWS 2.7 and `carp.core` 1.3 (`ApiVersion` string serialization, `NamespacedId` dotted-string serialization, `snake_case` `Export` and `StudyFile` decoding, `isDeployed` participant fields, and empty `DELETE` responses).

## [0.2.1] - 2026-08-18

### Added

- Initial PyPI release of `carp-cli` (imported as `carp`): PyO3/maturin Python bindings over `carp-client` with shared CLI OAuth2 sessions, study/participant/deployment/data-stream/export/file methods, and `to_pandas()` DataFrame conversion.

[unreleased]: https://github.com/carp-dk/carp-cli/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/carp-dk/carp-cli/releases/tag/v0.2.1
