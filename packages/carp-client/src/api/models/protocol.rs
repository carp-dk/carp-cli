// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! Models for the protocol service.
//!
//! CARP's protocol service is a *command* endpoint: every operation is a POST
//! to `/api/protocol-service` whose body is one of a set of request objects,
//! distinguished by a `__type`. That is why these look like commands rather
//! than like resources.
//!
//! Each request also carries an `apiVersion`, which CAWS uses to decide how to
//! read the payload. It is not the protocol's version and not this tool's; see
//! [`API_VERSION`].

use std::fmt;
use std::str::FromStr;

use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Version of the CARP Core `ProtocolService` API (`carp.core-kotlin` 1.3.0).
///
/// Distinct from [`carp_protocol::StudyProtocol::version`], which counts
/// revisions of one protocol, and from the CLI's own version. It changes only
/// when CARP Core changes the shape of these commands.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 1);

/// Version of `ProtocolFactoryService` in `carp.core-kotlin` 1.3.0.
pub const PROTOCOL_FACTORY_API_VERSION: ApiVersion = ApiVersion::new(1, 1);

/// Version of `DataStreamService` in `carp.core-kotlin` 1.3.0.
pub const DATA_STREAM_API_VERSION: ApiVersion = ApiVersion::new(1, 1);

/// Version of `DeploymentService` in `carp.core-kotlin` 1.3.0.
pub const DEPLOYMENT_API_VERSION: ApiVersion = ApiVersion::new(1, 3);

/// Version of `ParticipationService` in `carp.core-kotlin` 1.3.0.
pub const PARTICIPATION_API_VERSION: ApiVersion = ApiVersion::new(1, 0);

/// Version of `StudyService` in `carp.core-kotlin` 1.3.0.
pub const STUDY_API_VERSION: ApiVersion = ApiVersion::new(1, 1);

/// Version of `RecruitmentService` in `carp.core-kotlin` 1.3.0.
pub const RECRUITMENT_API_VERSION: ApiVersion = ApiVersion::new(1, 3);

/// The `apiVersion` field every CARP Core service command carries.
///
/// `carp.core-kotlin`'s `ApiVersionSerializer` writes a `"<major>.<minor>"`
/// string on the wire (e.g. `"1.1"`). Springdoc's OpenAPI schema reflects the
/// Kotlin data class as `{ "major", "minor" }`, so deserialisation accepts
/// both forms while serialisation always emits the wire string CAWS expects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiVersion {
    pub major: u32,
    pub minor: u32,
}

impl ApiVersion {
    pub const fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }
}

impl fmt::Display for ApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

impl FromStr for ApiVersion {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let Some((major, minor)) = value.trim().split_once('.') else {
            return Err(format!(
                "invalid API version {value:?}: expected \"<major>.<minor>\""
            ));
        };
        let major = major
            .parse::<u32>()
            .map_err(|_| format!("invalid API version major component in {value:?}"))?;
        let minor = minor
            .parse::<u32>()
            .map_err(|_| format!("invalid API version minor component in {value:?}"))?;
        Ok(Self { major, minor })
    }
}

impl Serialize for ApiVersion {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for ApiVersion {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Wire {
            Text(String),
            Object { major: u32, minor: u32 },
        }

        match Wire::deserialize(deserializer)? {
            Wire::Text(text) => text.parse().map_err(D::Error::custom),
            Wire::Object { major, minor } => Ok(Self { major, minor }),
        }
    }
}

/// A command sent to `/api/protocol-service`.
///
/// Serialised with a `__type` naming the Kotlin request class, which is how
/// CAWS dispatches it.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "__type")]
pub enum ProtocolRequest {
    /// Store a protocol that CAWS has not seen before.
    #[serde(
        rename = "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.Add",
        rename_all = "camelCase"
    )]
    Add {
        protocol: carp_protocol::StudyProtocol,
        /// The label this revision is filed under. CAWS rejects a tag already
        /// used for the same protocol.
        version_tag: String,
        api_version: ApiVersion,
    },

    /// Store a new revision of a protocol CAWS already holds.
    ///
    /// The protocol's id decides which one; that is why
    /// [`carp_protocol::version::fork`] exists for the case where a copy
    /// should become its own protocol instead.
    #[serde(
        rename = "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.AddVersion",
        rename_all = "camelCase"
    )]
    AddVersion {
        protocol: carp_protocol::StudyProtocol,
        version_tag: String,
        api_version: ApiVersion,
    },

    /// Fetch one protocol revision (or the latest when `version_tag` is `None`).
    #[serde(
        rename = "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.GetBy",
        rename_all = "camelCase"
    )]
    GetBy {
        protocol_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        version_tag: Option<String>,
        api_version: ApiVersion,
    },

    /// Fetch the latest revision of every protocol owned by `owner_id`.
    #[serde(
        rename = "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.GetAllForOwner",
        rename_all = "camelCase"
    )]
    GetAllForOwner {
        owner_id: String,
        api_version: ApiVersion,
    },

    /// The revisions CAWS holds for a protocol.
    #[serde(
        rename = "dk.cachet.carp.protocols.infrastructure.ProtocolServiceRequest.GetVersionHistoryFor",
        rename_all = "camelCase"
    )]
    GetVersionHistoryFor {
        protocol_id: String,
        api_version: ApiVersion,
    },
}

impl ProtocolRequest {
    /// Store `protocol` under `version_tag`.
    ///
    /// `first` selects between `Add` and `AddVersion`: CAWS rejects an `Add`
    /// for a protocol it already holds, and an `AddVersion` for one it does
    /// not, so the caller has to know which it is doing.
    pub fn store(protocol: carp_protocol::StudyProtocol, version_tag: String, first: bool) -> Self {
        if first {
            Self::Add {
                protocol,
                version_tag,
                api_version: API_VERSION,
            }
        } else {
            Self::AddVersion {
                protocol,
                version_tag,
                api_version: API_VERSION,
            }
        }
    }

    pub fn get_by(protocol_id: String, version_tag: Option<String>) -> Self {
        Self::GetBy {
            protocol_id,
            version_tag,
            api_version: API_VERSION,
        }
    }

    pub fn get_all_for_owner(owner_id: String) -> Self {
        Self::GetAllForOwner {
            owner_id,
            api_version: API_VERSION,
        }
    }

    pub fn version_history(protocol_id: String) -> Self {
        Self::GetVersionHistoryFor {
            protocol_id,
            api_version: API_VERSION,
        }
    }
}

/// One revision CAWS holds, as `GetVersionHistoryFor` returns it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolVersion {
    pub tag: String,
    pub date: String,
}

/// A protocol as `/api/protocols-overview` and `/api/protocols/{id}/latest` return it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProtocolOverview {
    pub owner_name: Option<String>,
    pub version_tag: String,
    pub first_version_created_date: Option<String>,
    pub last_version_created_date: Option<String>,
    /// The protocol itself. Kept as raw JSON: the overview is a listing, and
    /// parsing every protocol in it to show a name would be wasteful.
    pub snapshot: Option<serde_json::Value>,
}

impl ProtocolOverview {
    /// The protocol's name, from the snapshot.
    pub fn name(&self) -> &str {
        self.snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.get("name"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("unnamed protocol")
    }

    pub fn id(&self) -> Option<&str> {
        self.snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.get("id"))
            .and_then(serde_json::Value::as_str)
    }
}

#[cfg(test)]
mod tests;
