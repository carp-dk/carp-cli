// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! Tests for [`super`].

use super::*;

fn protocol() -> carp_protocol::StudyProtocol {
    carp_protocol::StudyProtocol::new("Sleep", "979b408d-784e-4b1b-bb1e-ff9204e072f3")
}

/// The discriminator is how CAWS dispatches the command, so the exact
/// class name matters more than anything else in the payload, and `apiVersion`
/// travels as a `"<major>.<minor>"` string via `ApiVersionSerializer`.
#[test]
fn a_first_upload_is_an_add_command() {
    let request = ProtocolRequest::store(protocol(), "v1.0.0".to_owned(), true);
    let json = serde_json::to_value(&request).unwrap();

    assert_eq!(
        json["__type"],
        "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.Add"
    );
    assert_eq!(json["versionTag"], "v1.0.0");
    assert_eq!(json["apiVersion"], "1.1");
}

/// A later upload has to be `AddVersion`, or CAWS rejects it as a
/// duplicate rather than filing it as a new revision.
#[test]
fn a_later_upload_is_an_add_version_command() {
    let request = ProtocolRequest::store(protocol(), "v1.1.0".to_owned(), false);
    let json = serde_json::to_value(&request).unwrap();

    assert_eq!(
        json["__type"],
        "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.AddVersion"
    );
    assert_eq!(json["apiVersion"], "1.1");
}

#[test]
fn read_requests_match_carp_core_wire_format() {
    let get_latest = serde_json::to_value(ProtocolRequest::get_by("p1".to_owned(), None)).unwrap();
    assert_eq!(
        get_latest,
        serde_json::json!({
            "__type": "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.GetBy",
            "protocolId": "p1",
            "apiVersion": "1.1"
        })
    );

    let get_tagged = serde_json::to_value(ProtocolRequest::get_by(
        "p1".to_owned(),
        Some("v1.0".to_owned()),
    ))
    .unwrap();
    assert_eq!(get_tagged["versionTag"], "v1.0");

    let by_owner =
        serde_json::to_value(ProtocolRequest::get_all_for_owner("u1".to_owned())).unwrap();
    assert_eq!(
        by_owner,
        serde_json::json!({
            "__type": "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.GetAllForOwner",
            "ownerId": "u1",
            "apiVersion": "1.1"
        })
    );

    let history = serde_json::to_value(ProtocolRequest::version_history("p1".to_owned())).unwrap();
    assert_eq!(
        history,
        serde_json::json!({
            "__type": "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.GetVersionHistoryFor",
            "protocolId": "p1",
            "apiVersion": "1.1"
        })
    );
}

#[test]
fn api_version_serialises_as_string_and_reads_both_shapes() {
    assert_eq!(serde_json::to_value(API_VERSION).unwrap(), "1.1");
    assert_eq!(
        serde_json::from_str::<ApiVersion>("\"1.3\"").unwrap(),
        ApiVersion::new(1, 3)
    );
    assert_eq!(
        serde_json::from_str::<ApiVersion>(r#"{"major":1,"minor":3}"#).unwrap(),
        ApiVersion::new(1, 3)
    );
}

/// The protocol travels as itself, not as a nested string, so the
/// serialisation this crate is built around has to survive the wrapper.
#[test]
fn the_protocol_is_embedded_whole() {
    let request = ProtocolRequest::store(protocol(), "v1.0.0".to_owned(), true);
    let json = serde_json::to_value(&request).unwrap();

    assert_eq!(json["protocol"]["name"], "Sleep");
    assert!(json["protocol"]["primaryDevices"].is_array());
}

#[test]
fn an_overview_reads_its_name_out_of_the_snapshot() {
    let overview: ProtocolOverview = serde_json::from_value(serde_json::json!({
        "ownerName": "Ada Lovelace",
        "firstVersionCreatedDate": "2026-01-01T00:00:00Z",
        "lastVersionCreatedDate": "2026-08-01T12:00:00Z",
        "versionTag": "v1.0.0",
        "snapshot": { "name": "Sleep and mood", "id": "bf9eb630-73f7-11ee-9063-9df29e0fafa1" }
    }))
    .unwrap();

    assert_eq!(overview.owner_name.as_deref(), Some("Ada Lovelace"));
    assert_eq!(
        overview.first_version_created_date.as_deref(),
        Some("2026-01-01T00:00:00Z")
    );
    assert_eq!(overview.name(), "Sleep and mood");
    assert_eq!(overview.id(), Some("bf9eb630-73f7-11ee-9063-9df29e0fafa1"));
}

/// A listing entry with no snapshot must not panic the list that shows it.
#[test]
fn an_overview_without_a_snapshot_still_reads() {
    let overview = ProtocolOverview::default();
    assert_eq!(overview.name(), "unnamed protocol");
    assert_eq!(overview.id(), None);
}
