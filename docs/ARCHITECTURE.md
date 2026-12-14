# SAM OS Complete System Architecture

## 1. Architectural Overview

SAM OS is structured as a **layered, capability-governed, event-driven Linux operating system** built on a declarative NixOS foundation. Every privileged or cross-boundary action passes through explicit, typed IPC interfaces rather than ambient root privileges or raw shell execution.

```mermaid
flowchart TB
    subgraph UserSpace["User Session (Unprivileged UID 1000)"]
        Desktop["KDE Plasma 6 / KWin (Wayland)"]
        Apps["Applications (Native / Flatpak / AppImage)"]
        SAM_UI["SAM Control & Observability UI (QML + React/TS)"]
        Agent["sam-agentd (Local AI Orchestrator & Planner)"]
        LLM["Local Inference Runtime (llama.cpp Vulkan/CUDA)"]
        AppReg["sam-appd (App Capability Registry & AT-SPI2 Bridge)"]
        Portals["xdg-desktop-portal-kde & PipeWire"]
    end

    subgraph ControlPlane["SAM Privileged Control Plane (Hardened System Services)"]
        Policy["sam-policyd (Capability & Policy Engine)"]
        Auth["sam-authorityd (System Authority Service - Rust)"]
        Events["sam-eventd (Structured Event & Audit Bus)"]
        Verify["sam-verifyd (Independent State Verifier)"]
    end

    subgraph BaseOS["Base Linux System & Hardware Layer"]
        Systemd["systemd / D-Bus / polkit / NetworkManager / logind"]
        Kernel["Linux Kernel 6.12+ (cgroups v2, namespaces, seccomp, LSM)"]
        Storage["Btrfs (Subvolumes, CoW Snapshots, zstd)"]
        HW["Hardware (Intel Core 5 210H, RTX 4050, RTL8852BE, Intel SOF)"]
    end

    Agent -->|"1. Request Capability"| Policy
    Policy -->|"Prompt if REQUIRE_APPROVAL"| SAM_UI
    Policy -->|"2. Scoped Cap Token"| Agent
    Agent -->|"3. Typed Request + Token"| Auth
    Auth -->|"Verify Token"| Policy
    Auth -->|"4. Execute via Structured API"| Systemd
    Auth -->|"Dispatch App Action"| AppReg
    AppReg -->|"Tier 1: SDK / Tier 2: AT-SPI2 / Tier 3: Portal"| Apps
    Auth -->|"Emit Action Event"| Events
    Verify -->|"5. Observe Actual State"| Systemd
    Verify -->|"Emit Verified Result"| Events
    Systemd --> Kernel
    Kernel --> Storage
    Kernel --> HW
```

---

## 2. Subsystem Responsibilities & Ownership

| Subsystem | Process / Unit | Language | Privilege Level | Primary Responsibility |
| :--- | :--- | :--- | :--- | :--- |
| **Kernel Integration** | Linux Kernel + `udev` + `systemd` | C / Nix | Ring 0 / Root | Hardware drivers, scheduling, cgroups v2, namespaces, seccomp, LSM. |
| **System Authority** | `sam-authorityd.service` | Rust | Narrowly privileged (`polkit`/targeted caps) | Single audited gateway for system inspection and state-changing operations. |
| **Policy Engine** | `sam-policyd.service` | Rust | Dedicated system user (`sam-policy`) | Evaluates requests, issues/revokes capability tokens, enforces CDT trees. |
| **Event & Audit Bus** | `sam-eventd.service` | Rust | Dedicated system user (`sam-event`) | Collects, filters, and persists structured OS events and tamper-evident audit logs. |
| **App Platform** | `sam-appd.service` (user) | Rust | Unprivileged user | Manages capability manifests, D-Bus discovery, and AT-SPI2/Portal fallback routing. |
| **AI Orchestrator** | `sam-agentd.service` (user) | Rust / Python | Unprivileged user | Context retrieval, task planning, tool invocation; zero direct hardware/root access. |
| **Inference Engine** | `llama-server` (user) | C++ | Unprivileged user (GPU render group) | Local GGUF model inference over localhost Unix/HTTP socket; replaceable backend. |
| **State Verifier** | `sam-verifyd.service` | Rust | Read-only system inspection | Independently verifies preconditions and postconditions of executed actions. |
| **Desktop Shell** | `kwin_wayland` + `plasmashell` | C++ / QML / TS | Unprivileged user | Wayland compositor, window management, approval dialogs, observability UI. |

---

## 3. Core Architectural Invariants

1. **No Ambient Authority for AI:** `sam-agentd` runs as an unprivileged user without `sudo`, `wheel`, or raw D-Bus root access. Every privileged action requires an explicit, short-lived capability token from `sam-policyd`.
2. **Separation of Policy and Mechanism:** `sam-policyd` decides *who may do what*; `sam-authorityd` *executes and enforces*. Neither component trusts the AI model's claims.
3. **Synchronous Verification Loop:** State-changing actions follow a strict 5-phase lifecycle: **Discover $\rightarrow$ Authorize $\rightarrow$ Execute $\rightarrow$ Observe $\rightarrow$ Verify**.
4. **Zero Single-Point AI Dependency:** Stopping `sam-agentd` and `llama-server` leaves a fully functional, responsive KDE Plasma 6 / NixOS desktop.
5. **Declarative Base, Mutable User Data:** System binaries and `/etc` templates live in immutable `/nix/store` generations; user state lives in isolated Btrfs subvolumes.

---

## 4. Inter-Process Communication (IPC) Topology

- **Control Plane IPC:** Unix domain sockets (`/run/sam/authority.sock`, `/run/sam/policy.sock`) using length-prefixed JSON-RPC / Protobuf frames authenticated via kernel `SO_PEERCRED` (`pid`, `uid`, `gid`) and `systemd` unit identity.
- **Desktop & App IPC:** Session D-Bus (`org.samos.*`, `org.freedesktop.portal.*`, `org.a11y.atspi.*`) for application manifests, Wayland portals, and accessibility trees.
- **Event Streaming:** `sam-eventd` exposes an ACL-filtered Unix socket and D-Bus signal stream for real-time UI and verifier subscriptions.
