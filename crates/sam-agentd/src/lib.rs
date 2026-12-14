use sam_authorityd::AuthorityService;
use sam_eventd::EventBus;
use sam_ipc::{AuthorityRequest, EpistemicClass, Operation, SamError};
use sam_policyd::PolicyEngine;
use sam_verifyd::Verifier;

#[derive(Debug, Clone)]
pub struct AgentOutcome {
    pub task_id: String,
    pub epistemic_class: EpistemicClass,
    pub summary: String,
}

/// Unprivileged local AI orchestrator:
/// Separates planning -> policy token request -> authority execution -> independent verification.
pub struct LocalAgentOrchestrator;

impl LocalAgentOrchestrator {
    /// Executes a planned Operation through the full capability-governed and verified pipeline.
    pub fn execute_verified_action(
        policy: &mut PolicyEngine,
        events: &mut EventBus,
        task_id: &str,
        resource_prefix: Option<String>,
        approved: bool,
        op: Operation,
    ) -> Result<AgentOutcome, SamError> {
        let token = policy.issue_token(
            "sam-agentd",
            task_id,
            op.action_name(),
            resource_prefix,
            1,
            60,
            approved,
            &op,
        )?;

        let resp = AuthorityService::execute(
            Some(policy),
            events,
            AuthorityRequest {
                request_id: format!("req-{}", task_id),
                token,
                operation: op.clone(),
            },
        )?;

        // Independent verification for state-changing operations
        if let Operation::FsWriteAtomic { path, .. } = &op {
            let expected_sha = resp.observed_state["sha256"]
                .as_str()
                .ok_or_else(|| SamError::ExecutionFailed("Missing sha256 in observed_state".into()))?;
            Verifier::verify_file_sha256(events, task_id, path, expected_sha)?;
            return Ok(AgentOutcome {
                task_id: task_id.to_string(),
                epistemic_class: EpistemicClass::VerifiedResult,
                summary: format!("Verified write to {} (sha256={})", path, expected_sha),
            });
        }

        Ok(AgentOutcome {
            task_id: task_id.to_string(),
            epistemic_class: EpistemicClass::ObservedFact,
            summary: format!("Observed execution of {}", op.action_name()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_cannot_bypass_approval_and_gets_verified_result_when_approved() {
        let mut policy = PolicyEngine::new(b"agent-test-secret-32-bytes-long!".to_vec());
        let mut events = EventBus::new(32, None);
        let dir = std::env::temp_dir().join("sam_agentd_test");
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("note.md");
        let file_str = file.to_string_lossy().to_string();
        let pref_str = dir.to_string_lossy().to_string();

        let op = Operation::FsWriteAtomic {
            path: file_str.clone(),
            content: "# SAM OS\nVerified.".into(),
        };

        // Unapproved mutation must be blocked
        let blocked = LocalAgentOrchestrator::execute_verified_action(
            &mut policy,
            &mut events,
            "t-unapproved",
            Some(pref_str.clone()),
            false,
            op.clone(),
        );
        assert!(matches!(blocked, Err(SamError::ApprovalRequired(_))));

        // Approved mutation succeeds and returns VerifiedResult
        let ok = LocalAgentOrchestrator::execute_verified_action(
            &mut policy,
            &mut events,
            "t-approved",
            Some(pref_str),
            true,
            op,
        )
        .unwrap();
        assert_eq!(ok.epistemic_class, EpistemicClass::VerifiedResult);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
