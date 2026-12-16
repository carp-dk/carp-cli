// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! Study file models (`file-controller`).

use serde::{Deserialize, Serialize};

use crate::api::models::common::CarpInstant;

/// One row of `GET /api/studies/{study-id}/files` and
/// `GET /api/studies/{study-id}/files/{file-id}`.
///
/// CAWS annotates `File` with Jackson's `SnakeCaseStrategy`, so the wire
/// fields are `snake_case`; `camelCase` aliases are accepted too for
/// compatibility with older fixtures.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", default)]
pub struct StudyFile {
    pub id: i32,
    #[serde(alias = "fileName", alias = "storage_name")]
    pub file_name: String,
    #[serde(alias = "originalName")]
    pub original_name: String,
    #[serde(alias = "relativePath")]
    pub relative_path: String,
    #[serde(alias = "studyId")]
    pub study_id: String,
    #[serde(alias = "ownerId")]
    pub owner_id: Option<String>,
    #[serde(alias = "deploymentId")]
    pub deployment_id: Option<String>,
    #[serde(alias = "createdBy")]
    pub created_by: Option<String>,
    #[serde(alias = "createdAt")]
    pub created_at: Option<CarpInstant>,
    #[serde(alias = "updatedBy")]
    pub updated_by: Option<String>,
    #[serde(alias = "updatedAt")]
    pub updated_at: Option<CarpInstant>,
    pub metadata: Option<serde_json::Value>,
}

impl StudyFile {
    /// Name to save the download as.
    pub fn download_name(&self) -> &str {
        if self.original_name.is_empty() {
            &self.file_name
        } else {
            &self.original_name
        }
    }

    /// Deployment this file belongs to, shortened for table display.
    pub fn deployment_label(&self) -> &str {
        self.deployment_id
            .as_deref()
            .map(|id| id.split('-').next().unwrap_or(id))
            .unwrap_or("-")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CAWS annotates `File` with Jackson's `SnakeCaseStrategy`.
    #[test]
    fn study_file_decodes_caws_snake_case_and_camel_case_aliases() {
        let snake: StudyFile = serde_json::from_str(
            r#"{
                "id": 7,
                "file_name": "stored-audio.m4a",
                "original_name": "recording.m4a",
                "relative_path": "studies/s1/files",
                "study_id": "s1",
                "owner_id": "u1",
                "deployment_id": "df98d925-3ab4-4b78-8139-fea86d809dc5",
                "created_by": "u1",
                "created_at": "2026-08-11T10:00:00Z",
                "updated_by": "u1",
                "updated_at": "2026-08-11T10:00:00Z",
                "metadata": {"size": "1024"}
            }"#,
        )
        .unwrap();

        assert_eq!(snake.id, 7);
        assert_eq!(snake.file_name, "stored-audio.m4a");
        assert_eq!(snake.original_name, "recording.m4a");
        assert_eq!(snake.download_name(), "recording.m4a");
        assert_eq!(snake.deployment_label(), "df98d925");
        assert_eq!(snake.owner_id.as_deref(), Some("u1"));
        assert!(snake.created_at.is_some());
        assert!(snake.updated_at.is_some());

        let camel: StudyFile = serde_json::from_str(
            r#"{
                "id": 8,
                "fileName": "a.bin",
                "originalName": "notes.txt",
                "studyId": "s1"
            }"#,
        )
        .unwrap();
        assert_eq!(camel.download_name(), "notes.txt");
        assert_eq!(camel.study_id, "s1");
    }
}
