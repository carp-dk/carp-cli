# Changelog

All notable changes to `carp-client` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

For changes across the whole workspace, see the [root changelog](../../CHANGELOG.md).

## [Unreleased]

### Added

- Study and deployment endpoints and DTOs for CAWS 2.7:
  - `studies::data_uploads` (`StudyDataUploads`, `GET /api/studies/{study-id}/data-uploads`).
  - `studies::participant_group_counts` (`DeploymentStatusCounts`, `GET /api/studies/{study-id}/participantGroup/counts`).
  - `studies::participant_group_status_filtered` (`ParticipantGroupFilter`, `ParticipantGroupAccount`, and `ParticipantGroupStatus::total`).
- Data stream status endpoint `data_streams::status` (`DataStreamStatus`, backed by `DataStreamServiceRequest.GetDataStreamsStatus`).
- Study file endpoints `files::get`, `files::delete`, and `files::FileFilter` (`original_name` and `query` filtering).
- Anonymous participants export endpoint `exports::request_anonymous_participants` (`AnonymousParticipantsExportRequest`).
- Protocol read endpoints `protocols::get_by`, `protocols::version_history`, and `protocols::get_all_for_owner` (`ProtocolRequest::{GetBy, GetVersionHistoryFor, GetAllForOwner}`).
- `ParticipantSortBy::InvitedOn` and per-service CARP Core 1.3 `ApiVersion` constants (`PROTOCOL_FACTORY_API_VERSION`, `DATA_STREAM_API_VERSION`, `DEPLOYMENT_API_VERSION`, `PARTICIPATION_API_VERSION`, `STUDY_API_VERSION`, `RECRUITMENT_API_VERSION`).

### Changed

- `exports::request_summary` now returns the queued `Export` record from CAWS's `202 Accepted` response instead of `()`.
- `files::list` now accepts `&FileFilter` instead of `Option<&str>`, and `files::download_path` targets `GET /api/studies/{study-id}/files/{id}/download` directly.

### Removed

- `data_streams::deployment_statistics`, `DeploymentStatistics`, and `DeploymentStatistic`, whose backing `/api/deployment-service/statistics` endpoint is disabled in CAWS 2.7 (replaced by `studies::data_uploads` and `data_streams::status`).

### Fixed

- Serialize `ApiVersion` as `"<major>.<minor>"` strings (accepting `{ major, minor }` objects on read) and set `API_VERSION` (`ProtocolService`) and `DATA_STREAM_API_VERSION` to `1.1`, matching `carp.core-kotlin` 1.3.0.
- Serialize `NamespacedId` as one dotted string (accepting legacy `{ namespace, name }` objects on read), matching `NamespacedIdSerializer` in `carp.core-kotlin`.
- Decode `Export` and `StudyFile` using CAWS's `snake_case` wire field names while keeping `camelCase` aliases for backwards compatibility with cached rows.
- Serialize and decode participant deployment state as `isDeployed` (with a `deployed` alias on read) to match CAWS's Jackson 3 Kotlin mapper.
- Handle empty `200`/`204` responses in `CarpClient::delete`.

## [0.2.1] - 2026-08-18

### Added

- Initial crates.io release of `carp-client`: OAuth2 PKCE authentication and session storage, deployment configuration, typed CAWS HTTP endpoints, streaming downloads, and flexible timestamp/window parsing.

[unreleased]: https://github.com/carp-dk/carp-cli/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/carp-dk/carp-cli/releases/tag/v0.2.1
