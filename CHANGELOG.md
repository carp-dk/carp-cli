# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `carp data uploads <study>` and `carp data status <deployment>` CLI commands, backed by `CarpClient::study_data_uploads` and `CarpClient::data_stream_status` (`DataStreamServiceRequest.GetDataStreamsStatus`) and exposed in the Python bindings (`carp-cli`).
- `carp-client` endpoints and DTOs for CAWS 2.7 / `carp.core` 1.3:
  - `study_deployment_counts` (`GET /api/studies/{study-id}/participantGroup/counts`, also exposed in Python).
  - `create_anonymous_participants_export` (`POST /api/studies/{study-id}/exports/anonymous-participants`).
  - `upload_file` and `delete_file` for study files.
  - `get_protocol`, `protocol_versions`, and `owner_protocols` (`ProtocolServiceRequest.GetBy`, `GetVersionHistoryFor`, `GetAllForOwner`).
  - `ParticipantSortBy::InvitedOn` and paged `ParticipantGroupStatus` (`total` and `ParticipantGroupAccount`).
- `carp-protocol` modeling and Studio form support for CAMS 3.x / `carp_core` 3.0 types: `HealthService`, `PolarDevice`, Polar sampling configurations, CAMS 3.x weather/air-quality API key fields, `OneTimeTrigger`, `NoOpTrigger`, `AppLifecycleTrigger`, `RecurrentScheduledTrigger` end/remember fields, `VideoUserTask`, `RPFormStep` flags, and additional survey answer formats.
- Vendored `triplog.json` study protocol fixture and refreshed protocol round-trip corpus from `carp_study_app_configurations` (`edee736`).
- Homebrew tap publishing script (`.github/homebrew/tap.sh`) and contributor guide (`.github/CONTRIBUTING.md`).

### Changed

- `carp files download` and `CarpClient::download_file` now stream directly from `GET /api/studies/{study-id}/files/{id}/download` instead of making an extra metadata lookup first.
- `carp export create --deployment` now accepts at most one deployment ID, matching CAWS 2.7 (export either the whole study or a single deployment).
- Studio device, measure, sampling, and trigger forms now use direct text entry instead of vocabulary pickers.
- Minimum supported Python version for `carp-cli` wheels raised from 3.9 to 3.11 (`abi3-py311`).

### Removed

- `carp-catalog` crate, `carp protocol sync`, `carp protocol catalog`, the Studio Catalog tab, and the `GITHUB_TOKEN` runtime requirement.
- `carp data statistics`, `CarpClient::deployment_statistics`, and `DeploymentStatistics` / `DeploymentStatistic`, whose backing `/api/deployment-service/statistics` endpoint is disabled in CAWS 2.7 (replaced by `carp data uploads` and `carp data status`).

### Fixed

- Serialize `ApiVersion` as `"<major>.<minor>"` strings (accepting `{ major, minor }` objects on read) and set `ProtocolService` / `DataStreamService` API versions to `1.1`, matching `carp.core-kotlin` 1.3.0.
- Serialize `NamespacedId` as a single dotted string (accepting legacy `{ namespace, name }` objects on read), matching `NamespacedIdSerializer` in `carp.core-kotlin`.
- Decode `Export` and `StudyFile` payloads using CAWS's `snake_case` wire field names while retaining `camelCase` aliases for backwards compatibility with cached rows.
- Serialize and decode participant deployment state as `isDeployed` (with a `deployed` alias on read) to match CAWS's Jackson 3 Kotlin mapper.
- Handle empty `200`/`204` responses in `CarpClient::delete`.
- Resolve `--no-default-features` clippy warning in `src/main.rs` and update `src/ui/icons.rs` formatting for `rustfmt` 1.11.

## [0.2.1] - 2026-08-18

### Added

- Initial public release of the `carp` CLI (`carp-dk`), terminal UI browser and protocol Studio, `carp-client` Rust library, `carp-protocol` domain model and validator, and `carp-cli` Python extension module.
- OAuth2 authentication, study and participant browsing, data stream querying, export management, study file listing/downloading, protocol validation/editing/uploading, and shell completions.

[unreleased]: https://github.com/carp-dk/carp-cli/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/carp-dk/carp-cli/releases/tag/v0.2.1
