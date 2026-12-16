# Changelog

All notable changes to `carp-protocol` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

For changes across the whole workspace, see the [root changelog](../../CHANGELOG.md).

## [Unreleased]

### Added

- `DeviceKind::CustomProtocol` (`CustomProtocolDevice`) for custom primary devices such as server-side processors.
- CAMS 2.0/3.0 `BLEDevice` discovery fields (`name_prefix`, `min_rssi`, `timeout`) shared by `PolarDevice` and `MovesenseDevice`, plus Android foreground-service notification fields on `LocationService`.
- CAMS 2.0/3.0 sampling configurations: `NoOptionsSamplingConfiguration`, `GranularitySamplingConfiguration`, `IntervalSamplingConfiguration`, and `HistoricSamplingConfiguration`.
- `KnownTrigger::Delayed` (`DelayedTrigger`) and `KnownTrigger::AppLifecycle` (`AppLifecycleTrigger`), `trigger_timestamp` on `OneTimeTrigger`, and `end`, `max_number_of_sampling`, `week_of_month`, and `day_of_month` on `RecurrentScheduledTrigger`.
- `KnownAnswerFormat::Double` (`RPDoubleAnswerFormat` / `RpAnswerFormat::double`), `footnote` on `RPQuestionStep`, and `expire` duration on app tasks.
- `FileDataEndPoint` and `SmartphoneApplicationData` fields (`protocol_version_tag`, `privacy_schema_name`, `application_data`).
- Vendored `triplog.json` study protocol fixture and refreshed round-trip corpus from `carp_study_app_configurations` (`edee736`).

### Changed

- Made `RecurrentScheduledTrigger::period` and `LocationSamplingConfiguration::frequency` optional to match CAMS 2.0/3.0 JSON serialization, where `period` is omitted on the wire.
- Extended `WeatherService` and `AirQualityService` API-key validation rules to cover CAMS 2.0/3.0 device classes.
- Updated `tests/corpus/SOURCE.txt` refresh instructions after removing `carp-catalog`.

## [0.2.1] - 2026-08-18

### Added

- Initial crates.io release of `carp-protocol`: typed Rust domain model for CARP study protocols, lossless JSON round-trip serialization, validation rules, and mutation/versioning APIs.

[unreleased]: https://github.com/carp-dk/carp-cli/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/carp-dk/carp-cli/releases/tag/v0.2.1
