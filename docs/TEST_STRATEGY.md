# Testing, Verification, and Failure Strategy (`TEST_STRATEGY.md`)

## 1. Test Pyramid & Safety Rules

All automated and manual testing runs in **unit harnesses, QEMU/KVM virtual machines, or non-destructive Live USB sessions**. Physical Windows 11 partitions are never touched.

| Level | Scope | Tooling | Pass Criteria |
| :--- | :--- | :--- | :--- |
| **Unit Tests** | Token signing, CDT revocation, `openat2` path confinement, policy rules | `cargo test` (Rust), `vitest` (TS) | 100% pass on security-critical paths; fuzzing on IPC parsers |
| **Integration Tests** | `sam-agentd` $\leftrightarrow$ `sam-policyd` $\leftrightarrow$ `sam-authorityd` $\leftrightarrow$ `sam-verifyd` | `nixosTest` (QEMU VM driver) | Full capability request/approve/execute/verify/revoke lifecycle |
| **Desktop & Portal E2E** | KWin Wayland, `xdg-desktop-portal-kde`, AT-SPI2, PipeWire | `nixosTest` + headless Wayland/AT-SPI2 | Approval dialog renders; app capability manifest discovered & invoked |
| **Chaos & Failure Tests** | Kill `sam-policyd`, corrupt config, full disk, VRAM exhaustion | Automated fault injection in VM | Fail-closed denial; NixOS generation rollback succeeds |
| **Hardware Live-USB Matrix** | Wi-Fi, SOF audio/mic, `nvidia-open` PRIME, suspend/resume | Live ISO on target laptop | Zero kernel panics; all core peripherals functional |

---

## 2. Mandatory Failure Scenarios to Verify

1. **Policy Daemon Crash (`sam-policyd` killed):** `sam-authorityd` must immediately fail-closed (`ERR_POLICY_UNAVAILABLE`) for every request until `systemd` restarts `sam-policyd`.
2. **Symlink Escape Attempt:** Agent passes `/home/user/project/link_to_etc_shadow`; `openat2(RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS)` must reject with `ERR_SCOPE_MISMATCH`.
3. **Token Replay / Expiration:** Expired or revoked capability token must be rejected deterministically.
4. **False AI Success Claim:** Simulated broken service where command returns 0 but unit crashes 100 ms later; `sam-verifyd` must report `verify.failed` rather than success.
5. **Broken NixOS Configuration:** Boot into a deliberately broken generation in VM and verify `systemd-boot` rollback to prior generation.
