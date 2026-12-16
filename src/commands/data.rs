// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! `carp data` - what a study actually recorded.
//!
//! `summary`, `uploads` and `status` report volume and stream state; `query`
//! returns the measurements themselves. `query` is the one anything analysing
//! a study reaches for, and the one whose output is shaped for that:
//! `--format ndjson` gives one measurement per line, `--format csv` gives a
//! table with the stream folded into every row.

use carp_client::api::endpoints::data_streams::{self, SummaryQuery};
use carp_client::api::endpoints::studies;
use carp_client::api::models::{
    DataPointCount, DataStreamId, DataStreamStatus, MeasurementRow, NamespacedId, format_instant,
};
use chrono::{DateTime, Utc};
use color_eyre::Result;
use color_eyre::eyre::eyre;

use crate::cli::{DataCommand, DataQuery, DataSummary, Global};
use crate::commands::{Session, connect};
use crate::output::{self, Rows};
use carp_client::time::Moment;

pub async fn run(command: &DataCommand, global: &Global) -> Result<()> {
    let session = connect(global).await?;
    match command {
        DataCommand::Summary(args) => summary(&session, args).await,
        DataCommand::Query(args) => query(&session, args).await,
        DataCommand::Uploads { study } => uploads(&session, study).await,
        DataCommand::Status { deployment } => status(&session, deployment).await,
    }
}

/// Resolve a `--from`/`--to` pair, refusing one that runs backwards.
///
/// An inverted window returns nothing rather than failing, which reads exactly
/// like a study with no data — worth catching here instead.
fn window(from: Moment, to: Option<Moment>) -> Result<(DateTime<Utc>, DateTime<Utc>)> {
    let to = to.map_or_else(Utc::now, Moment::resolve);
    let from = from.resolve();
    if from > to {
        return Err(eyre!(
            "the window ends before it starts: --from {} is after --to {}",
            from.to_rfc3339(),
            to.to_rfc3339()
        ));
    }
    Ok((from, to))
}

impl Rows for DataPointCount {
    const HEADERS: &'static [&'static str] = &["date", "task", "measurements"];

    fn cells(&self) -> Vec<String> {
        vec![
            self.date
                .map_or_else(|| "-".to_owned(), |d| d.to_local_date()),
            self.task.clone(),
            self.quantity.to_string(),
        ]
    }
}

async fn summary(session: &Session, args: &DataSummary) -> Result<()> {
    let (from, to) = window(args.from, args.to)?;
    let summary = data_streams::summary(
        &session.client,
        &SummaryQuery {
            study_id: args.study.clone(),
            deployment_id: args.deployment.clone(),
            participant_id: args.participant.clone(),
            scope: args.scope.clone(),
            kind: args.kind.clone(),
            from,
            to,
        },
    )
    .await?;

    // The counts are the record; the window and total are context, so they go
    // to stderr and leave stdout parseable.
    if !session.format.is_machine_readable() {
        output::note(format!(
            "{} to {} · {} measurement(s)",
            format_instant(summary.from),
            format_instant(summary.to),
            summary.total()
        ));
    }
    output::rows(&summary.data, session.format)
}

impl Rows for MeasurementRow {
    const HEADERS: &'static [&'static str] =
        &["sequence", "start", "end", "device", "type", "data"];

    fn cells(&self) -> Vec<String> {
        vec![
            self.sequence_id.to_string(),
            self.start
                .map_or_else(|| self.sensor_start_time.to_string(), |t| t.to_rfc3339()),
            self.end.map_or_else(|| "-".to_owned(), |t| t.to_rfc3339()),
            self.device_role_name.clone(),
            self.data_type.clone(),
            // The reading is a whole object whose shape depends on the measure.
            // Compacted for the table; `--format json` has it structured.
            self.data.to_string(),
        ]
    }
}

async fn query(session: &Session, args: &DataQuery) -> Result<()> {
    let (from, to) = window(args.from, args.to)?;
    let data_type: NamespacedId = args
        .data_type
        .parse()
        .map_err(|message: String| eyre!("--type: {message}"))?;
    let stream = DataStreamId::new(args.deployment.clone(), args.device.clone(), data_type);

    // `--raw` bypasses the model entirely. The measurement payload is not in
    // the OpenAPI document, so this is how to see what a deployment really
    // sends — and the way out if this build's reading of it is ever wrong.
    if args.raw {
        let batch: serde_json::Value = session
            .client
            .post_json_with_query(
                "/api/data-stream-service/query-by-time",
                &stream,
                &[("from", from.to_rfc3339()), ("to", to.to_rfc3339())],
            )
            .await?;
        return output::raw(&batch, session.format);
    }

    let batch = data_streams::query_by_time(&session.client, &stream, from, to).await?;
    let rows = batch.rows();

    if !session.format.is_machine_readable() {
        output::note(format!(
            "{} to {} · {} measurement(s) in {} sequence(s)",
            from.to_rfc3339(),
            to.to_rfc3339(),
            batch.measurement_count(),
            batch.sequences.len()
        ));
    }
    output::rows(&rows, session.format)
}

async fn uploads(session: &Session, study: &str) -> Result<()> {
    let totals = studies::data_uploads(&session.client, study).await?;
    let lines = vec![
        ("study", totals.study_id.clone()),
        ("data streams", totals.data_stream_count.to_string()),
        ("measurements", totals.measurement_count.to_string()),
        ("last upload", format_instant(totals.last_data_upload_at)),
    ];
    output::detail(&totals, &lines, session.format)
}

impl Rows for DataStreamStatus {
    const HEADERS: &'static [&'static str] =
        &["deployment", "device", "type", "last sequence", "open"];

    fn cells(&self) -> Vec<String> {
        vec![
            self.data_stream.study_deployment_id.to_string(),
            self.data_stream.device_role_name.clone(),
            self.data_stream.data_type.to_string(),
            self.last_sequence_id
                .map_or_else(|| "-".to_owned(), |id| id.to_string()),
            if self.is_open { "yes" } else { "no" }.to_owned(),
        ]
    }
}

async fn status(session: &Session, deployment: &str) -> Result<()> {
    let streams = data_streams::status(&session.client, deployment).await?;
    output::rows(&streams, session.format)
}
