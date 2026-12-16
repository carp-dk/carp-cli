// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! Study file endpoints (`file-controller`).

use crate::api::client::CarpClient;
use crate::api::error::ApiResult;
use crate::api::models::StudyFile;

/// Filters for `GET /api/studies/{study-id}/files`.
///
/// CAWS deprecated the general RSQL `query` parameter in favour of the direct
/// `original_name` match; both are supported here.
#[derive(Debug, Clone, Default)]
pub struct FileFilter<'a> {
    /// Exact original filename (`original_name` parameter, preferred by CAWS).
    pub original_name: Option<&'a str>,
    /// Deprecated RSQL filter expression (`query` parameter).
    pub query: Option<&'a str>,
}

/// Files uploaded for a study, optionally filtered by `original_name` or
/// deprecated RSQL `query`.
pub async fn list(
    client: &CarpClient,
    study_id: &str,
    filter: &FileFilter<'_>,
) -> ApiResult<Vec<StudyFile>> {
    let mut params = Vec::new();
    if let Some(name) = filter.original_name.filter(|value| !value.is_empty()) {
        params.push(("original_name", name.to_owned()));
    }
    if let Some(query) = filter.query.filter(|value| !value.is_empty()) {
        params.push(("query", query.to_owned()));
    }
    client
        .get_json(&format!("/api/studies/{study_id}/files"), &params)
        .await
}

/// Metadata for one uploaded file (`GET /api/studies/{study-id}/files/{file-id}`).
pub async fn get(client: &CarpClient, study_id: &str, file_id: i32) -> ApiResult<StudyFile> {
    client
        .get_json(&format!("/api/studies/{study_id}/files/{file_id}"), &[])
        .await
}

pub async fn delete(client: &CarpClient, study_id: &str, file_id: i32) -> ApiResult<()> {
    client
        .delete_ok(&format!("/api/studies/{study_id}/files/{file_id}"))
        .await
}

/// Path of a file's contents.
pub fn download_path(study_id: &str, file_id: i32) -> String {
    format!("/api/studies/{study_id}/files/{file_id}/download")
}
