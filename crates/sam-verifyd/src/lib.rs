use sam_eventd::EventBus;
use sam_ipc::{EpistemicClass, SamError};
use sha2::{Digest, Sha256};
use std::fs;

pub struct Verifier;

impl Verifier {
    /// Independently verifies that a file exists on disk and matches the expected SHA-256 digest.
    pub fn verify_file_sha256(
        events: &mut EventBus,
        task_id: &str,
        path: &str,
        expected_sha256: &str,
    ) -> Result<(), SamError> {
        let bytes = fs::read(path)
            .map_err(|e| SamError::ExecutionFailed(format!("verify read failed: {}", e)))?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let actual_sha = hex::encode(hasher.finalize());

        if actual_sha != expected_sha256 {
            events.emit(
                "sam-verifyd",
                "verify",
                "verify.failed",
                EpistemicClass::VerifiedResult,
                Some(task_id.to_string()),
                serde_json::json!({
                    "path": path,
                    "expected_sha256": expected_sha256,
                    "actual_sha256": actual_sha
                }),
            );
            return Err(SamError::ExecutionFailed(
                "Postcondition SHA-256 mismatch".into(),
            ));
        }

        events.emit(
            "sam-verifyd",
            "verify",
            "verify.passed",
            EpistemicClass::VerifiedResult,
            Some(task_id.to_string()),
            serde_json::json!({
                "path": path,
                "sha256": actual_sha,
                "bytes": bytes.len()
            }),
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mismatch_and_confirms_valid_file() {
        let mut events = EventBus::new(16, None);
        let path = std::env::temp_dir().join("sam_verify_test.txt");
        fs::write(&path, b"verified-content").unwrap();
        let mut hasher = Sha256::new();
        hasher.update(b"verified-content");
        let good_sha = hex::encode(hasher.finalize());

        assert!(Verifier::verify_file_sha256(
            &mut events,
            "t-v1",
            &path.to_string_lossy(),
            &good_sha
        )
        .is_ok());

        assert!(Verifier::verify_file_sha256(
            &mut events,
            "t-v2",
            &path.to_string_lossy(),
            "0000deadbeef"
        )
        .is_err());

        let _ = fs::remove_file(&path);
    }
}
