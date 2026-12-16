// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! Study models (`study-controller`).

use serde::{Deserialize, Serialize};

use crate::api::models::common::{CarpInstant, CarpUuid};

/// One row of `GET /api/studies/studies-overview`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StudyOverview {
    pub study_id: CarpUuid,
    pub name: String,
    pub description: Option<String>,
    pub created_by: Option<String>,
    pub created_on: Option<CarpInstant>,
    pub study_protocol_id: Option<CarpUuid>,
    pub can_set_invitation: bool,
    pub can_set_study_protocol: bool,
    pub can_deploy_to_participants: bool,
}

impl StudyOverview {
    /// Short lifecycle label derived from the capability flags the API returns:
    /// a study that can still be given a protocol has not gone live yet.
    pub fn stage(&self) -> &'static str {
        match (
            self.study_protocol_id.is_some(),
            self.can_deploy_to_participants,
        ) {
            (_, true) => "live",
            (true, false) => "configured",
            (false, false) => "draft",
        }
    }

    pub fn description_line(&self) -> &str {
        self.description
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .unwrap_or("-")
    }

    /// Case-insensitive match used by the study filter.
    pub fn matches(&self, needle: &str) -> bool {
        let needle = needle.to_lowercase();
        self.name.to_lowercase().contains(&needle)
            || self.study_id.as_str().to_lowercase().contains(&needle)
            || self
                .description
                .as_deref()
                .is_some_and(|text| text.to_lowercase().contains(&needle))
            || self
                .created_by
                .as_deref()
                .is_some_and(|text| text.to_lowercase().contains(&needle))
    }
}

/// One row of `GET /api/studies/{study-id}/inactive_deployments`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct InactiveDeployment {
    pub deployment_id: CarpUuid,
    pub date_of_last_data_upload: Option<CarpInstant>,
}

/// Response of `GET /api/studies/{study-id}/data-uploads`.
///
/// Totals across the data streams of a study's deployed participant groups.
/// This is CAWS's supported replacement for the disabled
/// `/api/deployment-service/statistics` endpoint.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StudyDataUploads {
    pub study_id: String,
    pub data_stream_count: i64,
    pub measurement_count: i64,
    pub last_data_upload_at: Option<CarpInstant>,
}

/// Response of `GET /api/studies/{study-id}/participantGroup/counts`.
///
/// Aggregate counts of participant-group deployment statuses for a study,
/// avoiding transferring the full group status document when only counts are
/// needed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DeploymentStatusCounts {
    pub invited: u32,
    pub deploying_devices: u32,
    pub running: u32,
    pub stopped: u32,
    pub total: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_uploads_and_status_counts_match_caws_dtos() {
        let uploads: StudyDataUploads = serde_json::from_str(
            r#"{
                "studyId": "s1",
                "dataStreamCount": 14,
                "measurementCount": 98231,
                "lastDataUploadAt": "2026-11-20T15:30:00Z"
            }"#,
        )
        .unwrap();
        assert_eq!(uploads.study_id, "s1");
        assert_eq!(uploads.data_stream_count, 14);
        assert_eq!(uploads.measurement_count, 98_231);
        assert!(uploads.last_data_upload_at.is_some());

        let counts: DeploymentStatusCounts = serde_json::from_str(
            r#"{
                "invited": 3,
                "deployingDevices": 1,
                "running": 12,
                "stopped": 2,
                "total": 18
            }"#,
        )
        .unwrap();
        assert_eq!(counts.invited, 3);
        assert_eq!(counts.deploying_devices, 1);
        assert_eq!(counts.running, 12);
        assert_eq!(counts.stopped, 2);
        assert_eq!(counts.total, 18);
    }
}
