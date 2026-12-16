// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! Background work for the protocol editor.
//!
//! Everything here is spawned and answers with a [`Message`], so the editor
//! never blocks on a network request or a disk write.

use std::path::PathBuf;

use tokio::sync::mpsc::UnboundedSender;

use carp_protocol::StudyProtocol;

use crate::app::message::Message;
use carp_client::api::CarpClient;
use carp_client::api::endpoints::protocols;

/// Write a protocol to disk.
pub fn save_protocol(protocol: StudyProtocol, path: PathBuf, tx: UnboundedSender<Message>) {
    tokio::spawn(async move {
        // Blocking file I/O on the runtime's blocking pool: a protocol is
        // small, but a slow or full disk must not stall the event loop.
        let write = tokio::task::spawn_blocking({
            let path = path.clone();
            move || crate::protocol_file::write(&protocol, &path)
        })
        .await;

        let message = match write {
            Ok(Ok(())) => Message::ProtocolSaved(path),
            Ok(Err(error)) => Message::Error(format!("could not save: {error:#}")),
            Err(error) => Message::Error(format!("saving did not finish: {error}")),
        };
        let _ = tx.send(message);
    });
}

/// Read a protocol from disk.
pub fn open_protocol(path: PathBuf, tx: UnboundedSender<Message>) {
    tokio::spawn(async move {
        let read = tokio::task::spawn_blocking({
            let path = path.clone();
            move || crate::protocol_file::read_checked(&path)
        })
        .await;

        let message = match read {
            Ok(Ok((protocol, resolved))) => Message::ProtocolOpened {
                protocol: Box::new(protocol),
                path: resolved,
            },
            Ok(Err(error)) => Message::Error(format!("could not open: {error:#}")),
            Err(error) => Message::Error(format!("opening did not finish: {error}")),
        };
        let _ = tx.send(message);
    });
}

/// Upload a protocol to CAWS under `version_tag`.
pub fn upload_protocol(
    client: CarpClient,
    protocol: StudyProtocol,
    version_tag: String,
    tx: UnboundedSender<Message>,
) {
    tokio::spawn(async move {
        let message = match protocols::store(&client, &protocol, &version_tag).await {
            Ok(outcome) => Message::ProtocolUploaded {
                message: outcome.message(),
                stored: outcome.is_stored(),
            },
            Err(error) => Message::Error(format!("upload failed: {error}")),
        };
        let _ = tx.send(message);
    });
}
