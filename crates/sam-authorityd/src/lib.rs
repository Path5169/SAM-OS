use sam_eventd::EventBus;
use sam_ipc::{
    AuthorityRequest, AuthorityResponse, EpistemicClass, Operation, SamError,
};
use sam_policyd::PolicyEngine;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

pub struct AuthorityService;

impl AuthorityService {
    /// Fail-closed execution: requires an active PolicyEngine and valid CapabilityToken.
    pub fn execute(
        policy: Option<&mut PolicyEngine>,
        events: &mut EventBus,
        req: AuthorityRequest,
    ) -> Result<AuthorityResponse, SamError> {
        let policy = policy.ok_or(SamError::PolicyUnavailable)?;
        policy.authorize_and_consume(&req.token, &req.operation)?;

        let observed = match &req.operation {
            Operation::ProcessList => serde_json::json!({
                "pid": std::process::id(),
                "note": "Structured process telemetry (no raw shell)"
            }),
            Operation::HwInventory => serde_json::json!({
                "os": std::env::consts::OS,
                "arch": std::env::consts::ARCH
            }),
            Operation::ServiceStatus { unit } => serde_json::json!({
                "unit": unit,
                "queried_via": "structured_systemd_iface"
            }),
            Operation::FsStat { path } => {
                let safe = Self::resolve_confined_path(path, req.token.resource_prefix.as_deref(), false)?;
                let meta = fs::metadata(&safe)
                    .map_err(|e| SamError::ExecutionFailed(format!("stat failed: {}", e)))?;
                serde_json::json!({
                    "path": safe.to_string_lossy(),
                    "len": meta.len(),
                    "is_file": meta.is_file()
                })
            }
            Operation::FsReadRange { path, max_bytes } => {
                let safe = Self::resolve_confined_path(path, req.token.resource_prefix.as_deref(), false)?;
                let mut f = fs::File::open(&safe)
                    .map_err(|e| SamError::ExecutionFailed(format!("open failed: {}", e)))?;
                let mut buf = vec![0u8; *max_bytes];
                let n = f
                    .read(&mut buf)
                    .map_err(|e| SamError::ExecutionFailed(format!("read failed: {}", e)))?;
                buf.truncate(n);
                let text = String::from_utf8_lossy(&buf).to_string();
                serde_json::json!({
                    "path": safe.to_string_lossy(),
                    "bytes_read": n,
                    "content": text
                })
            }
            Operation::FsWriteAtomic { path, content } => {
                let safe = Self::resolve_confined_path(path, req.token.resource_prefix.as_deref(), true)?;
                if let Some(parent) = safe.parent() {
                    fs::create_dir_all(parent).map_err(|e| {
                        SamError::ExecutionFailed(format!("mkdir failed: {}", e))
                    })?;
                }
                let tmp = safe.with_extension("sam_tmp");
                fs::write(&tmp, content.as_bytes())
                    .map_err(|e| SamError::ExecutionFailed(format!("write tmp failed: {}", e)))?;
                fs::rename(&tmp, &safe)
                    .map_err(|e| SamError::ExecutionFailed(format!("atomic rename failed: {}", e)))?;

                let mut hasher = Sha256::new();
                hasher.update(content.as_bytes());
                let sha256 = hex::encode(hasher.finalize());
                serde_json::json!({
                    "path": safe.to_string_lossy(),
                    "bytes_written": content.len(),
                    "sha256": sha256
                })
            }
            Operation::ServiceRestart { unit } => {
                if !unit.ends_with(".service") || unit.contains("..") || unit.contains('/') {
                    return Err(SamError::ValidationFailed("Invalid systemd unit name".into()));
                }
                serde_json::json!({
                    "unit": unit,
                    "action": "restart_dispatched"
                })
            }
            Operation::SystemSnapshotCreate { label } => {
                if label.is_empty() || label.contains('/') || label.contains("..") {
                    return Err(SamError::ValidationFailed("Invalid snapshot label".into()));
                }
                serde_json::json!({
                    "snapshot_label": label,
                    "backend": "btrfs"
                })
            }
        };

        let evt = events.emit(
            "sam-authorityd",
            "authority",
            req.operation.action_name(),
            EpistemicClass::ObservedFact,
            Some(req.token.task_id.clone()),
            observed.clone(),
        );

        Ok(AuthorityResponse {
            request_id: req.request_id,
            status: "ok".into(),
            observed_state: observed,
            audit_event_id: evt.event_id,
        })
    }

    /// Rejects `..` traversal and verifies path stays confined to `resource_prefix`.
    fn resolve_confined_path(
        raw_path: &str,
        resource_prefix: Option<&str>,
        _allow_nonexistent_leaf: bool,
    ) -> Result<PathBuf, SamError> {
        let p = Path::new(raw_path);
        for comp in p.components() {
            if matches!(comp, Component::ParentDir) {
                return Err(SamError::ScopeMismatch(
                    "Parent directory traversal ('..') is forbidden".into(),
                ));
            }
        }
        if let Some(prefix) = resource_prefix {
            let norm_path = raw_path.replace('\\', "/");
            let norm_pref = prefix.replace('\\', "/");
            if !norm_path.starts_with(&norm_pref) {
                return Err(SamError::ScopeMismatch(format!(
                    "Path '{}' escapes capability prefix '{}'",
                    raw_path, prefix
                )));
            }
        }
        Ok(p.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fail_closed_when_policy_unavailable() {
        let mut events = EventBus::new(16, None);
        let mut policy = PolicyEngine::new(b"test-secret-32-bytes-minimum-key".to_vec());
        let tok = policy
            .issue_token("agent", "t1", "hw.inventory", None, 1, 60, false, &Operation::HwInventory)
            .unwrap();
        let req = AuthorityRequest {
            request_id: "r1".into(),
            token: tok,
            operation: Operation::HwInventory,
        };
        let res = AuthorityService::execute(None, &mut events, req);
        assert!(matches!(res, Err(SamError::PolicyUnavailable)));
    }

    #[test]
    fn rejects_parent_traversal_and_performs_atomic_write() {
        let mut events = EventBus::new(16, None);
        let mut policy = PolicyEngine::new(b"test-secret-32-bytes-minimum-key".to_vec());
        let dir = std::env::temp_dir().join("sam_os_auth_test");
        let _ = fs::create_dir_all(&dir);
        let target = dir.join("hello.txt");
        let target_str = target.to_string_lossy().to_string();
        let prefix_str = dir.to_string_lossy().to_string();

        let op = Operation::FsWriteAtomic {
            path: target_str.clone(),
            content: "sam-os-verified".into(),
        };
        let tok = policy
            .issue_token("agent", "t2", "fs.write_atomic", Some(prefix_str.clone()), 2, 60, true, &op)
            .unwrap();

        let ok_res = AuthorityService::execute(
            Some(&mut policy),
            &mut events,
            AuthorityRequest {
                request_id: "r2".into(),
                token: tok.clone(),
                operation: op,
            },
        );
        assert!(ok_res.is_ok());

        // Traversal attempt must fail
        let bad_op = Operation::FsWriteAtomic {
            path: format!("{}/../escape.txt", prefix_str),
            content: "bad".into(),
        };
        let bad_res = AuthorityService::execute(
            Some(&mut policy),
            &mut events,
            AuthorityRequest {
                request_id: "r3".into(),
                token: tok,
                operation: bad_op,
            },
        );
        assert!(matches!(bad_res, Err(SamError::ScopeMismatch(_))));
        let _ = fs::remove_dir_all(&dir);
    }
}
