use super::handoff::{Handoff, HandoffReport};
use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceBundle {
    pub handoff_id: String,
    pub generated_at: String,
    pub report: HandoffReport,
    pub validation: Vec<String>,
    pub result: EvidenceResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceResult {
    Complete,
    Partial,
    Failed,
}

pub fn build(handoff: &Handoff, report: HandoffReport, validation: Vec<String>) -> EvidenceBundle {
    let all_pass = validation
        .iter()
        .all(|v| v.to_lowercase().contains(":pass") || v == "pass");
    let any_pass = validation
        .iter()
        .any(|v| v.to_lowercase().contains(":pass") || v == "pass");

    let result = if report.unresolved.is_empty() && all_pass {
        EvidenceResult::Complete
    } else if any_pass {
        EvidenceResult::Partial
    } else {
        EvidenceResult::Failed
    };

    EvidenceBundle {
        handoff_id: handoff.id.clone(),
        generated_at: Utc::now().to_rfc3339(),
        report,
        validation,
        result,
    }
}
