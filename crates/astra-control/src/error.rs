use thiserror::Error;

#[derive(Debug, Error)]
pub enum ControlError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("handoff not found: {0}")]
    HandoffNotFound(String),
    #[error("invalid state transition: {from} -> {to}")]
    InvalidTransition { from: String, to: String },
    #[error("preflight failed: {0}")]
    Preflight(String),
    #[error("lease conflict: {0}")]
    LeaseConflict(String),
}

pub type Result<T> = std::result::Result<T, ControlError>;
