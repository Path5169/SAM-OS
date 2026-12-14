# Security Architecture & Threat Model

## 1. Security Philosophy

SAM OS applies **defense in depth**: no single component—especially not the AI model—is trusted implicitly. Security boundaries are enforced at the kernel, `systemd`, Wayland, D-Bus, and `sam-policyd` layers.

---

## 2. Trust Boundaries

1. **TB-1 (Kernel / User-Space):** Hardware, drivers, LSMs, cgroups v2, `seccomp`, and `openat2` vs. user processes.
2. **TB-2 (Control Plane / Session):** `sam-authorityd` + `sam-policyd` vs. unprivileged user session (`sam-agentd`, desktop apps).
3. **TB-3 (Application Isolation):** Wayland compositor (`kwin_wayland`), Flatpak/Bubblewrap sandboxes, and `xdg-desktop-portal` vs. individual apps.
4. **TB-4 (Local / Network):** `nftables` default-deny inbound firewall + explicit outbound network permissions for agents.

---

## 3. Threat Matrix & Mitigations

| Threat | Attack Vector | Mitigation in SAM OS |
| :--- | :--- | :--- |
| **Prompt Injection / Compromised AI** | Malicious file or web content tricks `sam-agentd` into calling destructive actions | `sam-agentd` has zero root/shell access; `sam-policyd` enforces `REQUIRE_APPROVAL` for mutations and `DENY` for sensitive paths (`~/.ssh`, `/etc`, EFI). |
| **Malicious Application** | Third-party app attempts to spy on windows, keystrokes, or other apps' files | Wayland client isolation + Flatpak/Bubblewrap + XDG Desktop Portals + `sam-appd` capability checks. |
| **Privilege Escalation** | Exploiting `sam-authorityd` IPC parser or path traversal | Written in memory-safe Rust; `SO_PEERCRED` peer auth; `openat2(RESOLVE_BENEATH \| RESOLVE_NO_SYMLINKS)`; `systemd` `NoNewPrivileges=yes` + `SystemCallFilter`. |
| **Credential Exposure** | Agent or app reading `~/.ssh`, browser cookies, or keyrings | Sensitive paths classified Tier 3 `DENY` for agents; secrets stored in `gnome-keyring`/KWallet/TPM2-backed store with per-app ACLs. |
| **Supply-Chain Compromise** | Tampered package, Nix input, or model weights | `flake.lock` cryptographic SHA-256 pinning; Flatpak GPG signatures; local GGUF SHA-256 verification before loading. |
| **Malicious or Broken Update** | Corrupt system update bricks boot or disables security | Atomic NixOS generations + pre-update Btrfs snapshots + UEFI Secure Boot (with `lanzaboote` once deployed to physical hardware). |
| **Data Corruption / Disk Theft** | Bit rot or physical laptop theft | Btrfs data+metadata checksums (`scrub`); LUKS2 full-disk encryption (TPM2 + passphrase) for production installs. |
| **Silent Service Failure** | Critical security daemon (`sam-policyd`) crashes leaving fail-open state | **Fail-closed design:** `sam-authorityd` denies all requests if `sam-policyd` is unreachable; `systemd` `Restart=on-failure` + watchdog. |

---

## 4. Security Controls Summary

- **Mandatory Access Control:** AppArmor or SELinux profiles + Landlock LSM for custom Rust daemons.
- **Disk Encryption (Production):** LUKS2 + Argon2id (not applied to host Windows 11 disk during VM/live-USB dev).
- **Emergency Kill Switch:** Hardware/desktop hotkey (`Super+Shift+Esc`) sends `SIGKILL` to `sam-agentd` and triggers `sam-policyd` global task-token revocation immediately.
