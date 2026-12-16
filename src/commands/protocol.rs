// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! `carp protocol` - authoring, validating and inspecting a study protocol.
//!
//! Two of these belong in a script or a CI job rather than in someone's hands:
//!
//! - `check` validates a protocol and exits non-zero when it is broken, which
//!   is what makes it usable as a pre-commit or CI check
//! - `show` prints a protocol's shape without opening anything
//!
//! Neither needs a CARP session, because neither talks to CAWS. `edit`
//! is the odd one out: it opens the interactive editor.

use std::path::Path;

use carp_protocol::validate::Severity;
use color_eyre::Result;
use color_eyre::eyre::bail;

use crate::cli::{Global, ProtocolCommand};

/// Run the commands that never need a session or a terminal.
///
/// `edit` is not among them, so it is not handled here: it needs the whole
/// interactive app, which `main` owns. Returns `false` when `command` is one
/// `main` has to take on itself.
pub async fn run(command: Option<&ProtocolCommand>, _global: &Global) -> Result<bool> {
    let Some(command) = command else {
        // Bare `carp protocol` opens the editor on a new protocol.
        return Ok(false);
    };
    match command {
        ProtocolCommand::Check { path } => check(path)?,
        ProtocolCommand::Show { path } => show(path)?,
        ProtocolCommand::Edit { .. } => return Ok(false),
    }
    Ok(true)
}

/// Validate a protocol, exiting non-zero when it has errors.
///
/// Warnings do not fail the check: they are legal protocols that are probably
/// a mistake, and a CI job that failed on them would be turned off.
pub fn check(path: &Path) -> Result<()> {
    let (protocol, resolved) = crate::protocol_file::read_checked(path)?;
    println!("{} - {}", protocol.name, protocol.summary());
    println!("{}", resolved.display());

    let diagnostics = carp_protocol::validate(&protocol);
    let (errors, warnings, notices) = carp_protocol::validate::counts(&diagnostics);

    for diagnostic in &diagnostics {
        println!(
            "  {:<7} {:<28} {}",
            diagnostic.severity.label(),
            diagnostic.location,
            diagnostic.message
        );
        if let Some(hint) = &diagnostic.hint {
            println!("          {hint}");
        }
    }

    println!("\n{errors} error(s), {warnings} warning(s), {notices} notice(s)");

    if diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        bail!("{} is not ready to deploy", resolved.display());
    }
    Ok(())
}

/// Print a protocol's shape: its devices, tasks and schedules.
///
/// A summary rather than the JSON, because `cat` already prints the JSON and
/// what is hard to see there is how the pieces connect.
pub fn show(path: &Path) -> Result<()> {
    let (protocol, resolved) = crate::protocol_file::read_checked(path)?;

    println!("{}", protocol.name);
    println!("  file      {}", resolved.display());
    println!("  id        {}", protocol.id);
    println!("  revision  {}", protocol.version);
    println!("  owner     {}", protocol.owner_id);
    if let Some(description) = &protocol.description {
        println!("  about     {description}");
    }

    println!("\ndevices");
    for device in protocol.devices() {
        let placement = if device.is_primary() {
            "primary"
        } else {
            "connected"
        };
        println!(
            "  {:<28} {:<24} {placement}",
            device.role_name(),
            device.type_label()
        );
    }

    println!("\ntasks");
    for task in &protocol.tasks {
        println!(
            "  {:<28} {:<24} {} measure(s)",
            task.name(),
            task.type_label(),
            task.measures().len()
        );
        for control in protocol.controls_for_task(task.name()) {
            let schedule = protocol
                .triggers
                .get(&control.trigger_id)
                .map(carp_protocol::Trigger::schedule_label)
                .unwrap_or_else(|| "a missing trigger".to_owned());
            println!(
                "      {schedule}, on {}",
                control.destination_device_role_name
            );
        }
    }

    if !protocol.participant_roles.is_empty() {
        println!("\nparticipants");
        for role in &protocol.participant_roles {
            let asked: Vec<&str> = protocol
                .expected_participant_data
                .iter()
                .filter(|expected| {
                    expected
                        .assigned_to
                        .role_names()
                        .is_none_or(|names| names.contains(&role.role))
                })
                .map(|expected| carp_protocol::node::short_type(expected.input_data_type()))
                .collect();
            println!("  {:<28} {}", role.role, asked.join(", "));
        }
    }

    let (errors, warnings, _) =
        carp_protocol::validate::counts(&carp_protocol::validate(&protocol));
    println!("\n{errors} error(s), {warnings} warning(s) - `carp protocol check` for detail");
    Ok(())
}
