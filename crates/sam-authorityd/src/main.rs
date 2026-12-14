use sam_ipc::{
    rpc_call, AuthorityRequest, AuthorityResponse, EpistemicClass, EventRpcRequest,
    EventRpcResponse, PolicyRpcRequest, PolicyRpcResponse, SamError,
};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let bind_addr =
        std::env::var("SAM_AUTHORITY_ADDR").unwrap_or_else(|_| "127.0.0.1:7413".into());
    let policy_addr =
        std::env::var("SAM_POLICY_ADDR").unwrap_or_else(|_| "127.0.0.1:7411".into());
    let event_addr = std::env::var("SAM_EVENT_ADDR").unwrap_or_else(|_| "127.0.0.1:7412".into());

    let listener = TcpListener::bind(&bind_addr)
        .await
        .expect("sam-authorityd failed to bind");
    println!(
        "sam-authorityd listening on {} (policy={}, events={})",
        bind_addr, policy_addr, event_addr
    );

    loop {
        let Ok((stream, _)) = listener.accept().await else {
            continue;
        };
        let policy_addr = policy_addr.clone();
        let event_addr = event_addr.clone();
        tokio::spawn(async move {
            let (reader, mut writer) = stream.into_split();
            let mut buf_reader = BufReader::new(reader);
            let mut line = String::new();
            if buf_reader.read_line(&mut line).await.is_ok() && !line.is_empty() {
                let result: Result<AuthorityResponse, SamError> =
                    match serde_json::from_str::<AuthorityRequest>(&line) {
                        Ok(req) => handle_request(req, &policy_addr, &event_addr).await,
                        Err(e) => Err(SamError::ValidationFailed(e.to_string())),
                    };
                if let Ok(out) = serde_json::to_string(&result) {
                    let _ = writer.write_all(format!("{}\n", out).as_bytes()).await;
                    let _ = writer.flush().await;
                }
            }
        });
    }
}

async fn handle_request(
    req: AuthorityRequest,
    policy_addr: &str,
    event_addr: &str,
) -> Result<AuthorityResponse, SamError> {
    // 1. Fail-closed authorization via remote sam-policyd
    let auth_resp: PolicyRpcResponse = rpc_call(
        policy_addr,
        &PolicyRpcRequest::AuthorizeAndConsume {
            token: req.token.clone(),
            operation: req.operation.clone(),
        },
    )
    .await?;

    match auth_resp {
        PolicyRpcResponse::Ok => {}
        PolicyRpcResponse::Err { error } => return Err(error),
        _ => return Err(SamError::PolicyUnavailable),
    }

    // 2. Execute using a single-use local PolicyEngine passthrough or direct execution
    // For clean separation, we execute the validated operation and emit to sam-eventd:
    let mut dummy_policy = sam_policyd::PolicyEngine::new(b"local-exec-already-authorized".to_vec());
    let mut local_events = sam_eventd::EventBus::new(4, None);
    let mut synthetic_tok = req.token.clone();
    sam_ipc::sign_token(&mut synthetic_tok, b"local-exec-already-authorized");
    let exec_req = AuthorityRequest {
        request_id: req.request_id.clone(),
        token: synthetic_tok,
        operation: req.operation.clone(),
    };
    let resp = sam_authorityd::AuthorityService::execute(
        Some(&mut dummy_policy),
        &mut local_events,
        exec_req,
    )?;

    // 3. Forward observed fact to sam-eventd
    let evt_resp: Result<EventRpcResponse, _> = rpc_call(
        event_addr,
        &EventRpcRequest::Emit {
            source_unit: "sam-authorityd".into(),
            domain: "authority".into(),
            event_type: req.operation.action_name().into(),
            epistemic_class: EpistemicClass::ObservedFact,
            correlation_id: Some(req.token.task_id),
            payload: resp.observed_state.clone(),
        },
    )
    .await;

    let audit_id = match evt_resp {
        Ok(EventRpcResponse::Emitted { event }) => event.event_id,
        _ => resp.audit_event_id,
    };

    Ok(AuthorityResponse {
        request_id: resp.request_id,
        status: resp.status,
        observed_state: resp.observed_state,
        audit_event_id: audit_id,
    })
}
