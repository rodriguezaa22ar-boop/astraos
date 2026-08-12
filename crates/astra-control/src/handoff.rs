use crate::ControlError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum HandoffStatus {
    Draft,
    Authorized,
    Accepted,
    Preflighted,
    Executing,
    Validating,
    Reported,
    Verified,
    Closed,
    Blocked,
    Escalated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Handoff {
    pub id: String,
    pub status: HandoffStatus,
    pub controller: String,
    pub executor: String,
    pub project: String,
    pub source: Source,
    pub objective: String,
    pub permissions: Permissions,
    pub validation: Vec<String>,
    pub return_to: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub repository: String,
    pub branch: String,
    pub expected_head: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permissions {
    pub allow: Vec<String>,
    pub deny: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffReport {
    pub observed_start_state: serde_json::Value,
    pub commands: Vec<String>,
    pub results: Vec<String>,
    pub network_bindings: Vec<String>,
    pub repository_state: serde_json::Value,
    pub unresolved: Vec<String>,
}

pub type ControlResult<T> = std::result::Result<T, ControlError>;

impl Handoff {
    pub fn new(
        controller: impl Into<String>,
        executor: impl Into<String>,
        project: impl Into<String>,
        source: Source,
        objective: impl Into<String>,
        permissions: Permissions,
        validation: Vec<String>,
        return_to: impl Into<String>,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            id: format!(
                "HANDOFF-{}",
                Uuid::new_v4().simple().to_string().to_uppercase()
            ),
            status: HandoffStatus::Authorized,
            controller: controller.into(),
            executor: executor.into(),
            project: project.into(),
            source,
            objective: objective.into(),
            permissions,
            validation,
            return_to: return_to.into(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    pub fn transitions(mut self, next: HandoffStatus) -> ControlResult<Self> {
        let allowed = match self.status {
            HandoffStatus::Draft => vec![HandoffStatus::Authorized],
            HandoffStatus::Authorized => vec![HandoffStatus::Accepted, HandoffStatus::Blocked],
            HandoffStatus::Accepted => vec![HandoffStatus::Preflighted, HandoffStatus::Blocked],
            HandoffStatus::Preflighted => vec![HandoffStatus::Executing, HandoffStatus::Blocked],
            HandoffStatus::Executing => vec![HandoffStatus::Validating, HandoffStatus::Blocked],
            HandoffStatus::Validating => vec![HandoffStatus::Reported, HandoffStatus::Blocked],
            HandoffStatus::Reported => vec![HandoffStatus::Verified, HandoffStatus::Escalated],
            HandoffStatus::Verified => vec![HandoffStatus::Closed],
            HandoffStatus::Blocked => vec![HandoffStatus::Escalated, HandoffStatus::Executing],
            HandoffStatus::Escalated => vec![HandoffStatus::Authorized, HandoffStatus::Closed],
            HandoffStatus::Closed => vec![],
        };

        if allowed.contains(&next) {
            self.status = next;
            self.updated_at = chrono::Utc::now().to_rfc3339();
            Ok(self)
        } else {
            Err(ControlError::InvalidTransition {
                from: format!("{:?}", self.status),
                to: format!("{:?}", next),
            })
        }
    }
}
