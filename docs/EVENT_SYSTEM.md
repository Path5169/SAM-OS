# Unified Event & Observability Infrastructure (`sam-eventd`)

## 1. Purpose

`sam-eventd` provides a single, low-overhead, structured event bus and audit log so both human users and authorized agents can observe **what the operating system is actually doing** in real time.

---

## 2. Event Categories & Sources

| Event Domain | Source | Example Event Types |
| :--- | :--- | :--- |
| **Process & Service** | `systemd` D-Bus, `proc` / eBPF / netlink proc connector | `process.started`, `process.exited`, `service.state_changed`, `service.failed` |
| **Application** | `sam-appd`, KWin Wayland | `app.launched`, `app.focused`, `app.capability_invoked`, `app.crashed` |
| **Resource Pressure** | `cgroups v2` PSI (Pressure Stall Info), NVML/`sysfs` | `resource.cpu_pressure`, `resource.ram_pressure`, `gpu.vram_pressure` |
| **Hardware & Storage** | `udev`, `udisks2`, Btrfs scrub/smartd | `hw.usb_attached`, `hw.display_connected`, `storage.snapshot_created`, `storage.smart_warn` |
| **Network** | `NetworkManager`, `nftables` | `net.connectivity_changed`, `net.wifi_roamed`, `net.firewall_blocked` |
| **Security & Policy** | `sam-policyd`, `sam-authorityd` | `policy.token_issued`, `policy.approval_requested`, `policy.denied`, `policy.revoked` |
| **System Lifecycle** | NixOS activation, `sam-verifyd` | `system.update_staged`, `system.rollback_triggered`, `verify.passed`, `verify.failed` |

---

## 3. Event Schema

```json
{
  "event_id": "evt-0192a4f0",
  "timestamp": "2026-12-14T18:40:12.402+05:30",
  "source_unit": "sam-authorityd.service",
  "domain": "service",
  "event_type": "service.state_changed",
  "epistemic_class": "observed_fact",
  "severity": "info",
  "subject_pid": 4128,
  "correlation_id": "task-42",
  "payload": {
    "unit": "pipewire.service",
    "old_state": "reloading",
    "new_state": "active"
  }
}
```

### Epistemic Classification (Mandatory)
Every record surfaced to the UI or AI carries one of four strict tags:
1. **`observed_fact`:** Direct kernel/`systemd`/`udev` telemetry.
2. **`verified_result`:** Confirmed by `sam-verifyd` postcondition check.
3. **`inference`:** Derived correlation or AI diagnosis (never presented as fact).
4. **`unknown`:** Missing telemetry or unverified external state.

---

## 4. Performance, Access Control & Retention

- **Overhead Control:** High-frequency metrics (CPU/RAM/GPU) are sampled at configurable intervals (default 1 Hz when UI is open, 0.1 Hz background) using ring buffers; no per-syscall logging in normal operation.
- **Subscription ACLs:** Unprivileged apps can subscribe only to their own lifecycle events; `sam-agentd` and the desktop System Topology UI require explicit `event.subscribe` capabilities.
- **Persistence:** Security/audit events (`policy.*`, `authority.*`, `system.*`) are flushed to an append-only SQLite/WAL or `journald` structured store with configurable retention (default 30 days).
