use crate::CliError;
use astra_control::Node;
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum NodeCommands {
    Status,
}

pub fn run(command: NodeCommands) -> Result<(), CliError> {
    match command {
        NodeCommands::Status => node_status(),
    }
}

fn node_status() -> Result<(), CliError> {
    let node = Node::mac();
    println!(
        "{}",
        serde_json::to_string_pretty(&node).map_err(|e| e.to_string())?
    );
    Ok(())
}
