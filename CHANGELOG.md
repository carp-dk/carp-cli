# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Per-package changelogs are also maintained for:
- [`carp-client`](packages/carp-client/CHANGELOG.md)
- [`carp-protocol`](packages/carp-protocol/CHANGELOG.md)
- [`carp-cli` (Python)](packages/carp-python/CHANGELOG.md)

## [Unreleased]

### Added

- `carp data uploads <study>` and `carp data status <deployment>` CLI commands, backed by `studies::data_uploads` and `data_streams::status` (`DataStreamServiceRequest.GetDataStreamsStatus`) and exposed in Python as `Client.data_uploads` and `Client.data_stream_status`.
- `carp-client` endpoints and DTOs for CAWS 2.7 / `carp.core` 1.3:
  - `studies::participant_group_counts` (`GET /api/studies/{study-id}/participantGroup/counts`, exposed in Python as `Client.deployment_counts`).
  - `studies::participant_group_status_filtered`, `ParticipantGroupAccount`, and `ParticipantGroupStatus::total`.
  - `exports::request_anonymous_participants` (`POST /api/studies/{study-id}/exports/anonymous-participants`).
  - `files::get`, `files::delete`, and `files::FileFilter` (`original_name` + `query` filtering, also exposed on `Client.files` in Python).
  - `protocols::get_by`, `protocols::version_history`, and `protocols::get_all_for_owner` (`ProtocolServiceRequest.{GetBy, GetVersionHistoryFor, GetAllForOwner}`).
  - `ParticipantSortBy::InvitedOn` and per-service CARP Core 1.3 `ApiVersion` constants.
- `carp-protocol` modeling and Studio form support for CAMS 2.0/3.0 and `carp_core` 3.0: `CustomProtocolDevice`, `BLEDevice` discovery fields (`name_prefix`, `min_rssi`, `timeout`), `LocationService` foreground notification fields, `NoOptions` / `Granularity` / `Interval` / `Historic` sampling configurations, `DelayedTrigger`, `AppLifecycleTrigger`, `RecurrentScheduledTrigger` schedule fields, `OneTimeTrigger::trigger_timestamp`, `RPDoubleAnswerFormat`, `RPQuestionStep::footnote`, task `expire` durations, and `FileDataEndPoint` / `SmartphoneApplicationData` fields.
- Vendored `triplog.json` study protocol fixture and refreshed protocol round-trip corpus from `carp_study_app_configurations` (`edee736`).
- Homebrew tap publishing script (`.github/homebrew/tap.sh`) and contributor guide (`.github/CONTRIBUTING.md`).

### Changed

- `carp files download` and `files::download_path` now target `GET /api/studies/{study-id}/files/{id}/download` directly, and `Client.download_file` fetches single-file metadata via `files::get` instead of listing all study files.
- `carp export create --deployment` and Python `Client.create_export` now accept at most one deployment ID (matching CAWS 2.7), and `exports::request_summary` / `Client.create_export` return the queued `Export` record.
- Studio device, measure, sampling, and trigger forms now use direct text entry instead of vocabulary pickers.
- Minimum supported Python version for `carp-cli` wheels raised from 3.9 to 3.11 (`abi3-py311`).

### Removed

- `carp-catalog` crate, `carp protocol sync`, `carp protocol catalog`, the Studio Catalog tab, and the `GITHUB_TOKEN` runtime requirement.
- `carp data statistics`, `data_streams::deployment_statistics`, and `DeploymentStatistics` / `DeploymentStatistic`, whose backing `/api/deployment-service/statistics` endpoint is disabled in CAWS 2.7 (replaced by `carp data uploads` and `carp data status`).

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
