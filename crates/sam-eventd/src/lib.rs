use sam_ipc::{now_unix_secs, EpistemicClass, EventRecord};
use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use uuid::Uuid;

pub struct EventBus {
    capacity: usize,
    ring: VecDeque<EventRecord>,
    audit_log_path: Option<PathBuf>,
}

impl EventBus {
    pub fn new(capacity: usize, audit_log_path: Option<PathBuf>) -> Self {
        Self {
            capacity,
            ring: VecDeque::with_capacity(capacity),
            audit_log_path,
        }
    }

    pub fn emit(
        &mut self,
        source_unit: &str,
        domain: &str,
        event_type: &str,
        epistemic_class: EpistemicClass,
        correlation_id: Option<String>,
        payload: serde_json::Value,
    ) -> EventRecord {
        let record = EventRecord {
            event_id: format!("evt-{}", Uuid::new_v4()),
            timestamp_unix: now_unix_secs(),
            source_unit: source_unit.to_string(),
            domain: domain.to_string(),
            event_type: event_type.to_string(),
            epistemic_class,
            correlation_id,
            payload,
        };

        if self.ring.len() >= self.capacity {
            self.ring.pop_front();
        }
        self.ring.push_back(record.clone());

        if let Some(ref path) = self.audit_log_path {
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
                if let Ok(line) = serde_json::to_string(&record) {
                    let _ = writeln!(f, "{}", line);
                }
            }
        }
        record
    }

    pub fn recent(&self, limit: usize) -> Vec<&EventRecord> {
        self.ring.iter().rev().take(limit).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_buffer_and_epistemic_tagging() {
        let mut bus = EventBus::new(2, None);
        bus.emit("sam-policyd", "policy", "token.issued", EpistemicClass::ObservedFact, None, serde_json::json!({"id": 1}));
        bus.emit("sam-authorityd", "fs", "fs.write", EpistemicClass::ObservedFact, None, serde_json::json!({"id": 2}));
        bus.emit("sam-verifyd", "verify", "verify.passed", EpistemicClass::VerifiedResult, None, serde_json::json!({"id": 3}));
        assert_eq!(bus.recent(10).len(), 2);
        assert_eq!(bus.recent(1)[0].epistemic_class, EpistemicClass::VerifiedResult);
    }
}
