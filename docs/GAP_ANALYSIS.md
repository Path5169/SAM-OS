# Gap Analysis: Verified Problems, Limitations, and Opportunities

This document distinguishes between genuine architectural gaps in current desktop operating systems, implementation limitations, and intentional security restrictions—identifying exactly where **SAM OS** adds real engineering value.

---

## 1. Verified Gaps in Existing Desktop Operating Systems

### Gap 1: The Automation-Security Paradox
- **Current State:** On X11, any process can eavesdrop on all keystrokes and inject synthetic clicks anywhere (insecure). On Wayland, Windows 11 (UIPI + AppContainer), and macOS (TCC + App Sandbox), strict isolation blocks unauthorized cross-app inspection and input injection.
- **Why It's a Problem:** Intelligent agents and automation tools are forced into a bad binary choice: either disable security boundaries (running as root / disabling Wayland protections) or rely on fragile, high-latency screenshot + OCR + simulated mouse-click loops.
- **SAM OS Opportunity:** Establish a **4-tier Application Interaction Hierarchy**:
  1. **Native Semantic Capability APIs** (`sam-app-sdk` over D-Bus/Unix sockets)
  2. **Accessibility & Semantic Trees** (AT-SPI2)
  3. **Structured System Interfaces** (XDG Desktop Portals, KWin D-Bus, EIS)
  4. **Visual / Pixel Fallback** (explicitly scoped PipeWire screencast + user approval)

### Gap 2: Coarse, Stateless Permission Models
- **Current State:** Linux `polkit` prompts are typically binary (authenticate as admin for a broad action, often cached for 5 minutes without task or resource scoping). macOS TCC grants blanket access (e.g., "Full Disk Access" or "Accessibility") permanently to a binary rather than to a specific task or directory.
- **Why It's a Problem:** Users cannot grant an AI agent or application *"read-only access to `~/Projects/foo` for 10 minutes"* or *"permission to restart `docker.service` once for this task."*
- **SAM OS Opportunity:** `sam-policyd` implements **task-scoped, resource-scoped, time-bounded capability tokens** with a Capability Derivation Tree (CDT) for instant cascading revocation.

### Gap 3: Unverified Action Claims & Poor Causal Observability
- **Current State:** Existing OSes have logs (`journald`, Event Viewer, Console.app) and resource monitors (`htop`, Task Manager, `btop`), but they are disconnected. Neither users nor agents have a unified, causal view of *"Agent X requested Action Y -> Policy Z approved -> Service W modified File F -> Verification V confirmed."*
- **Why It's a Problem:** AI assistants frequently hallucinate success ("I have updated your config") when a command silently failed, timed out, or hit a permission error.
- **SAM OS Opportunity:** `sam-eventd` + `sam-verifyd` enforce **observable execution results** and tag every piece of system knowledge as **Observed Fact**, **Verified Result**, **Inference**, or **Unknown**.

### Gap 4: Fragmented System Configuration & Fragile Upgrades
- **Current State:** Traditional distros (Ubuntu, Arch) mutate `/etc` and `/usr` in place, causing configuration drift and non-reproducible bugs. NixOS solves reproducibility but has a steep CLI-only UX; Fedora Atomic solves immutability but lacks fine-grained declarative state.
- **SAM OS Opportunity:** Combine **NixOS declarative Flakes** with **Btrfs subvolume snapshots** and expose generation management, diffing, and rollback natively in the KDE Plasma 6 system settings and recovery UI.

### Gap 5: Cloud-Coupled AI Assistants
- **Current State:** Commercial OS AI integrations (e.g., Windows Copilot, cloud-backed assistants) depend on remote APIs, send user context off-device, and lack deep local system authority governance.
- **SAM OS Opportunity:** **Local-first intelligence** via `llama.cpp` (Vulkan/CUDA) sized realistically for consumer 6 GB VRAM GPUs (3B–8B quantized models), with optional, explicitly gated network access.

---

## 2. Intentional Restrictions SAM OS Must Preserve

SAM OS must **not** "fix" intentional security boundaries by weakening them:
- **Wayland Client Isolation:** Apps must remain unable to spy on other windows or inject global keystrokes without explicit EIS/Portal authorization.
- **Kernel/User-Space Separation:** AI and application logic must never run in Ring 0.
- **Privilege Separation:** The AI orchestrator (`sam-agentd`) must remain an unprivileged user-space service; only `sam-authorityd` holds narrow, audited privileges.

---

## 3. Honest Constraints & Open Challenges

1. **Legacy App Adoption:** Existing Linux apps (Firefox, VS Code, LibreOffice) will not implement `sam-app-sdk` manifests overnight. SAM OS *must* rely heavily on Tier 2 (AT-SPI2) and Tier 3 (XDG Portals / KWin / CLI / DBus) for existing software.
2. **6 GB VRAM Ceiling:** Running a local 7B–8B `Q4_K_M` model leaves ~0.5–1.2 GB VRAM headroom when a Wayland compositor and browser are open. Model unloading, dynamic context sizing, and CPU/iGPU fallback must be engineered carefully.
3. **Nvidia Hybrid Graphics on Wayland:** While `nvidia-open` 560/570+ has greatly improved Wayland explicit sync, external HDMI/DisplayPort routing and RTD3 power management on laptops still require hardware-specific validation.
