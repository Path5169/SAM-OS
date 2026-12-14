# Filesystem, Snapshots, and Recovery (`FILESYSTEM_AND_RECOVERY.md`)

## 1. Filesystem Selection: Btrfs (over ZFS and ext4)

| Criterion | Btrfs | OpenZFS | ext4 |
| :--- | :--- | :--- | :--- |
| **Linux Kernel Status** | Mainline GPL (native) | Out-of-tree CDDL (kernel lag risk) | Mainline GPL (native) |
| **Snapshots & Rollback** | Instant CoW subvolume snapshots | Instant CoW dataset snapshots | None (requires LVM) |
| **Data Checksums** | Data + Metadata | End-to-End Data + Metadata | Metadata only |
| **RAM Overhead on 24 GB** | Low | High (ARC cache tuning needed) | Minimal |
| **Compression** | `zstd:3` transparent | `lz4`/`zstd` | None |

**Decision:** **Btrfs** is selected for SAM OS. It is mainline in Linux 6.12+, supports instant CoW subvolume snapshots, transparent `zstd` compression, and data+metadata checksumming without OpenZFS's out-of-tree kernel module fragility or heavy ARC memory footprint.
- **Known Btrfs Mitigations:** Avoid Btrfs RAID5/6 (single-NVMe laptop); apply `chattr +C` (No_CoW) to VM disk directories (`/var/lib/libvirt/images`) and high-churn SQLite WAL directories where fragmentation would hurt.

---

## 2. Subvolume Layout

| Subvolume | Mountpoint | Snapshot Policy | Notes |
| :--- | :--- | :--- | :--- |
| `/@` | `/` | Pre/post `nixos-rebuild` | Root state (mostly Nix symlinks) |
| `/@nix` | `/nix` | Excluded (reproducible) | Content-addressed `/nix/store` |
| `/@home` | `/home` | Hourly + Daily (kept 7d/4w) | User documents and configs |
| `/@var_log` | `/var/log` | Excluded | Preserves logs across root rollbacks |
| `/@snapshots` | `/.snapshots` | N/A (stores snapshots) | Read-only snapshots |

---

## 3. Dual-Layer Atomic Recovery

1. **Layer 1 — NixOS Generations (`systemd-boot`):** Every `nixos-rebuild switch` creates a new bootable generation pinned to `flake.lock`. If a kernel or service update fails to boot, selecting the previous generation in `systemd-boot` restores the exact prior system in one reboot.
2. **Layer 2 — Btrfs Snapshots (`snapper` / `btrbk`):** Protects `/home` and mutable `/var` state against accidental deletion, bad app migrations, or agent-induced file corruption.
3. **Pre-Update Gate:** `sam-authorityd` refuses to apply a system update unless a pre-update Btrfs snapshot succeeds and $\ge 15\%$ free space is available.
