# System Authority Service (`sam-authorityd`)

## 1. Purpose and Design Philosophy

`sam-authorityd` is the **single, audited, privileged gateway** through which authorized user-space clients (including `sam-agentd`, desktop control panels, and administrative tools) inspect and modify system state.

**Core Rule:** `sam-authorityd` **never** exposes an unrestricted shell (`sh -c`) endpoint. Every operation is a strongly typed RPC method with explicit input validation, capability checks, structured output, and deterministic error codes.

---

## 2. Trust Boundary and Hardening

- **Identity Verification:** Clients connect over `/run/sam/authority.sock`. `sam-authorityd` extracts `SO_PEERCRED` (`uid`, `gid`, `pid`) and maps `pid` to its `systemd` unit / cgroup path.
- **Capability Verification:** Every request must include a `CapabilityToken` issued by `sam-policyd`. `sam-authorityd` verifies the token signature, expiration, subject binding, and resource scope before touching any system resource.
- **Systemd Sandboxing:** Even though `sam-authorityd` performs privileged operations, its `systemd` unit restricts it with `NoNewPrivileges=yes`, `ProtectKernelTunables=yes`, `ProtectKernelModules=yes`, `RestrictAddressFamilies=AF_UNIX AF_NETLINK`, and an explicit `SystemCallFilter`.

---

## 3. Standardized Operation Domains

| Domain | Example Operations | Underlying Mechanism | Default Policy Class |
| :--- | :--- | :--- | :--- |
| **Process** | `process.list`, `process.inspect`, `process.signal`, `process.set_priority` | `/proc`, `cgroups v2`, `kill(2)` | Read: `ALLOW`; Signal/Nice: `REQUIRE_APPROVAL` |
| **Service** | `service.status`, `service.start`, `service.stop`, `service.restart` | `systemd` D-Bus (`org.freedesktop.systemd1`) | Status: `ALLOW`; Mutate: `REQUIRE_APPROVAL` |
| **Application** | `app.launch`, `app.stop`, `app.list_running` | `systemd-run --user` / `xdg-desktop-portal` / `sam-appd` | Launch: `ALLOW` (scoped); Force-stop: `REQUIRE_APPROVAL` |
| **Filesystem** | `fs.stat`, `fs.read_range`, `fs.write_atomic`, `fs.mkdir`, `fs.move` | `openat2` (`RESOLVE_NO_SYMLINKS` / `BENEATH`) | Read user dir: `ALLOW` (scoped); Write/Delete: `REQUIRE_APPROVAL` |
| **Hardware** | `hw.inventory`, `hw.sensors`, `hw.gpu_status`, `hw.usb_list` | `udev`, `sysfs`, `nvidia-smi`/NVML | Read: `ALLOW` |
| **Network** | `net.status`, `net.wifi_scan`, `net.connect`, `net.firewall_rule` | `NetworkManager` D-Bus, `nftables` | Read: `ALLOW`; Connect/Firewall: `REQUIRE_APPROVAL` |
| **Power** | `power.profile_get`, `power.profile_set`, `power.suspend`, `power.reboot` | `logind`, `power-profiles-daemon` | Profile: `ALLOW`; Suspend/Reboot: `REQUIRE_APPROVAL` |
| **Updates** | `system.generations`, `system.snapshot_create`, `system.update_stage` | NixOS (`nixos-rebuild`), Btrfs (`btrfs subvolume snapshot`) | Read: `ALLOW`; Mutate: `REQUIRE_APPROVAL` |

---

## 4. Typed Request / Response Contract

```json
{
  "request_id": "req-9f3a21c0",
  "capability_token": "samcap_v1.eyJzdWIiOiJzYW0tYWdlbnRkIi...",
  "operation": "service.restart",
  "params": {
    "unit": "pipewire.service",
    "scope": "user"
  },
  "idempotency_key": "task-42-step-3"
}
```

**Structured Response:**
```json
{
  "request_id": "req-9f3a21c0",
  "status": "ok",
  "observed_state": {
    "unit": "pipewire.service",
    "active_state": "active",
    "sub_state": "running",
    "main_pid": 4128
  },
  "audit_event_id": "evt-881204",
  "verification_hint": "verify_systemd_unit_active"
}
```

**Error Codes:** `ERR_INVALID_TOKEN`, `ERR_TOKEN_EXPIRED`, `ERR_SCOPE_MISMATCH`, `ERR_APPROVAL_DENIED`, `ERR_VALIDATION_FAILED`, `ERR_PRECONDITION_FAILED`, `ERR_EXECUTION_FAILED`, `ERR_TIMEOUT`.

---

## 5. Safe Filesystem Execution (`openat2`)

To prevent path-traversal and symlink-race attacks (TOCTOU), all filesystem operations inside `sam-authorityd` use Linux's `openat2(2)` with `RESOLVE_BENEATH` and `RESOLVE_NO_SYMLINKS` anchored to the capability token's allowed root directory, plus atomic write-to-temp-and-rename for file modifications.
