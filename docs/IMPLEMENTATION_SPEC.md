# Implementation Specification & Phased Engineering Roadmap (`IMPLEMENTATION_SPEC.md`)

## 1. Repository & Workspace Layout (Planned)

```text
SAM-OS/
├── README.md
├── docs/                  # Authoritative 20-document architecture & spec suite
├── nix/                   # NixOS Flake, hardware modules, Btrfs layout, Plasma 6 config
├── crates/                # Rust workspace for core OS services
│   ├── sam-ipc/           # Shared typed IPC schemas, capability token structs, errors
│   ├── sam-policyd/       # Capability & policy engine (CDT, Ed25519 tokens, audit)
│   ├── sam-authorityd/    # Privileged system authority daemon (openat2, systemd, udev)
│   ├── sam-eventd/        # Unified structured event bus & SQLite/WAL audit store
│   ├── sam-verifyd/       # Independent postcondition verification service
│   └── sam-appd/          # Application manifest registry & AT-SPI2/Portal bridge
├── sdk/                   # sam-app-sdk (Rust, TypeScript, Python) + manifest schemas
├── ui/                    # React + TypeScript observability & topology UI + Plasma applets
└── tests/                 # nixosTest VM suites, chaos tests, benchmark harnesses
```

---

## 2. Phased Delivery Plan

### Phase 1: NixOS Foundation & VM Testbed (Weeks 1–3)
- **Deliverables:** `nix/flake.nix` defining a reproducible QEMU/KVM VM target with Btrfs subvolumes (`/@`, `/@home`, `/@nix`, `/@snapshots`), KDE Plasma 6 Wayland, PipeWire, and `xdg-desktop-portal-kde`.
- **Exit Criteria:** VM boots cleanly, `nixos-rebuild` + `systemd-boot` rollback verified in `nixosTest`.

### Phase 2: Control Plane & Security Core (Weeks 4–8)
- **Deliverables:** `sam-ipc`, `sam-policyd`, `sam-authorityd`, `sam-eventd`, and `sam-verifyd` running as hardened `systemd` units.
- **Exit Criteria:** `SO_PEERCRED` auth, `openat2` path confinement, CDT cascading revocation, fail-closed policy tests, and `nixosTest` integration suite passing.

### Phase 3: Desktop UX & Application Platform (Weeks 9–12)
- **Deliverables:** `sam-prompt-ui` (Wayland layer-shell approval dialog), `sam-appd` manifest registry + AT-SPI2 Tier 2 bridge, and initial `sam-monitor-ui` (React/TS) topology view.
- **Exit Criteria:** End-to-end user approval flow and Tier 1/Tier 2 app capability invocation in VM.

### Phase 4: Local AI Integration & Hardware Validation (Weeks 13–16)
- **Deliverables:** `llama-server` (Vulkan/CUDA) NixOS module, `sam-agentd` planner/executor loop, VRAM pressure handling, and **Live USB hardware validation** on the Intel Core 5 210H + RTX 4050 laptop.
- **Exit Criteria:** Verified hardware compatibility matrix (`rtw89`, Intel SOF, `nvidia-open` PRIME, suspend/resume) with zero host Windows 11 modifications.

---

## 3. Definition of Done (Per Subsystem)

No subsystem is considered complete until it has:
1. Versioned IPC/API schema in `sam-ipc`.
2. Hardened `systemd` unit with explicit `CapabilityBoundingSet` and `SystemCallFilter`.
3. Structured `sam-eventd` telemetry and audit emission.
4. Automated unit + `nixosTest` VM integration tests covering both success and failure/revocation paths.
