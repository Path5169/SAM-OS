use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

type HmacSha256 = Hmac<Sha256>;

/// Mandatory epistemic classification for all SAM OS telemetry and AI outputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EpistemicClass {
    ObservedFact,
    VerifiedResult,
    Inference,
    Unknown,
}

/// Deterministic policy evaluation verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PolicyVerdict {
    Allow,
    Deny,
    RequireApproval,
}

/// Risk classification for operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskTier {
    Tier0Telemetry = 0,
    Tier1ScopedRead = 1,
    Tier2StateChange = 2,
    Tier3Sensitive = 3,
}

/// Typed system operations supported by sam-authorityd (no raw shell execution).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", content = "params", rename_all = "snake_case")]
pub enum Operation {
    ProcessList,
    HwInventory,
    ServiceStatus { unit: String },
    FsStat { path: String },
    FsReadRange { path: String, max_bytes: usize },
    FsWriteAtomic { path: String, content: String },
    ServiceRestart { unit: String },
    SystemSnapshotCreate { label: String },
}

impl Operation {
    pub fn action_name(&self) -> &'static str {
        match self {
            Operation::ProcessList => "process.list",
            Operation::HwInventory => "hw.inventory",
            Operation::ServiceStatus { .. } => "service.status",
            Operation::FsStat { .. } => "fs.stat",
            Operation::FsReadRange { .. } => "fs.read_range",
            Operation::FsWriteAtomic { .. } => "fs.write_atomic",
            Operation::ServiceRestart { .. } => "service.restart",
            Operation::SystemSnapshotCreate { .. } => "system.snapshot_create",
        }
    }

    pub fn risk_tier(&self) -> RiskTier {
        match self {
            Operation::ProcessList | Operation::HwInventory | Operation::ServiceStatus { .. } => {
                RiskTier::Tier0Telemetry
            }
            Operation::FsStat { .. } | Operation::FsReadRange { .. } => RiskTier::Tier1ScopedRead,
            Operation::FsWriteAtomic { .. } | Operation::ServiceRestart { .. } => {
                RiskTier::Tier2StateChange
            }
            Operation::SystemSnapshotCreate { .. } => RiskTier::Tier3Sensitive,
        }
    }

    pub fn target_resource(&self) -> Option<&str> {
        match self {
            Operation::FsStat { path }
            | Operation::FsReadRange { path, .. }
            | Operation::FsWriteAtomic { path, .. } => Some(path.as_str()),
            Operation::ServiceStatus { unit } | Operation::ServiceRestart { unit } => {
                Some(unit.as_str())
            }
            Operation::SystemSnapshotCreate { label } => Some(label.as_str()),
            Operation::ProcessList | Operation::HwInventory => None,
        }
    }
}

/// Scoped, time-bounded capability token issued by sam-policyd.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityToken {
    pub token_id: String,
    pub parent_token_id: Option<String>,
    pub subject: String,
    pub task_id: String,
    pub action: String,
    pub resource_prefix: Option<String>,
    pub max_uses: u32,
    pub issued_at_unix: u64,
    pub expires_at_unix: u64,
    pub signature_hex: String,
}

impl CapabilityToken {
    pub fn canonical_payload(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.token_id,
            self.parent_token_id.as_deref().unwrap_or(""),
            self.subject,
            self.task_id,
            self.action,
            self.resource_prefix.as_deref().unwrap_or(""),
            self.max_uses,
            self.issued_at_unix,
            self.expires_at_unix
        )
    }

    pub fn is_expired(&self, now_unix: u64) -> bool {
        now_unix > self.expires_at_unix
    }
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn sign_token(token: &mut CapabilityToken, secret: &[u8]) {
    let mut mac = HmacSha256::new_from_slice(secret).expect("HMAC key length is valid");
    mac.update(token.canonical_payload().as_bytes());
    token.signature_hex = hex::encode(mac.finalize().into_bytes());
}

pub fn verify_token_signature(token: &CapabilityToken, secret: &[u8]) -> bool {
    let Ok(sig_bytes) = hex::decode(&token.signature_hex) else {
        return false;
    };
    let mut mac = HmacSha256::new_from_slice(secret).expect("HMAC key length is valid");
    mac.update(token.canonical_payload().as_bytes());
    mac.verify_slice(&sig_bytes).is_ok()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorityRequest {
    pub request_id: String,
    pub token: CapabilityToken,
    pub operation: Operation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorityResponse {
    pub request_id: String,
    pub status: String,
    pub observed_state: serde_json::Value,
    pub audit_event_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventRecord {
    pub event_id: String,
    pub timestamp_unix: u64,
    pub source_unit: String,
    pub domain: String,
    pub event_type: String,
    pub epistemic_class: EpistemicClass,
    pub correlation_id: Option<String>,
    pub payload: serde_json::Value,
}

/// Wire protocol messages for cross-process Policy daemon IPC.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum PolicyRpcRequest {
    IssueToken {
        subject: String,
        task_id: String,
        action: String,
        resource_prefix: Option<String>,
        max_uses: u32,
        ttl_secs: u64,
        approved: bool,
        operation: Operation,
    },
    AuthorizeAndConsume {
        token: CapabilityToken,
        operation: Operation,
    },
    RevokeTree {
        token_id: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PolicyRpcResponse {
    Token { token: CapabilityToken },
    Ok,
    Err { error: SamError },
}

/// Wire protocol messages for cross-process Event daemon IPC.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum EventRpcRequest {
    Emit {
        source_unit: String,
        domain: String,
        event_type: String,
        epistemic_class: EpistemicClass,
        correlation_id: Option<String>,
        payload: serde_json::Value,
    },
    Recent {
        limit: usize,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum EventRpcResponse {
    Emitted { event: EventRecord },
    Events { events: Vec<EventRecord> },
    Err { error: String },
}

/// Helper to perform a single newline-delimited JSON-RPC call over a local socket.
/// (Uses Unix domain sockets on Linux systemd units in production; 127.0.0.1 TCP for cross-platform dev/tests.)
pub async fn rpc_call<Req: Serialize, Resp: for<'de> Deserialize<'de>>(
    addr: &str,
    req: &Req,
) -> Result<Resp, SamError> {
    let stream = TcpStream::connect(addr)
        .await
        .map_err(|_| SamError::PolicyUnavailable)?;
    let (reader, mut writer) = stream.into_split();
    let line = serde_json::to_string(req)
        .map_err(|e| SamError::ValidationFailed(e.to_string()))?;
    writer
        .write_all(format!("{}\n", line).as_bytes())
        .await
        .map_err(|e| SamError::ExecutionFailed(e.to_string()))?;
    writer
        .flush()
        .await
        .map_err(|e| SamError::ExecutionFailed(e.to_string()))?;

    let mut buf_reader = BufReader::new(reader);
    let mut resp_line = String::new();
    buf_reader
        .read_line(&mut resp_line)
        .await
        .map_err(|e| SamError::ExecutionFailed(e.to_string()))?;

    serde_json::from_str(&resp_line).map_err(|e| SamError::ExecutionFailed(e.to_string()))
}

#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SamError {
    #[error("ERR_INVALID_TOKEN: {0}")]
    InvalidToken(String),
    #[error("ERR_TOKEN_EXPIRED")]
    TokenExpired,
    #[error("ERR_TOKEN_REVOKED")]
    TokenRevoked,
    #[error("ERR_SCOPE_MISMATCH: {0}")]
    ScopeMismatch(String),
    #[error("ERR_APPROVAL_DENIED: {0}")]
    ApprovalDenied(String),
    #[error("ERR_APPROVAL_REQUIRED: {0}")]
    ApprovalRequired(String),
    #[error("ERR_POLICY_UNAVAILABLE")]
    PolicyUnavailable,
    #[error("ERR_VALIDATION_FAILED: {0}")]
    ValidationFailed(String),
    #[error("ERR_EXECUTION_FAILED: {0}")]
    ExecutionFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_signing_and_tamper_detection() {
        let secret = b"sam-test-signing-key-32-bytes-ok";
        let now = now_unix_secs();
        let mut tok = CapabilityToken {
            token_id: "cap-1".into(),
            parent_token_id: None,
            subject: "sam-agentd".into(),
            task_id: "task-1".into(),
            action: "fs.read_range".into(),
            resource_prefix: Some("/tmp/sam".into()),
            max_uses: 3,
            issued_at_unix: now,
            expires_at_unix: now + 60,
            signature_hex: String::new(),
        };
        sign_token(&mut tok, secret);
        assert!(verify_token_signature(&tok, secret));

        let mut tampered = tok.clone();
        tampered.action = "fs.write_atomic".into();
        assert!(!verify_token_signature(&tampered, secret));
    }
}
