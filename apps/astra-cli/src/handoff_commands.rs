use crate::CliError;
use astra_control::evidence::build;
use astra_control::handoff::{Handoff, HandoffReport, HandoffStatus, Permissions, Source};
use astra_control::preflight::run as preflight_run;
use clap::Subcommand;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Subcommand)]
pub enum HandoffCommands {
    Create {
        executor: String,
        project: String,
        repository: String,
        branch: String,
        expected_head: String,
        objective: String,
        allow: String,
        deny: String,
        validation: String,
    },
    Inspect {
        id: String,
    },
    Preflight {
        id: String,
    },
    Validate {
        id: String,
    },
}

pub fn run(command: HandoffCommands) -> Result<(), CliError> {
    match command {
        HandoffCommands::Create {
            executor,
            project,
            repository,
            branch,
            expected_head,
            objective,
            allow,
            deny,
            validation,
        } => create(
            executor,
            project,
            repository,
            branch,
            expected_head,
            objective,
            allow,
            deny,
            validation,
        ),
        HandoffCommands::Inspect { id } => inspect(id),
        HandoffCommands::Preflight { id } => preflight(id),
        HandoffCommands::Validate { id } => validate(id),
    }
}

fn control_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("astra")
        .join("control")
}

fn handoff_path(id: &str) -> PathBuf {
    control_dir()
        .join("handoffs")
        .join("active")
        .join(format!("{}.json", id))
}

fn split_csv(value: String) -> Vec<String> {
    value
        .split(',')
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .collect()
}

fn create(
    executor: String,
    project: String,
    repository: String,
    branch: String,
    expected_head: String,
    objective: String,
    allow: String,
    deny: String,
    validation: String,
) -> Result<(), CliError> {
    let source = Source {
        repository,
        branch,
        expected_head,
    };
    let permissions = Permissions {
        allow: split_csv(allow),
        deny: split_csv(deny),
    };
    let handoff = Handoff::new(
        "mac",
        executor.clone(),
        project,
        source,
        objective,
        permissions,
        split_csv(validation),
        "mac",
    );

    let dir = control_dir().join("handoffs").join("active");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.json", handoff.id));
    fs::write(
        path,
        serde_json::to_string_pretty(&handoff).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    println!("created {}", handoff.id);
    Ok(())
}

fn inspect(id: String) -> Result<(), CliError> {
    let path = handoff_path(&id);
    let data = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let handoff: Handoff = serde_json::from_str(&data).map_err(|e| e.to_string())?;
    println!(
        "{}",
        serde_json::to_string_pretty(&handoff).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn preflight(id: String) -> Result<(), CliError> {
    let path = handoff_path(&id);
    let data = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut handoff: Handoff = serde_json::from_str(&data).map_err(|e| e.to_string())?;

    let result = preflight_run(&handoff).map_err(|e| e.to_string())?;
    handoff = handoff
        .transitions(HandoffStatus::Preflighted)
        .map_err(|e| e.to_string())?;
    fs::write(
        path,
        serde_json::to_string_pretty(&handoff).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    println!(
        "{}",
        serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn validate(id: String) -> Result<(), CliError> {
    let path = handoff_path(&id);
    let data = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let handoff: Handoff = serde_json::from_str(&data).map_err(|e| e.to_string())?;

    println!("Enter validation results as JSON, or Ctrl+C to abort.");
    println!("Expected shape: {{\"observed_start_state\": {{}}, \"commands\": [], \"results\": [], \"network_bindings\": [], \"repository_state\": {{}}, \"unresolved\": []}}");
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .map_err(|e| e.to_string())?;

    let report: HandoffReport = serde_json::from_str(&input).map_err(|e| e.to_string())?;
    let validation = handoff.validation.clone();

    let evidence = build(&handoff, report, validation);
    println!(
        "{}",
        serde_json::to_string_pretty(&evidence).map_err(|e| e.to_string())?
    );
    Ok(())
}
