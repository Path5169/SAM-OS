# Research Sources and Primary Technical References

This document catalogs the primary technical documentation, specifications, kernel references, and architectural papers used to design **SAM OS**. All architectural decisions trace back to verified documentation rather than marketing claims.

---

## 1. Microkernels, Capability Systems, and Alternative OS Designs

| Topic | Primary Source / Specification | Key Technical Findings Applied to SAM OS |
| :--- | :--- | :--- |
| **seL4 Microkernel & Capabilities** | [seL4 Documentation](https://docs.sel4.systems/) & *The seL4 Microkernel – An Introduction* (Gernot Heiser, UNSW / seL4 Foundation) | Capability Spaces (CSpaces), Capability Derivation Trees (CDT) for cascading revocation, and separating mechanism from policy. SAM OS adapts CDT-style parent-child revocation for user-space agent capabilities in `sam-policyd`. |
| **FreeBSD Capsicum** | FreeBSD Man Pages: `capsicum(4)`, `rights(4)`, `cap_enter(2)`, `cap_rights_limit(2)`, `libcasper(3)` ([docs.freebsd.org](https://docs.freebsd.org/)) | Capability mode (`cap_enter`) removes global namespace access; `libcasper` safely delegates specific privileged queries. Validates SAM OS's principle that sandboxed/AI processes must not hold ambient authority. |
| **FreeBSD ZFS Boot Environments** | FreeBSD Handbook (ZFS Boot Environments) & `bectl(8)` / `libbe(3)` | Atomic, bootable dataset clones enable instant rollback on failed upgrades. |
| **Redox OS** | [The Redox OS Book](https://doc.redox-os.org/book/) | Rust microkernel + "Schemes" (file-like IPC routing for devices/filesystems) + `RedoxFS` (CoW in Rust). Demonstrates Rust's viability for OS services, while highlighting the driver ecosystem gap of non-Linux kernels. |
| **SerenityOS** | SerenityOS Source & Docs (`Kernel`, `LibIPC`, `LibGUI`, `WindowServer`) | Typed `.ipc` interface definitions compiled to proxy/stub code eliminate ad-hoc byte parsing; clean monolithic C++ readability. Inspires SAM OS's schema-driven IPC contracts. |

---

## 2. Production Desktop Operating Systems

| Topic | Primary Source / Specification | Key Technical Findings Applied to SAM OS |
| :--- | :--- | :--- |
| **Windows 11 Security & Automation** | Microsoft Learn: Virtualization-based Security (VBS), HVCI, AppContainer Isolation, Win32 App Isolation, UI Automation (UIA), UIPI | VBS/HVCI isolates secrets in VTL1; AppContainer enforces default-deny SIDs with declared capabilities; UIPI blocks lower-integrity input injection. Highlights the need for sanctioned semantic automation channels rather than raw input injection. |
| **macOS Security & IPC** | Apple Developer Docs: App Sandbox (`seatbelt`), Endpoint Security Framework (ESF), System Extensions, TCC (`tccd`), XNU (`apple-oss-distributions/xnu`) | ESF separates `NOTIFY` (async telemetry) from `AUTH` (synchronous kernel-paused allow/deny). TCC binds permissions to code-signing identity (`cdhash`), though TCC prompt fatigue and private-framework opacity are known developer pain points. |

---

## 3. Linux Kernel, Immutable Distributions, and Desktop Stack

| Topic | Primary Source / Specification | Key Technical Findings Applied to SAM OS |
| :--- | :--- | :--- |
| **NixOS & Nix Flakes** | [NixOS Manual](https://nixos.org/manual/nixos/stable/), [Nix Reference Manual (Flakes)](https://nix.dev/manual/nix/) | Content-addressed `/nix/store`, pinned `flake.lock` inputs, atomic profile switching, and bootloader generation rollback. |
| **Fedora Atomic (`bootc` / OSTree)** | [Fedora Atomic Desktops Docs](https://docs.fedoraproject.org/en-US/atomic-desktops/), [OSTree Docs](https://ostree.readthedocs.io/), [bootc](https://github.com/containers/bootc) | Read-only `/usr` with ComposeFS/EROFS integrity verification, OCI container-native OS deployment, Flatpak + Toolbx separation of host OS vs. user apps. |
| **Wayland & KDE Plasma 6 (KWin)** | [KDE Developer Docs](https://develop.kde.org/) (KWin Scripting, Plasma 6 / KF6 / Qt 6), Wayland Protocol Specs | Client isolation by design; KWin D-Bus scripting (`org.kde.KWin /Scripting`) and EIS (Emulated Input Server) provide controlled automation without X11 global eavesdropping. |
| **XDG Desktop Portals & PipeWire** | [Flatpak / XDG Desktop Portal Docs](https://flatpak.github.io/xdg-desktop-portal/), [PipeWire Docs](https://docs.pipewire.org/) | `xdg-desktop-portal-kde` brokers file pickers, screencasts, and remote desktop via user consent; PipeWire handles low-latency audio and Wayland compositor DMA-BUF video streams. |
| **AT-SPI2 Accessibility** | freedesktop.org AT-SPI2 / D-Bus Accessibility Specs | Exposes UI widget trees, roles, states, and actions over D-Bus independently of compositor pixel buffers. |
| **Filesystems (Btrfs / ZFS / ext4)** | Linux Kernel Documentation (`Documentation/filesystems/btrfs.rst`, `ext4.rst`), OpenZFS Docs | Btrfs is mainline GPL, provides instant CoW subvolume snapshots, `zstd` transparent compression, and data+metadata checksums (avoiding RAID5/6; using `chattr +C` for VM images). OpenZFS is CDDL (out-of-tree on Linux) with high ARC RAM overhead. |

---

## 4. Target Hardware & Local AI Inference

| Topic | Primary Source / Specification | Key Technical Findings Applied to SAM OS |
| :--- | :--- | :--- |
| **Host Hardware Baseline** | Direct read-only WMI/CIM inspection of target laptop (2026-12-14) | Intel Core 5 210H (8C/12T), Intel iGPU + NVIDIA RTX 4050 Laptop (6 GB VRAM), 24 GB RAM, Samsung 512 GB NVMe, Realtek RTL8852BE-VT Wi-Fi 6, Realtek GbE, Intel SOF + Realtek HD Audio. |
| **NVIDIA Open Kernel Modules** | [NVIDIA Open GPU Kernel Modules](https://github.com/NVIDIA/open-gpu-kernel-modules) | Ada Lovelace (RTX 4050) is fully supported by dual-licensed MIT/GPLv2 `nvidia-open` modules (560/570+ series), enabling cleaner integration with modern Linux kernels and PRIME render offload. |
| **Realtek RTL8852BE & Intel SOF** | Linux Kernel `drivers/net/wireless/realtek/rtw89` & Sound Open Firmware (`thesofproject.org`) | Mainline `rtw89_8852be` requires kernel 6.5+ (6.12+ recommended) and current `linux-firmware`; Intel SST audio requires `sof-firmware` + `snd_sof_pci_intel_*` modules. |
| **Local LLM Inference (6 GB VRAM)** | `llama.cpp` Documentation (CUDA & Vulkan backends, Flash Attention, KV Cache Quantization) | On 6 GB VRAM (with ~0.5–1.0 GB reserved by desktop compositor), 7B–8B `Q4_K_M` (~4.8 GB) or 3B–4B `Q5_K_M`/`Q8_0` models fit entirely in VRAM. Vulkan backend offers ~40 MB binary footprint and competitive decode speed via `VK_NV_cooperative_matrix2`, while CUDA excels at prompt prefill. |
