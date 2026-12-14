# Local-First AI-Native Architecture

## 1. Core Principle

SAM OS integrates local intelligence natively while guaranteeing two non-negotiable properties:
1. **Optionality:** The operating system works completely with `sam-agentd` and `llama-server` stopped.
2. **Epistemic Honesty:** The AI model **never** self-certifies success. Every state-changing action must be independently verified by `sam-verifyd` against real OS state.

---

## 2. Separated Intelligence Pipeline

```mermaid
sequenceDiagram
    participant User
    participant Agent as sam-agentd (Planner/Context)
    participant LLM as llama-server (Vulkan/CUDA)
    participant Policy as sam-policyd
    participant Auth as sam-authorityd
    participant Verify as sam-verifyd
    participant Events as sam-eventd

    User->>Agent: "Restart audio and check mic"
    Agent->>Events: Query recent audio/service events
    Agent->>LLM: Plan structured tool calls (no raw shell)
    LLM-->>Agent: Proposed: [service.restart(pipewire), hw.audio_inputs()]
    Agent->>Policy: Request capability tokens for task
    Policy->>User: Prompt (if REQUIRE_APPROVAL)
    User-->>Policy: Approve (TTL 5m)
    Policy-->>Agent: Scoped Capability Tokens
    Agent->>Auth: Execute service.restart(pipewire) + Token
    Auth-->>Agent: Execution Result + audit_event_id
    Agent->>Verify: Verify pipewire.service == active
    Verify-->>Agent: VERIFIED (PID 4128 running, PipeWire sink up)
    Agent-->>User: Report Verified Result
```

---

## 3. Local Inference Architecture (6 GB VRAM Budget)

Target hardware has an **NVIDIA RTX 4050 Laptop GPU (6 GB VRAM)** and **24 GB System RAM**:
- **Primary Inference Runtime:** `llama.cpp` (`llama-server`) exposing an OpenAI-compatible localhost/Unix socket API.
- **Backend Strategy:**
  - **Vulkan Backend** (`VK_NV_cooperative_matrix2`): Lightweight (~40 MB), minimal driver overhead, near-CUDA token generation speed.
  - **CUDA Backend:** Optional Nix profile toggle for workloads requiring maximum prompt-prefill throughput.
- **Model Tiers (GGUF Quantized):**
  - **Fast / Always-Warm Tier (3B–4B `Q4_K_M` / `Q5_K_M`, ~2.2–3.0 GB VRAM):** Intent routing, quick summaries, capability matching.
  - **Reasoning / Tool-Calling Tier (7B–8B `Q4_K_M` or `IQ4_NL`, ~4.3–4.8 GB VRAM):** Multi-step planning with Flash Attention (`-fa`) and quantized KV cache (`--ctk q8_0 --ctv q4_0`, `-c 4096`).
- **Dynamic VRAM Management:** Because `kwin_wayland` runs on the Intel iGPU, ~5.2–5.5 GB of RTX 4050 VRAM remains available. If a user launches a 3D game or Blender on the dGPU, `sam-agentd` receives a `gpu.vram_pressure` event from `sam-eventd` and gracefully unloads or downsizes the model.
- **External Cloud LLMs:** Disabled by default. If explicitly enabled by the user, outbound requests require a per-provider firewall/network capability and never transmit raw secrets or unredacted system state without consent.

---

## 4. Verification & Grounding (`sam-verifyd`)

`sam-verifyd` checks postconditions independently of `sam-agentd`:
- File write $\rightarrow$ `stat()` size/mtime + SHA-256 hash match.
- Service restart $\rightarrow$ `systemd` `ActiveState=active` + `SubState=running` + new `MainPID`.
- Network connect $\rightarrow$ `NetworkManager` state `CONNECTED_GLOBAL` + DNS probe.
- App action $\rightarrow$ App event confirmation or AT-SPI2 state change.
