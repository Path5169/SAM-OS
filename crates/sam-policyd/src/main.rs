use sam_ipc::{PolicyRpcRequest, PolicyRpcResponse};
use sam_policyd::PolicyEngine;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    let bind_addr = std::env::var("SAM_POLICY_ADDR").unwrap_or_else(|_| "127.0.0.1:7411".into());
    let listener = TcpListener::bind(&bind_addr)
        .await
        .expect("sam-policyd failed to bind");
    let engine = Arc::new(Mutex::new(PolicyEngine::new(
        b"sam-os-dev-runtime-secret-change-in-prod".to_vec(),
    )));
    println!("sam-policyd listening on {}", bind_addr);

    loop {
        let Ok((stream, _)) = listener.accept().await else {
            continue;
        };
        let engine = Arc::clone(&engine);
        tokio::spawn(async move {
            let (reader, mut writer) = stream.into_split();
            let mut buf_reader = BufReader::new(reader);
            let mut line = String::new();
            if buf_reader.read_line(&mut line).await.is_ok() && !line.is_empty() {
                let resp = match serde_json::from_str::<PolicyRpcRequest>(&line) {
                    Ok(PolicyRpcRequest::IssueToken {
                        subject,
                        task_id,
                        action,
                        resource_prefix,
                        max_uses,
                        ttl_secs,
                        approved,
                        operation,
                    }) => {
                        let mut guard = engine.lock().await;
                        match guard.issue_token(
                            &subject,
                            &task_id,
                            &action,
                            resource_prefix,
                            max_uses,
                            ttl_secs,
                            approved,
                            &operation,
                        ) {
                            Ok(token) => PolicyRpcResponse::Token { token },
                            Err(error) => PolicyRpcResponse::Err { error },
                        }
                    }
                    Ok(PolicyRpcRequest::AuthorizeAndConsume { token, operation }) => {
                        let mut guard = engine.lock().await;
                        match guard.authorize_and_consume(&token, &operation) {
                            Ok(()) => PolicyRpcResponse::Ok,
                            Err(error) => PolicyRpcResponse::Err { error },
                        }
                    }
                    Ok(PolicyRpcRequest::RevokeTree { token_id }) => {
                        let mut guard = engine.lock().await;
                        guard.revoke_tree(&token_id);
                        PolicyRpcResponse::Ok
                    }
                    Err(e) => PolicyRpcResponse::Err {
                        error: sam_ipc::SamError::ValidationFailed(e.to_string()),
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
