// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! Tests for [`super`].

use super::*;

/// Errors have to sort before warnings, which sort before info: the
/// editor shows the first few findings and they must be the worst ones.
#[test]
fn severities_order_worst_first() {
    let mut severities = [Severity::Info, Severity::Error, Severity::Warning];
    severities.sort_unstable();
    assert_eq!(
        severities,
        [Severity::Error, Severity::Warning, Severity::Info]
    );
}

#[test]
fn counts_split_by_severity() {
    let diagnostics = vec![
        Diagnostic::error("a", "one"),
        Diagnostic::error("b", "two"),
        Diagnostic::warning("c", "three"),
    ];
    assert_eq!(counts(&diagnostics), (2, 1, 0));
}

#[test]
fn a_diagnostic_reads_as_a_sentence() {
    let diagnostic = Diagnostic::error("task \"Sleep\"", "has no measures")
        .with_hint("add at least one measure");
    assert_eq!(
        diagnostic.to_string(),
        "error: task \"Sleep\": has no measures (add at least one measure)"
    );
}

#[test]
fn cams2_weather_and_air_quality_keys_are_checked_by_validation() {
    let mut protocol = crate::StudyProtocol::new("Weather", "979b408d-784e-4b1b-bb1e-ff9204e072f3");
    crate::builder::add_device(&mut protocol, crate::DeviceKind::Cams2Smartphone);
    let weather_role =
        crate::builder::add_device(&mut protocol, crate::DeviceKind::Cams2WeatherService);

    // Without a key, a warning is reported.
    let missing_warnings: Vec<_> = validate(&protocol)
        .into_iter()
        .filter(|d| d.message == "has no API key")
        .collect();
    assert_eq!(missing_warnings.len(), 1);

    // Once populated on the CAMS 2.0 device, the warning clears.
    let device = protocol
        .connected_devices
        .iter_mut()
        .find(|d| d.role_name() == weather_role)
        .unwrap();
    if let crate::Device::Known(known) = device
        && let Some(key) = known.api_key_mut()
    {
        *key = "test-api-key".to_owned();
    }
    assert!(
        !validate(&protocol)
            .into_iter()
            .any(|d| d.message == "has no API key")
    );
}
