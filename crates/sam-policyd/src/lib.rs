use sam_ipc::{
    now_unix_secs, sign_token, verify_token_signature, CapabilityToken, Operation, PolicyVerdict,
    RiskTier, SamError,
};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Hardcoded non-overridable sensitive path prefixes denied to autonomous agents.
const DENIED_PREFIXES: &[&str] = &[
    "/etc/shadow",
    "/etc/sudoers",
    "/boot/efi",
    "/.ssh",
    "/root",
];

#[derive(Debug, Clone)]
pub struct PolicyEngine {
    signing_secret: Vec<u8>,
    /// CDT parent -> children map for cascading revocation
    cdt_children: HashMap<String, Vec<String>>,
    /// Remaining uses per token_id
    remaining_uses: HashMap<String, u32>,
    /// Explicitly revoked token IDs
    revoked: HashSet<String>,
}

impl PolicyEngine {
    pub fn new(signing_secret: Vec<u8>) -> Self {
        Self {
            signing_secret,
            cdt_children: HashMap::new(),
            remaining_uses: HashMap::new(),
            revoked: HashSet::new(),
        }
    }

    /// Evaluate policy verdict for an operation and optional target resource.
    pub fn evaluate(&self, op: &Operation) -> PolicyVerdict {
        if let Some(target) = op.target_resource() {
            let norm = target.replace('\\', "/");
            for denied in DENIED_PREFIXES {
                if norm.starts_with(denied) || norm.contains("/.ssh/") || norm.ends_with("/.ssh") {
                    return PolicyVerdict::Deny;
                }
            }
        }

        match op.risk_tier() {
            RiskTier::Tier0Telemetry | RiskTier::Tier1ScopedRead => PolicyVerdict::Allow,
            RiskTier::Tier2StateChange | RiskTier::Tier3Sensitive => PolicyVerdict::RequireApproval,
        }
    }

    /// Issue a scoped capability token (after evaluation / user approval).
    pub fn issue_token(
        &mut self,
        subject: &str,
        task_id: &str,
        action: &str,
        resource_prefix: Option<String>,
        max_uses: u32,
        ttl_secs: u64,
        approved: bool,
        op_for_eval: &Operation,
    ) -> Result<CapabilityToken, SamError> {
        match self.evaluate(op_for_eval) {
            PolicyVerdict::Deny => {
                return Err(SamError::ApprovalDenied(format!(
                    "Operation '{}' on {:?} is unconditionally denied by policy",
                    action, resource_prefix
                )));
            }
            PolicyVerdict::RequireApproval if !approved => {
                return Err(SamError::ApprovalRequired(format!(
                    "Operation '{}' requires explicit user approval",
                    action
                )));
            }
            _ => {}
        }

        let now = now_unix_secs();
        let token_id = format!("cap-{}", Uuid::new_v4());
        let mut token = CapabilityToken {
            token_id: token_id.clone(),
            parent_token_id: None,
            subject: subject.to_string(),
            task_id: task_id.to_string(),
            action: action.to_string(),
            resource_prefix,
            max_uses,
            issued_at_unix: now,
            expires_at_unix: now.saturating_add(ttl_secs),
            signature_hex: String::new(),
        };
        sign_token(&mut token, &self.signing_secret);
        self.remaining_uses.insert(token_id, max_uses);
        Ok(token)
    }

    /// Derive an attenuated child token from a valid parent token (CDT).
    pub fn derive_token(
        &mut self,
        parent: &CapabilityToken,
        child_action: &str,
        child_prefix: Option<String>,
        child_max_uses: u32,
        child_ttl_secs: u64,
    ) -> Result<CapabilityToken, SamError> {
        self.validate_token_only(parent)?;

        // Enforce attenuation: child TTL cannot exceed parent expiration
        let now = now_unix_secs();
        let child_exp = now.saturating_add(child_ttl_secs).min(parent.expires_at_unix);
        let uses = child_max_uses.min(parent.max_uses);

        // Enforce prefix attenuation if parent has a prefix
        if let Some(ref p_pref) = parent.resource_prefix {
            match &child_prefix {
                Some(c_pref) if c_pref.starts_with(p_pref) => {}
                _ => {
                    return Err(SamError::ScopeMismatch(
                        "Derived token cannot expand parent resource_prefix".into(),
                    ))
                }
            }
        }

        let child_id = format!("cap-{}", Uuid::new_v4());
        let mut child = CapabilityToken {
            token_id: child_id.clone(),
            parent_token_id: Some(parent.token_id.clone()),
            subject: parent.subject.clone(),
            task_id: parent.task_id.clone(),
            action: child_action.to_string(),
            resource_prefix: child_prefix,
            max_uses: uses,
            issued_at_unix: now,
            expires_at_unix: child_exp,
            signature_hex: String::new(),
        };
        sign_token(&mut child, &self.signing_secret);
        self.cdt_children
            .entry(parent.token_id.clone())
            .or_default()
            .push(child_id.clone());
        self.remaining_uses.insert(child_id, uses);
        Ok(child)
    }

    /// Cascading CDT revocation: revokes token and all derived descendants.
    pub fn revoke_tree(&mut self, token_id: &str) {
        let mut stack = vec![token_id.to_string()];
        while let Some(id) = stack.pop() {
            if self.revoked.insert(id.clone()) {
                if let Some(children) = self.cdt_children.get(&id) {
                    for c in children {
                        stack.push(c.clone());
                    }
                }
            }
        }
    }

    pub fn validate_token_only(&self, token: &CapabilityToken) -> Result<(), SamError> {
        if !verify_token_signature(token, &self.signing_secret) {
            return Err(SamError::InvalidToken("Invalid HMAC signature".into()));
        }
        if self.revoked.contains(&token.token_id) {
            return Err(SamError::TokenRevoked);
        }
        if token.is_expired(now_unix_secs()) {
            return Err(SamError::TokenExpired);
        }
        Ok(())
    }

    /// Validate and consume one use of a capability token for a specific operation.
    pub fn authorize_and_consume(
        &mut self,
        token: &CapabilityToken,
        op: &Operation,
    ) -> Result<(), SamError> {
        self.validate_token_only(token)?;

        if token.action != op.action_name() {
            return Err(SamError::ScopeMismatch(format!(
                "Token action '{}' does not match '{}'",
                token.action,
                op.action_name()
            )));
        }

        if let Some(ref prefix) = token.resource_prefix {
            let target = op.target_resource().ok_or_else(|| {
                SamError::ScopeMismatch("Operation has no target resource".into())
            })?;
            if !target.starts_with(prefix) {
                return Err(SamError::ScopeMismatch(format!(
                    "Target '{}' outside token prefix '{}'",
                    target, prefix
                )));
            }
        }

        let rem = self
            .remaining_uses
            .get_mut(&token.token_id)
            .ok_or_else(|| SamError::InvalidToken("Unknown token_id".into()))?;
        if *rem == 0 {
            return Err(SamError::TokenRevoked);
        }
        *rem -= 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deny_sensitive_paths_and_require_approval_for_mutations() {
        let mut engine = PolicyEngine::new(b"secret-key-for-policy-engine-test".to_vec());
        let op_ssh = Operation::FsReadRange {
            path: "/home/user/.ssh/id_ed25519".into(),
            max_bytes: 128,
        };
        assert_eq!(engine.evaluate(&op_ssh), PolicyVerdict::Deny);
        assert!(matches!(
            engine.issue_token("agent", "t1", "fs.read_range", None, 1, 60, true, &op_ssh),
            Err(SamError::ApprovalDenied(_))
        ));

        let op_write = Operation::FsWriteAtomic {
            path: "/tmp/sam/demo.txt".into(),
            content: "hello".into(),
        };
        assert_eq!(engine.evaluate(&op_write), PolicyVerdict::RequireApproval);
        assert!(matches!(
            engine.issue_token("agent", "t1", "fs.write_atomic", Some("/tmp/sam".into()), 1, 60, false, &op_write),
            Err(SamError::ApprovalRequired(_))
        ));
    }

    #[test]
    fn cdt_derivation_and_cascading_revocation() {
        let mut engine = PolicyEngine::new(b"secret-key-for-policy-engine-test".to_vec());
        let op_read = Operation::FsReadRange {
            path: "/tmp/sam/a.txt".into(),
            max_bytes: 64,
        };
        let parent = engine
            .issue_token(
                "agent",
                "t2",
                "fs.read_range",
                Some("/tmp/sam".into()),
                5,
                120,
                false,
                &op_read,
            )
            .unwrap();

        let child = engine
            .derive_token(&parent, "fs.read_range", Some("/tmp/sam/sub".into()), 2, 60)
            .unwrap();

        // Attempting to expand prefix must fail
        assert!(matches!(
            engine.derive_token(&parent, "fs.read_range", Some("/tmp".into()), 1, 60),
            Err(SamError::ScopeMismatch(_))
        ));

        // Revoking parent cascades to child
        engine.revoke_tree(&parent.token_id);
        assert_eq!(engine.validate_token_only(&child), Err(SamError::TokenRevoked));
    }
}
