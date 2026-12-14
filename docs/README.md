# SAM OS — Project Vision, Goals, and Scope

## 1. Executive Summary

**SAM OS** is an AI-native, local-first, capability-governed desktop operating system designed for daily personal and engineering use. Its central principle is:

> **Make the computer's capabilities systematically accessible, observable, and controllable through reliable interfaces, while maintaining strong security, stability, user authority, and hardware compatibility.**

SAM OS is **not** a Linux desktop theme, a wrapper around unrestricted shell commands, or a cloud-dependent chatbot bolted onto a standard OS. It is a coherent operating system architecture in which:

1. **The OS remains 100% usable without AI.** Every desktop, system, and application workflow works directly via human input.
2. **AI agents are unprivileged clients, never root.** Local intelligence (`sam-agentd`) interacts with the machine exclusively through a Rust-based **System Authority Service (`sam-authorityd`)** mediated by a **Capability-Based Policy Engine (`sam-policyd`)**.
3. **Applications are first-class semantic citizens.** Rather than forcing agents to rely on fragile screenshot scraping and synthetic mouse clicks, SAM OS introduces a **Native Application Integration Framework** (`sam-app-sdk` / D-Bus capability manifests) layered above AT-SPI2, XDG Desktop Portals, and Wayland/EIS.
4. **System state is declarative, atomic, and recoverable.** Built on **Linux**, **NixOS Flakes**, and **Btrfs** subvolumes/snapshots, broken updates or misconfigurations can be rolled back at the bootloader or filesystem level.
5. **Observability is grounded in verified state.** The OS distinguishes strictly between *observed facts*, *verified execution results*, *inferences*, and *unknowns*.

---

## 2. Core Design Goals

| Goal | Architectural Mechanism |
| :--- | :--- |
| **Deep, Controlled System Access** | Structured, typed IPC via `sam-authorityd` (Rust) over D-Bus/Unix sockets; no raw shell execution as primary API |
| **Granular Security & Least Privilege** | Capability tokens with `ALLOW`, `DENY`, `REQUIRE_APPROVAL`, task/resource scoping, TTL expiration, and instant revocation |
| **Local-First Intelligence** | Pluggable local inference (`llama.cpp` via Vulkan/CUDA on 6 GB VRAM) with zero mandatory cloud LLM dependencies |
| **Hardware & App Compatibility** | Mainline Linux 6.12+ kernel, `nvidia-open`, `sof-firmware`, `rtw89`, Flatpak, AppImage, and native Nix packages |
| **Atomic Updates & Recovery** | NixOS declarative generations (`flake.lock`) + Btrfs CoW snapshots (`/@`, `/@home`, `/@nix`, `/@snapshots`) |
| **Real-Time Observability** | Unified structured event bus (`sam-eventd`) + live system topology and audit trail |
| **Polished, Understandable Desktop** | KDE Plasma 6 (KWin Wayland) extended with native SAM panels, approval prompts, and topology views |

---

## 3. Scope Boundaries: What Exists vs. What Must Be Built

To remain grounded in engineering reality, SAM OS separates components into five maturity tiers:

- **Adopted / Integrated (Mature Upstream):** Linux kernel, systemd, NixOS/Nix Flakes, Btrfs, KDE Plasma 6 / KWin (Wayland), PipeWire, WirePlumber, `xdg-desktop-portal` / `xdg-desktop-portal-kde`, `polkit`, D-Bus, AT-SPI2, Flatpak, `llama.cpp`, OpenTelemetry/journald concepts.
- **Configured / Extended:** KWin scripting & EIS integration, `nvidia-open` PRIME hybrid graphics, NixOS Btrfs snapshot boot menu integration, Plasma 6 QML/React-bridged control surfaces.
- **New Core Services (To Be Developed in Rust):** `sam-authorityd`, `sam-policyd`, `sam-eventd`, `sam-appd` (capability registry), `sam-agentd` (orchestrator/runtime), `sam-verifyd` (post-action verification).
- **New Developer Platform (To Be Developed):** Application Capability Manifest schema, `sam-app-sdk` (Rust/TypeScript/Python/C++ bindings), AT-SPI2/UIA-style semantic bridge.
- **Out of Scope (Explicitly Rejected):** Writing a custom kernel from scratch, replacing Wayland/XDG Portals with a proprietary display server, running LLMs in kernel space or as UID 0, or requiring cloud APIs for core OS operation.

---

## 4. Target Development Hardware (Verified Baseline)

The initial reference hardware target is the current development laptop (inspected read-only; Windows 11 remains untouched):

- **CPU:** Intel Core 5 210H (8 cores, 12 threads)
- **iGPU:** Intel Graphics (integrated)
- **dGPU:** NVIDIA GeForce RTX 4050 Laptop GPU (6 GB GDDR6 VRAM)
- **RAM:** 24 GB (23.64 GB usable)
- **Storage:** Samsung MZVL8512HFLU-00BH1 (512 GB NVMe SSD)
- **Networking:** Realtek RTL8852BE-VT Wi-Fi 6 + Realtek Gaming GbE
- **Audio:** Intel Smart Sound Technology (SOF) + Realtek HD Audio + NVIDIA HD Audio

All initial development and testing will occur in **QEMU/KVM virtual machines, disposable virtual disks, and live USB environments** without modifying physical partitions or bootloaders.

---

## 5. Complete Deliverable Map

1. [`README.md`](README.md) — Project vision, goals, and scope (this document)
2. [`OS_COMPARISON.md`](OS_COMPARISON.md) — Deep technical comparison of existing OS architectures
3. [`RESEARCH_SOURCES.md`](RESEARCH_SOURCES.md) — Primary documentation, specifications, and references
4. [`GAP_ANALYSIS.md`](GAP_ANALYSIS.md) — Verified limitations and opportunities for SAM OS
5. [`SYSTEM_REQUIREMENTS.md`](SYSTEM_REQUIREMENTS.md) — Functional and non-functional requirements
6. [`ARCHITECTURE.md`](ARCHITECTURE.md) — Complete system architecture and data flows
7. [`KERNEL_AND_HARDWARE.md`](KERNEL_AND_HARDWARE.md) — Kernel, driver, and hardware integration layer
8. [`SYSTEM_AUTHORITY.md`](SYSTEM_AUTHORITY.md) — Privileged system service (`sam-authorityd`) specification
9. [`PERMISSION_MODEL.md`](PERMISSION_MODEL.md) — Capability-based policy engine (`sam-policyd`)
10. [`APPLICATION_PLATFORM.md`](APPLICATION_PLATFORM.md) — Native application integration framework & SDK
11. [`AI_ARCHITECTURE.md`](AI_ARCHITECTURE.md) — Local intelligence, planning, execution, and verification
12. [`EVENT_SYSTEM.md`](EVENT_SYSTEM.md) — Unified event infrastructure and observability
13. [`SECURITY_THREAT_MODEL.md`](SECURITY_THREAT_MODEL.md) — Threat model, trust boundaries, and mitigations
14. [`DESKTOP_UX.md`](DESKTOP_UX.md) — KDE Plasma 6 desktop architecture and UX system
15. [`FILESYSTEM_AND_RECOVERY.md`](FILESYSTEM_AND_RECOVERY.md) — Btrfs storage, snapshots, and rollback design
16. [`HARDWARE_COMPATIBILITY.md`](HARDWARE_COMPATIBILITY.md) — Target laptop hardware matrix and test plan
17. [`PERFORMANCE_REQUIREMENTS.md`](PERFORMANCE_REQUIREMENTS.md) — Resource budgets, baselines, and benchmarks
18. [`TEST_STRATEGY.md`](TEST_STRATEGY.md) — VM, unit, integration, security, and chaos testing
19. [`TECH_STACK_DECISIONS.md`](TECH_STACK_DECISIONS.md) — Language/technology choices and ADRs
20. [`IMPLEMENTATION_SPEC.md`](IMPLEMENTATION_SPEC.md) — Phased engineering roadmap and module contracts
