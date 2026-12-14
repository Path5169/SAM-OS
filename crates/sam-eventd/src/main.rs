use sam_eventd::EventBus;
use sam_ipc::EpistemicClass;

fn main() {
    let mut bus = EventBus::new(1024, None);
    let evt = bus.emit(
        "sam-eventd",
        "system",
        "eventd.started",
        EpistemicClass::ObservedFact,
        None,
        serde_json::json!({"status": "ready"}),
    );
    println!("sam-eventd initialized: {}", evt.event_id);
}
