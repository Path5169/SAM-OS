# Kernel, Driver, and Hardware Integration Layer

## 1. Kernel Selection: Mainline Linux Kernel ($\ge 6.12$ LTS / Current)

SAM OS adopts the **mainline Linux kernel** (packaged and pinned via NixOS Flakes) rather than building a custom kernel or adopting FreeBSD/Redox/seL4.

### Why Linux?
- **Hardware Coverage:** Full upstream support for Intel Core 5 210H (hybrid P/E-core scheduling via Intel Thread Director / `sched_ext` / EEVDF), Intel integrated graphics (`i915`/`xe`), NVIDIA RTX 4050 (`nvidia-open`), Realtek RTL8852BE-VT (`rtw89_8852be`), and Intel Smart Sound Technology (`snd_sof_pci_intel_*`).
- **Isolation Primitives:** Mature **cgroups v2**, **namespaces** (PID, mount, net, user, IPC), **seccomp-bpf**, **Landlock LSM**, and **AppArmor/SELinux**.
- **No AI in Kernel Space:** All inference, planning, and policy logic stays strictly in user space to protect kernel stability and security.

---

## 2. Hardware Subsystem Architecture

```mermaid
flowchart LR
    subgraph Hardware["Physical Hardware"]
        CPU["Intel Core 5 210H"]
        iGPU["Intel Integrated Graphics"]
        dGPU["NVIDIA RTX 4050 (6 GB)"]
        Audio["Intel SOF + Realtek ALC"]
        Net["RTL8852BE Wi-Fi 6 + GbE"]
        NVMe["Samsung 512 GB NVMe"]
    end

    subgraph KernelDrivers["Linux Kernel Drivers"]
        Sched["EEVDF + intel_pstate"]
        DRM_I["i915 / xe DRM"]
        DRM_N["nvidia-open (MIT/GPLv2)"]
        SOF["snd_sof_pci + HDA"]
        RTW["rtw89_8852be + r8169"]
        BLK["nvme + btrfs"]
    end

    subgraph UserDaemons["Hardware & System Services"]
        Udev["systemd-udevd"]
        PW["PipeWire + WirePlumber"]
        NM["NetworkManager + wpa_supplicant"]
        PPD["power-profiles-daemon + thermald"]
        KWin["KWin Wayland (iGPU primary)"]
        CUDA["llama-server (dGPU compute)"]
    end

    CPU --> Sched --> PPD
    iGPU --> DRM_I --> KWin
    dGPU --> DRM_N --> CUDA
    Audio --> SOF --> PW
    Net --> RTW --> NM
    NVMe --> BLK
    KernelDrivers --> Udev
```

---

## 3. Hybrid Graphics & VRAM Partitioning Strategy

On the target laptop (Intel iGPU + NVIDIA RTX 4050 with 6 GB VRAM), running the desktop compositor on the NVIDIA GPU wastes 0.5–1.2 GB of precious VRAM and increases idle power draw. SAM OS enforces **iGPU-First Hybrid Graphics**:

1. **Primary Display Compositor:** `kwin_wayland` renders the desktop shell, windows, and animations on the **Intel iGPU** (`i915`/`xe`), keeping RTX 4050 VRAM nearly 100% free when idle.
2. **On-Demand dGPU Offload:** Gaming, 3D rendering, and local LLM inference (`llama-server`) target the RTX 4050 via **PRIME Render Offload** (`__NV_PRIME_RENDER_OFFLOAD=1`) or explicit CUDA/Vulkan device selection (`VK_ICD_FILENAMES` / `CUDA_VISIBLE_DEVICES=0`).
3. **Runtime D3 (RTD3) Power Management:** When `llama-server` and GPU-heavy apps are idle, the RTX 4050 enters low-power D3cold state via `nvidia-powerd` / PCIe runtime PM.

---

## 4. Hardware Abstraction & Higher-Level Communication

Higher-level SAM services **never** poke `/dev/*` or `/sys/*` arbitrarily:
- **Device Discovery:** `sam-authorityd` queries `udev` (`libudev`) and `sysfs` read-only for hardware inventory, battery telemetry, and thermal sensors.
- **Audio & Video Routing:** Managed exclusively by **PipeWire + WirePlumber**, exposing D-Bus/pw-cli controls.
- **Networking:** Managed exclusively by **NetworkManager** (Wi-Fi/Ethernet/DNS) and **nftables** (firewall).
- **Power & Sleep:** Managed by **systemd-logind** and **power-profiles-daemon** (with `thermald` for Intel thermal throttling protection).
