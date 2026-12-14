# Hardware Compatibility & Validation Plan (`HARDWARE_COMPATIBILITY.md`)

## 1. Verified Target Machine Inventory (Read-Only Inspection)

Inspected on `2026-12-14` via Windows WMI/CIM without modifying any disk, partition, or firmware:

| Subsystem | Inspected Hardware | Linux Kernel 6.12+ Driver / Firmware | Risk Level |
| :--- | :--- | :--- | :--- |
| **CPU** | Intel Core 5 210H (8C / 12T) | `intel_pstate` + EEVDF scheduler | Low (mainline) |
| **iGPU** | Intel Integrated Graphics | `i915` / `xe` DRM + Mesa | Low (mainline) |
| **dGPU** | NVIDIA GeForce RTX 4050 Laptop (6 GB) | `nvidia-open` ($\ge 560/570$) + `nvidia-powerd` | Medium (Wayland explicit sync & RTD3 power) |
| **RAM** | 24 GB (23.64 GB usable) | Standard x86_64 | Low |
| **NVMe SSD** | Samsung MZVL8512HFLU-00BH1 (512 GB) | `nvme` mainline | Low |
| **Wi-Fi 6** | Realtek RTL8852BE-VT | `rtw89_8852be` + `linux-firmware` | Medium (check BT/Wi-Fi coexistence & suspend) |
| **Ethernet** | Realtek Gaming GbE | `r8169` | Low |
| **Audio / Mic** | Intel SST/SOF + Realtek HD Audio + NVIDIA HDA | `snd_sof_pci_intel_*` + `sof-firmware` | Medium-High (mic routing / speaker amps) |

---

## 2. Non-Destructive Validation Roadmap

> **Constraint:** Windows 11 and the physical 512 GB NVMe remain completely untouched during Phases 1–2.

1. **Phase 1 — QEMU/KVM Virtual Machine (on Windows Host / Disposable `.qcow2`):**
   - Validate NixOS Flake evaluation, Btrfs subvolume layout, `sam-authorityd` / `sam-policyd` / `sam-eventd` IPC, KDE Plasma 6 Wayland session, and `llama.cpp` CPU/Vulkan-virtio smoke tests.
2. **Phase 2 — Live USB Boot (Read-Only Hardware Probe):**
   - Boot a NixOS-based SAM OS Live ISO from an external USB drive (zero writes to internal NVMe).
   - Verify: `lspci -k`, `rtw89_8852be` Wi-Fi throughput & BT pairing, `aplay -l` / `wpctl status` (Intel SOF speakers + internal mic), `nvidia-smi` + `glxinfo` PRIME offload, touchpad gestures, brightness keys, HDMI external display, and `systemctl suspend` resume.
3. **Phase 3 — Dedicated External NVMe / Test Partition (Only After Explicit User Approval):**
   - Soak-test RTD3 dGPU power draw, thermal behavior under `llama-server` load, and dual-boot `systemd-boot` safety.
