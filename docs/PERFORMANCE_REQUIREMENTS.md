# Performance Requirements & Benchmarks (`PERFORMANCE_REQUIREMENTS.md`)

All targets below are **engineering budgets** to be measured on the target hardware (Intel Core 5 210H, 24 GB RAM, RTX 4050 6 GB, Samsung NVMe). No fabricated benchmark results are claimed here; baselines will be recorded in Phase 1–2 testing.

---

## 1. System Resource Budgets

| Metric | Target Budget | Measurement Method |
| :--- | :--- | :--- |
| **Cold Boot to Login (Live/NVMe)** | $\le 15\text{ s}$ (NVMe) | `systemd-analyze` |
| **Idle System RAM (Desktop + SAM Daemons, no LLM loaded)** | $\le 2.5\text{ GB}$ of 24 GB | `free -m` / `systemd-cgtop` |
| **Idle RTX 4050 VRAM Usage** | $\le 150\text{ MB}$ (compositor on Intel iGPU) | `nvidia-smi` |
| **SAM Control Plane CPU Overhead (Idle)** | $< 1\%$ total CPU | `pidstat` / `cgroups v2` `cpu.stat` |
| **Policy + Authority IPC Roundtrip** | $\le 5\text{ ms}$ (cached/ALLOW) | `sam-bench` integration harness |
| **Local LLM Token Gen (7B `Q4_K_M`, RTX 4050)** | Target $\ge 30\text{ tok/s}$ decode | `llama-bench` (to be measured on hardware) |
| **Pre-Update Btrfs Snapshot Time** | $< 1\text{ s}$ | `time btrfs subvolume snapshot -r` |

---

## 2. Memory Pressure & Thermal Guardrails

- **zram Swap:** Enable compressed `zram` (50% of RAM, `zstd`) as a safety net under heavy compilation + local LLM + browser workloads.
- **cgroups v2 Slice Isolation:**
  - `system-sam.slice`: Guaranteed minimum CPU/IO weight for `sam-policyd` and `sam-authorityd` so UI/AI load never starves security enforcement.
  - `user-ai.slice`: Memory high-water mark (`MemoryHigh=12G`) and `OOMScoreAdjust=300` on `llama-server` so the kernel reclaims AI memory before killing desktop apps or the Wayland compositor.
- **Thermal Protection:** `thermald` + `power-profiles-daemon` monitor CPU/GPU package temperatures and throttle background indexing/inference before acoustic or thermal limits are hit.
