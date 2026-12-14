use sam_eventd::EventBus;
use sam_ipc::{EventRpcRequest, EventRpcResponse};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    let bind_addr = std::env::var("SAM_EVENT_ADDR").unwrap_or_else(|_| "127.0.0.1:7412".into());
    let listener = TcpListener::bind(&bind_addr)
        .await
        .expect("sam-eventd failed to bind");
    let bus = Arc::new(Mutex::new(EventBus::new(4096, None)));
    println!("sam-eventd listening on {}", bind_addr);

    loop {
        let Ok((stream, _)) = listener.accept().await else {
            continue;
        };
        let bus = Arc::clone(&bus);
        tokio::spawn(async move {
            let (reader, mut writer) = stream.into_split();
            let mut buf_reader = BufReader::new(reader);
            let mut line = String::new();
            if buf_reader.read_line(&mut line).await.is_ok() && !line.is_empty() {
                let resp = match serde_json::from_str::<EventRpcRequest>(&line) {
                    Ok(EventRpcRequest::Emit {
                        source_unit,
                        domain,
                        event_type,
                        epistemic_class,
                        correlation_id,
                        payload,
                    }) => {
                        let mut guard = bus.lock().await;
                        let event = guard.emit(
                            &source_unit,
                            &domain,
                            &event_type,
                            epistemic_class,
                            correlation_id,
                            payload,
                        );
                        EventRpcResponse::Emitted { event }
                    }
                    Ok(EventRpcRequest::Recent { limit }) => {
                        let guard = bus.lock().await;
                        let events = guard.recent(limit).into_iter().cloned().collect();
                        EventRpcResponse::Events { events }
                    }
                    Err(e) => EventRpcResponse::Err {
                        error: e.to_string(),
                    },
                };
                if let Ok(out) = serde_json::to_string(&resp) {
                    let _ = writer.write_all(format!("{}\n", out).as_bytes()).await;
                    let _ = writer.flush().await;
                }
            }
        });
    }
}
