use sam_ipc::PolicyVerdict;
use sam_policyd::PolicyEngine;

fn main() {
    let engine = PolicyEngine::new(b"sam-os-dev-runtime-secret-change-in-prod".to_vec());
    let sample = sam_ipc::Operation::HwInventory;
    let verdict: PolicyVerdict = engine.evaluate(&sample);
    println!(
        "sam-policyd initialized (CDT + scoped capability engine active). Sample HwInventory verdict: {:?}",
        verdict
    );
}
