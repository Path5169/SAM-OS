# Desktop Environment & User Experience (`DESKTOP_UX.md`)

## 1. Shell Strategy: Extending KDE Plasma 6 (Not Rebuilding from Scratch)

Building a production Wayland compositor, multi-monitor manager, lock screen, power applet, and settings framework from scratch would take years. **KDE Plasma 6** (Qt 6 + KF6 + `kwin_wayland`) already provides rock-solid Wayland compositing, fractional scaling, HDR/multi-monitor support, global shortcuts, and `xdg-desktop-portal-kde`.

SAM OS **extends** KDE Plasma 6 with:
- A curated, minimal-by-default Plasma 6 layout (clean top/bottom panel, KRunner-backed unified launcher, virtual desktop overview).
- **Native SAM Plasma Applets & Layer-Shell Surfaces:**
  1. **SAM Command & Status Drawer** (`Super+Space` or panel icon): Optional AI task bar + live task status.
  2. **Capability Approval Prompt** (`sam-prompt-ui`): High-contrast, non-spoofable Wayland layer-shell modal showing *Who*, *Action*, *Target Resource*, and *TTL*, with `Allow Once`, `Allow for Task`, and `Deny`.
  3. **System Topology & Observability View** (`sam-monitor-ui`): React/TypeScript (hosted in a lightweight WebKitGTK/Tauri or Qt WebEngine view, or native QML) visualizing real-time processes, `systemd` services, hardware, active capability tokens, and causal event trails from `sam-eventd`.

---

## 2. Information Architecture & Direct User Control

- **100% Direct-Manipulation Parity:** Every OS setting, file operation (Dolphin), app launch, and snapshot rollback works without touching AI.
- **Visual Design System:**
  - High-legibility sans-serif typography (Inter / Noto Sans) + JetBrains Mono for system telemetry/paths.
  - Semantic status colors strictly reserved for real state: Emerald (Verified), Amber (Approval Required / Pressure), Crimson (Denied / Failed), Slate (Observed Idle).
  - Zero decorative fake-AI animations or simulated "neural" graphics.
- **Emergency Kill Switch:** `Super+Shift+Esc` immediately revokes all active agent capability tokens and terminates `sam-agentd`.
