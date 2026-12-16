// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! Study endpoints (`study-controller`).

use crate::api::client::CarpClient;
use crate::api::error::ApiResult;
use crate::api::models::{
    Account, DeploymentStatusCounts, InactiveDeployment, ParticipantGroupStatus, StudyDataUploads,
    StudyOverview,
};

/// Studies the signed-in account can see.
pub async fn list(client: &CarpClient) -> ApiResult<Vec<StudyOverview>> {
    client.get_json("/api/studies/studies-overview", &[]).await
}

/// Researchers attached to a study.
pub async fn researchers(client: &CarpClient, study_id: &str) -> ApiResult<Vec<Account>> {
    client
        .get_json(&format!("/api/studies/{study_id}/researchers"), &[])
        .await
}

/// Research assistants attached to a study.
pub async fn research_assistants(client: &CarpClient, study_id: &str) -> ApiResult<Vec<Account>> {
    client
        .get_json(&format!("/api/studies/{study_id}/research-assistants"), &[])
        .await
}

/// Optional filters for `GET /api/studies/{study-id}/participantGroup/status`.
///
/// CAWS requires `page` and `size` to be supplied together (with `size >= 1`)
/// when paging; leaving `paging` as `None` returns all matching groups.
#[derive(Debug, Clone, Default)]
pub struct ParticipantGroupFilter {
    /// `(page, size)` pair, 0-indexed page with `size >= 1`.
    pub paging: Option<(u32, u32)>,
    /// Match deployment id or participant account identity.
    pub search: Option<String>,
    /// Restrict to one deployment status name.
    pub status: Option<String>,
}

/// Participant groups of a study and the state of their deployments.
///
/// Returns every group without paging. Use [`participant_group_status_filtered`]
/// to page or filter server-side.
pub async fn participant_group_status(
    client: &CarpClient,
    study_id: &str,
) -> ApiResult<ParticipantGroupStatus> {
    participant_group_status_filtered(client, study_id, &ParticipantGroupFilter::default()).await
}

/// Participant groups of a study with optional server-side paging and filters.
pub async fn participant_group_status_filtered(
    client: &CarpClient,
    study_id: &str,
    filter: &ParticipantGroupFilter,
) -> ApiResult<ParticipantGroupStatus> {
    let mut params = Vec::new();
    if let Some((page, size)) = filter.paging {
        params.push(("page", page.to_string()));
        params.push(("size", size.max(1).to_string()));
    }
    if let Some(search) = filter.search.as_deref().filter(|value| !value.is_empty()) {
        params.push(("query", search.to_owned()));
    }
    if let Some(status) = filter.status.as_deref().filter(|value| !value.is_empty()) {
        params.push(("status", status.to_owned()));
    }

    let body = client
        .get_text_with_query(
            &format!("/api/studies/{study_id}/participantGroup/status"),
            &params,
        )
        .await?;
    Ok(serde_json::from_str(&body).unwrap_or_else(|_| ParticipantGroupStatus::from_label(body)))
}

/// Aggregate deployment status counts for a study's participant groups.
///
/// `GET /api/studies/{study-id}/participantGroup/counts`
pub async fn participant_group_counts(
    client: &CarpClient,
    study_id: &str,
) -> ApiResult<DeploymentStatusCounts> {
    client
        .get_json(
            &format!("/api/studies/{study_id}/participantGroup/counts"),
            &[],
        )
        .await
}

/// Upload totals across all deployed participant groups of a study.
///
/// `GET /api/studies/{study-id}/data-uploads`
pub async fn data_uploads(client: &CarpClient, study_id: &str) -> ApiResult<StudyDataUploads> {
    client
        .get_json(&format!("/api/studies/{study_id}/data-uploads"), &[])
        .await
}

/// Deployments that have not uploaded data for at least `last_update_hours`.
///
/// `GET /api/studies/{study-id}/inactive_deployments` takes `last_update` as
/// an integer number of hours (`lastUpdate: Int` in CAWS's `StudyController`).
pub async fn inactive_deployments(
    client: &CarpClient,
    study_id: &str,
    last_update_hours: u32,
    offset: u32,
    limit: i32,
) -> ApiResult<Vec<InactiveDeployment>> {
    client
        .get_json(
            &format!("/api/studies/{study_id}/inactive_deployments"),
            &[
                ("last_update", last_update_hours.to_string()),
                ("offset", offset.to_string()),
                ("limit", limit.to_string()),
            ],
        )
        .await
}
