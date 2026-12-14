use sam_authorityd::AuthorityService;
use sam_eventd::EventBus;
use sam_ipc::{AuthorityRequest, Operation};
use sam_policyd::PolicyEngine;
use sam_verifyd::Verifier;

fn main() {
    println!("=== SAM OS Control Plane End-to-End Verification (samctl) ===");

    let mut policy = PolicyEngine::new(b"sam-os-demo-control-plane-key-32b".to_vec());
    let mut events = EventBus::new(64, None);

    let sandbox_dir = std::env::temp_dir().join("samctl_e2e_sandbox");
    let _ = std::fs::create_dir_all(&sandbox_dir);
    let target_file = sandbox_dir.join("config.json");
    let prefix_str = sandbox_dir.to_string_lossy().to_string();
    let target_str = target_file.to_string_lossy().to_string();

    // 1. Issue scoped capability token (simulating user approval for Tier 2 write)
    let op = Operation::FsWriteAtomic {
        path: target_str.clone(),
        content: r#"{"sam_os":"active","local_ai":true}"#.to_string(),
    };
    let token = policy
        .issue_token(
            "sam-agentd",
            "task-e2e-1",
            "fs.write_atomic",
            Some(prefix_str),
            1,
            60,
            true,
            &op,
        )
        .expect("policy token issuance");
    println!("[1/4] sam-policyd issued scoped token: {}", token.token_id);

    // 2. Execute through sam-authorityd
    let resp = AuthorityService::execute(
        Some(&mut policy),
        &mut events,
        AuthorityRequest {
            request_id: "req-e2e-1".into(),
            token,
            operation: op,
        },
    )
    .expect("authority execution");
    let sha = resp.observed_state["sha256"].as_str().unwrap();
    println!(
        "[2/4] sam-authorityd executed atomic write (audit={}, sha256={})",
        resp.audit_event_id, sha
    );

    // 3. Independent verification via sam-verifyd
    Verifier::verify_file_sha256(&mut events, "task-e2e-1", &target_str, sha)
        .expect("independent postcondition verification");
    println!("[3/4] sam-verifyd confirmed postcondition on disk.");

    // 4. Inspect event bus
    println!("[4/4] sam-eventd recorded {} events:", events.recent(10).len());
    for evt in events.recent(10) {
        println!(
            "  - [{}] {} ({:?}) -> {}",
            evt.source_unit, evt.event_type, evt.epistemic_class, evt.event_id
        );
    }

    let _ = std::fs::remove_dir_all(&sandbox_dir);
    println!("=== SAM OS Control Plane E2E Check PASSED ===");
}
