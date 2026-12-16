// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! Export models (`export-controller`). An export is a server-side job that
//! packages study data into a downloadable archive.

use serde::{Deserialize, Deserializer, Serialize};

use crate::api::models::common::{CarpInstant, CarpUuid};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExportStatus {
    #[default]
    Unknown,
    InProgress,
    Available,
    Error,
    Expired,
}

impl ExportStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::InProgress => "in progress",
            Self::Available => "available",
            Self::Error => "error",
            Self::Expired => "expired",
        }
    }

    /// Only available exports can be downloaded.
    pub fn is_downloadable(self) -> bool {
        self == Self::Available
    }

    /// While an export is being produced the list is worth polling.
    pub fn is_pending(self) -> bool {
        self == Self::InProgress
    }
}

impl<'de> Deserialize<'de> for ExportStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "IN_PROGRESS" => Self::InProgress,
            "AVAILABLE" => Self::Available,
            "ERROR" => Self::Error,
            "EXPIRED" => Self::Expired,
            _ => Self::Unknown,
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExportKind {
    #[default]
    Unknown,
    StudyData,
    DeploymentData,
    AnonymousParticipants,
}

impl ExportKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::StudyData => "study data",
            Self::DeploymentData => "deployment data",
            Self::AnonymousParticipants => "anonymous participants",
        }
    }
}

impl<'de> Deserialize<'de> for ExportKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "STUDY_DATA" => Self::StudyData,
            "DEPLOYMENT_DATA" => Self::DeploymentData,
            "ANONYMOUS_PARTICIPANTS" => Self::AnonymousParticipants,
            _ => Self::Unknown,
        })
    }
}

/// One row of `GET /api/studies/{study-id}/exports` and the 202 response of
/// `POST /api/studies/{study-id}/exports/summaries`.
///
/// CAWS annotates `Export` with Jackson's `SnakeCaseStrategy`, so the wire
/// fields are `snake_case`; `camelCase` aliases are accepted as well so any
/// older fixture or cached payload still decodes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", default)]
pub struct Export {
    pub id: String,
    #[serde(alias = "fileName")]
    pub file_name: String,
    #[serde(alias = "relativePath")]
    pub relative_path: String,
    #[serde(alias = "studyId")]
    pub study_id: String,
    pub status: ExportStatus,
    #[serde(rename = "type")]
    pub kind: ExportKind,
    #[serde(alias = "createdBy")]
    pub created_by: Option<String>,
    #[serde(alias = "createdAt")]
    pub created_at: Option<CarpInstant>,
    #[serde(alias = "updatedBy")]
    pub updated_by: Option<String>,
    #[serde(alias = "updatedAt")]
    pub updated_at: Option<CarpInstant>,
}

impl Export {
    /// Name to show and to save the archive as.
    ///
    /// A freshly requested export has no `file_name` until the server has
    /// packaged it, so fall back to the path it will land on and finally to
    /// the export id - a row must never render blank.
    pub fn display_name(&self) -> String {
        let from_field = self.file_name.trim();
        if !from_field.is_empty() {
            return from_field.to_owned();
        }
        let from_path = self
            .relative_path
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or_default()
            .trim();
        if !from_path.is_empty() {
            return from_path.to_owned();
        }
        match self.status {
            ExportStatus::InProgress => format!("{} (being packaged)", self.short_id()),
            _ => self.short_id().to_owned(),
        }
    }

    pub fn short_id(&self) -> &str {
        self.id.split('-').next().unwrap_or(&self.id)
    }
}

/// Request body for `POST /api/studies/{study-id}/exports/summaries`.
///
/// With no deployment ids the server exports the whole study. CAWS rejects
/// requests with more than one deployment id (export either the whole study or
/// a single deployment).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryExportRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployment_ids: Option<Vec<CarpUuid>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_deployments_only: Option<bool>,
}

/// Request body for
/// `POST /api/studies/{study-id}/exports/anonymous-participants`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnonymousParticipantsExportRequest {
    pub amount_of_accounts: u32,
    pub expiration_seconds: i64,
    pub client_id: String,
    pub redirect_uri: String,
    pub participant_role_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subdomain: Option<String>,
    pub use_fast_pipeline: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CAWS annotates `Export` with Jackson's `SnakeCaseStrategy`, including
    /// the inherited `Auditable` columns.
    #[test]
    fn export_decodes_caws_snake_case_and_camel_case_aliases() {
        let snake: Export = serde_json::from_str(
            r#"{
                "id": "e1234567-0000-0000-0000-000000000000",
                "file_name": "study-export.zip",
                "relative_path": "exports/study-export.zip",
                "study_id": "s1234567-0000-0000-0000-000000000000",
                "status": "AVAILABLE",
                "type": "STUDY_DATA",
                "created_by": "researcher@dtu.dk",
                "created_at": "2026-08-11T10:00:00Z",
                "updated_by": "researcher@dtu.dk",
                "updated_at": "2026-08-11T10:05:00Z"
            }"#,
        )
        .unwrap();

        assert_eq!(snake.file_name, "study-export.zip");
        assert_eq!(snake.relative_path, "exports/study-export.zip");
        assert_eq!(snake.study_id, "s1234567-0000-0000-0000-000000000000");
        assert_eq!(snake.status, ExportStatus::Available);
        assert_eq!(snake.kind, ExportKind::StudyData);
        assert_eq!(snake.created_by.as_deref(), Some("researcher@dtu.dk"));
        assert!(snake.created_at.is_some());
        assert!(snake.updated_at.is_some());

        let camel: Export = serde_json::from_str(
            r#"{
                "id": "e1234567-0000-0000-0000-000000000000",
                "fileName": "study-export.zip",
                "studyId": "s1234567-0000-0000-0000-000000000000",
                "status": "IN_PROGRESS",
                "type": "DEPLOYMENT_DATA",
                "createdBy": "researcher@dtu.dk"
            }"#,
        )
        .unwrap();
        assert_eq!(camel.file_name, "study-export.zip");
        assert_eq!(camel.study_id, "s1234567-0000-0000-0000-000000000000");
        assert_eq!(camel.status, ExportStatus::InProgress);
        assert_eq!(camel.kind, ExportKind::DeploymentData);
    }
}
