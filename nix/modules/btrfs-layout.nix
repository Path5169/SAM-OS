{ config, lib, ... }:

{
  # Btrfs subvolume layout for dual-layer recovery (NixOS generations + Btrfs CoW snapshots)
  # Note: Only used when deploying to a dedicated virtual disk or authorized target volume.
  fileSystems."/" = lib.mkDefault {
    device = "/dev/disk/by-label/SAMOS_ROOT";
    fsType = "btrfs";
    options = [ "subvol=@" "compress=zstd:3" "noatime" ];
  };

  fileSystems."/nix" = lib.mkDefault {
    device = "/dev/disk/by-label/SAMOS_ROOT";
    fsType = "btrfs";
    options = [ "subvol=@nix" "compress=zstd:3" "noatime" ];
  };

  fileSystems."/home" = lib.mkDefault {
    device = "/dev/disk/by-label/SAMOS_ROOT";
    fsType = "btrfs";
    options = [ "subvol=@home" "compress=zstd:3" "noatime" ];
  };

  fileSystems."/var/log" = lib.mkDefault {
    device = "/dev/disk/by-label/SAMOS_ROOT";
    fsType = "btrfs";
    options = [ "subvol=@var_log" "compress=zstd:3" "noatime" ];
  };

  fileSystems."/.snapshots" = lib.mkDefault {
    device = "/dev/disk/by-label/SAMOS_ROOT";
    fsType = "btrfs";
    options = [ "subvol=@snapshots" "compress=zstd:3" "noatime" ];
  };

  services.btrfs.autoScrub = {
    enable = true;
    interval = "monthly";
  };
}
