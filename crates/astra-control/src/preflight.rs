use super::handoff::Handoff;
use super::ControlError;
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PreflightResult {
    pub handoff_id: String,
    pub passed: bool,
    pub checks: Vec<Check>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Check {
    pub name: String,
    pub passed: bool,
    pub expected: String,
    pub observed: String,
}

impl PreflightResult {
    pub fn failed_checks(&self) -> Vec<&Check> {
        self.checks.iter().filter(|c| !c.passed).collect()
    }
}

pub fn run(handoff: &Handoff) -> std::result::Result<PreflightResult, ControlError> {
    let mut checks = Vec::new();
    let repo = std::path::Path::new(&handoff.source.repository);

    let exists = repo.exists();
    checks.push(Check {
        name: "repository_exists".into(),
        passed: exists,
        expected: handoff.source.repository.clone(),
        observed: if exists {
            "present".into()
        } else {
            "missing".into()
        },
    });

    if exists {
        let branch_output = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["branch", "--show-current"])
            .output();

        if let Ok(output) = branch_output {
            let current = String::from_utf8_lossy(&output.stdout).trim().to_string();
            checks.push(Check {
                name: "branch".into(),
                passed: current == handoff.source.branch,
                expected: handoff.source.branch.clone(),
                observed: current.clone(),
            });

            if current == handoff.source.branch {
                let head_output = Command::new("git")
                    .arg("-C")
                    .arg(repo)
                    .args(["rev-parse", "HEAD"])
                    .output();

                if let Ok(head_output) = head_output {
                    let observed_head = String::from_utf8_lossy(&head_output.stdout)
                        .trim()
                        .to_string();
                    checks.push(Check {
                        name: "head".into(),
                        passed: observed_head == handoff.source.expected_head,
                        expected: handoff.source.expected_head.clone(),
                        observed: observed_head,
                    });
                }
            }

            let dirty_output = Command::new("git")
                .arg("-C")
                .arg(repo)
                .args(["status", "--porcelain"])
                .output();

            if let Ok(dirty_output) = dirty_output {
                let dirty_text = String::from_utf8_lossy(&dirty_output.stdout)
                    .trim()
                    .to_string();
                checks.push(Check {
                    name: "working_tree".into(),
                    passed: dirty_text.is_empty(),
                    expected: "clean".into(),
                    observed: if dirty_text.is_empty() {
                        "clean".into()
                    } else {
                        dirty_text
                    },
                });
            }
        }
    }

    let passed = checks.iter().all(|c| c.passed);
    Ok(PreflightResult {
        handoff_id: handoff.id.clone(),
        passed,
        checks,
    })
}
