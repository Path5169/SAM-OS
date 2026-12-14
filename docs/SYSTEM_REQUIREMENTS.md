# System Requirements Specification

This document defines the functional and non-functional requirements for **SAM OS**, establishing verifiable engineering criteria for every subsystem.

---

## 1. Functional Requirements (FR)

### FR-1: Operating System Foundation & Hardware
- **FR-1.1:** Boot on x86_64 UEFI hardware using a mainline Linux kernel ($\ge 6.12$) with `systemd` init.
- **FR-1.2:** Support hybrid Intel iGPU + NVIDIA RTX 4050 dGPU via `nvidia-open` kernel modules and PRIME render offload.
- **FR-1.3:** Support Wi-Fi 6 (`rtw89_8852be`), Gigabit Ethernet, Bluetooth, Intel SOF audio, webcam, touchpad, brightness, and suspend/resume.

### FR-2: System Authority Service (`sam-authorityd`)
- **FR-2.1:** Expose a strongly-typed, schema-validated IPC API (D-Bus / Unix domain socket) for all privileged and system-inspection operations.
- **FR-2.2:** Support structured operations for: process inspection/management, `systemd` service lifecycle, application launch/stop, filesystem operations, hardware/resource telemetry, network configuration, power management, and OS updates/snapshots.
- **FR-2.3:** Reject any request lacking a valid, unexpired capability token from `sam-policyd`.
- **FR-2.4:** Never expose raw, unrestricted `sh -c` / `bash` execution as a general-purpose system authority endpoint.

### FR-3: Capability & Policy Engine (`sam-policyd`)
- **FR-3.1:** Evaluate every privileged or cross-app request against policy rules returning `ALLOW`, `DENY`, or `REQUIRE_APPROVAL`.
- **FR-3.2:** Issue unforgeable, cryptographically signed (or kernel-peercred-bound) capability tokens scoped to: **subject**, **action**, **resource path/target**, **task ID**, and **TTL expiration**.
- **FR-3.3:** Support immediate revocation of individual tokens or entire task capability trees (CDT-style).
- **FR-3.4:** Differentiate read-only inspection from state-changing and destructive/sensitive operations.

### FR-4: Unified Event & Observability System (`sam-eventd`)
- **FR-4.1:** Publish structured, timestamped events for process lifecycle, app lifecycle, service state, resource pressure, hardware hotplug, network state, permission decisions, updates, and failures.
- **FR-4.2:** Enforce ACLs on event subscriptions so unprivileged apps cannot spy on sensitive user activity.
- **FR-4.3:** Maintain an immutable, queryable audit log of all capability grants, denials, and privileged executions.

### FR-5: Native Application Integration (`sam-appd` & SDK)
- **FR-5.1:** Allow applications to register JSON/TOML capability manifests (e.g., `document.open`, `document.save`) and event subscriptions.
- **FR-5.2:** Support discovery of registered app capabilities by authorized clients.
- **FR-5.3:** Fall back gracefully to AT-SPI2 accessibility trees and XDG Desktop Portals for legacy applications.

### FR-6: Local-First AI Integration (`sam-agentd`)
- **FR-6.1:** Operate the entire desktop OS with zero AI dependency (AI services can be disabled or stopped without affecting desktop usability).
- **FR-6.2:** Run local LLM inference via replaceable backends (`llama.cpp` Vulkan/CUDA) with zero mandatory cloud API calls.
- **FR-6.3:** Separate planning, capability discovery, authorization, execution, and independent post-action verification (`sam-verifyd`).
- **FR-6.4:** Never report an action as succeeded unless verified by observable OS state or typed return codes.

### FR-7: Storage, Updates & Recovery
- **FR-7.1:** Use Btrfs with separated subvolumes (`/@`, `/@home`, `/@nix`, `/@var_log`, `/@snapshots`) and `zstd` compression.
- **FR-7.2:** Support atomic system configuration updates via NixOS Flakes (`flake.lock`) and automatic pre-update Btrfs snapshots.
- **FR-7.3:** Provide bootloader-level rollback to previous NixOS generations and snapshot recovery.

---

## 2. Non-Functional Requirements (NFR)

| ID | Category | Requirement |
| :--- | :--- | :--- |
| **NFR-1** | **Security** | Zero AI processes running as UID 0; all system daemons hardened with `systemd` sandboxing (`ProtectSystem=strict`, `NoNewPrivileges=yes`, `CapabilityBoundingSet`, `SystemCallFilter`). |
| **NFR-2** | **Memory Efficiency** | Idle desktop + core SAM daemons (excluding active LLM weights) $\le 2.5\text{ GB}$ RAM on 24 GB host. |
| **NFR-3** | **VRAM Budget** | Desktop compositor + background GUI $\le 1.0\text{ GB}$ VRAM on RTX 4050 (ideally running on Intel iGPU), preserving $\ge 5.0\text{ GB}$ VRAM for local AI. |
| **NFR-4** | **Event Overhead** | `sam-eventd` baseline CPU overhead $< 1\%$ on idle Intel Core 5 210H. |
| **NFR-5** | **Reliability** | Failed updates or broken Nix configurations must leave the previous bootable generation intact and selectable in $\le 1$ reboot. |
| **NFR-6** | **Maintainability** | All system APIs versioned (SemVer); every subsystem documented with explicit schemas, error codes, and automated integration tests. |
| **NFR-7** | **Safety (Dev)** | Zero modification to host Windows 11 installation, physical disk partitions, or UEFI bootloader during development. |
