# Permission and Capability Policy Engine (`sam-policyd`)

## 1. Design Goals

Inspired by **seL4's Capability Derivation Trees (CDT)** and **FreeBSD Capsicum**, `sam-policyd` replaces coarse binary admin prompts (`polkit` / `sudo`) with **granular, scoped, revocable capabilities** enforced independently of the AI model.

---

## 2. Policy Decisions

Every capability request resolves to one of three deterministic verdicts:
1. **`ALLOW`:** Operation proceeds immediately (e.g., reading hardware sensors, listing running apps, reading an explicitly shared project folder).
2. **`DENY`:** Operation is blocked unconditionally (e.g., reading `/etc/shadow`, modifying EFI boot partition, disabling firewall, exfiltrating SSH keys).
3. **`REQUIRE_APPROVAL`:** Execution pauses; `sam-policyd` invokes the trusted desktop approval dialog (`sam-prompt-ui` via Wayland layer-shell) showing exact subject, operation, target resource, and requested duration.

---

## 3. Capability Token Schema

```json
{
  "token_id": "cap-77a1b2c3",
  "parent_token_id": "cap-root-task-42",
  "subject": {
    "uid": 1000,
    "unit": "sam-agentd.service",
    "task_id": "task-42"
  },
  "action": "fs.write_atomic",
  "resource_scope": {
    "path_prefix": "/home/user/Projects/sam-demo",
    "allow_create": true,
    "allow_delete": false
  },
  "constraints": {
    "max_uses": 5,
    "expires_at": "2026-12-14T18:45:00+05:30"
  },
  "issued_at": "2026-12-14T18:35:00+05:30",
  "signature": "ed25519:..."
}
```

---

## 4. Capability Derivation & Cascading Revocation

```mermaid
flowchart TD
    Root["Task Root Capability (task-42, TTL: 15m)"]
    Child1["fs.read (/home/user/Projects/sam-demo)"]
    Child2["fs.write_atomic (/home/user/Projects/sam-demo/README.md)"]
    Child3["app.invoke (kate: document.save)"]

    Root --> Child1
    Root --> Child2
    Root --> Child3
```

- **Attenuation:** A delegated child token can **only** narrow (attenuate) the parent's scope, action set, or TTL—never expand it.
- **Instant Revocation:** Revoking `task-42` in `sam-policyd` (via user click, emergency kill-switch hotkey, or timeout) immediately invalidates `Root` and all derived children (`Child1`, `Child2`, `Child3`). `sam-authorityd` checks revocation state synchronously before execution.

---

## 5. Operation Classification & Policy Inheritance

| Risk Tier | Examples | Default Rule |
| :--- | :--- | :--- |
| **Tier 0: Read-Only Telemetry** | `hw.sensors`, `process.list`, `service.status` | `ALLOW` for trusted user/agent; rate-limited |
| **Tier 1: Scoped User Data Read** | `fs.read_range` inside user-approved workspace | `ALLOW` within task scope; `REQUIRE_APPROVAL` outside |
| **Tier 2: State-Changing / App Action** | `fs.write_atomic`, `service.restart`, `net.connect` | `REQUIRE_APPROVAL` (single-use or task-TTL) |
| **Tier 3: Sensitive / Destructive** | `fs.delete`, `system.update_apply`, `power.reboot`, `~/.ssh/*` | `REQUIRE_APPROVAL` (explicit per-action) or `DENY` for autonomous tasks |

User-configurable policies are stored declaratively in `/etc/sam/policy.toml` (Nix-managed) with user overrides in `~/.config/sam/trust-policy.toml`. All policy evaluations are logged to `sam-eventd`.
