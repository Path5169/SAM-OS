# Technology Stack Decisions & Architecture Decision Records (`TECH_STACK_DECISIONS.md`)

## 1. Language & Technology Matrix

| Subsystem | Chosen Technology | Rejected Alternatives | Rationale |
| :--- | :--- | :--- | :--- |
| **OS Foundation & Kernel** | **Linux ($\ge 6.12$) + NixOS Flakes** | Custom kernel, FreeBSD, Redox, Ubuntu/Arch | Linux has Tier 1 laptop hardware drivers (`nvidia-open`, `rtw89`, Intel SOF); NixOS provides declarative, atomic, reproducible builds with `flake.lock`. |
| **Privileged Daemons** | **Rust** (`sam-authorityd`, `sam-policyd`, `sam-eventd`, `sam-verifyd`) | C, Python, Go | Memory safety without GC pauses; strong type system for IPC/capability validation; direct `nix`/`rustix`/`zbus` bindings. |
| **Desktop Shell** | **KDE Plasma 6 (`kwin_wayland`, Qt 6/QML)** | Custom compositor, GNOME Shell, Electron-only shell | Mature Wayland compositor, fractional scaling, `xdg-desktop-portal-kde`, and KWin D-Bus scripting without reinventing a window manager. |
| **User-Facing Observability UI** | **React + TypeScript** (embedded/desktop panel) | Pure C++ Widgets | Rapid, maintainable development of rich system topology graphs and audit timelines; communicates only via typed local IPC. |
| **Local AI Inference** | **`llama.cpp` (Vulkan / CUDA)** | Mandatory cloud APIs, heavy Python-only stacks | C++ efficiency, GGUF quantization for 6 GB VRAM, zero mandatory cloud dependency, replaceable via OpenAI-compatible local socket. |
| **Filesystem** | **Btrfs** (`zstd`, subvolumes) | ext4, OpenZFS | Mainline Linux GPL, instant CoW snapshots, low RAM overhead on 24 GB host (unlike ZFS ARC). |
| **IPC & Desktop Bus** | **Unix Domain Sockets (`SO_PEERCRED`) + D-Bus** | Custom kernel syscalls, HTTP-only | `SO_PEERCRED` provides kernel-verified PID/UID; D-Bus integrates natively with `systemd`, `polkit`, `xdg-desktop-portal`, and AT-SPI2. |

---

## 2. Key Architecture Decision Records (ADRs)

- **ADR-001 (No Custom Kernel):** Developing a custom kernel sacrifices RTX 4050, RTL8852BE, and Intel SOF drivers plus Flatpak/Wayland compatibility. Revisit only if a hard real-time or formal-verification requirement cannot be met in Linux user space.
- **ADR-002 (Fail-Closed Rust Control Plane):** Separating `sam-policyd` (policy) from `sam-authorityd` (execution) ensures a compromised AI planner cannot bypass authorization.
- **ADR-003 (iGPU-First Compositing):** Binding `kwin_wayland` to the Intel iGPU preserves ~5.2+ GB of the RTX 4050's 6 GB VRAM for local AI and GPU workloads.
- **ADR-004 (4-Tier App Integration):** Combining native `sam-app-sdk` manifests with AT-SPI2 and XDG Portals avoids forcing every existing Linux app to be rewritten before SAM OS is useful.
