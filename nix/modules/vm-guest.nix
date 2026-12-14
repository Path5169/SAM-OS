{ config, pkgs, ... }:

{
  # QEMU/KVM Guest configuration for safe local testing
  services.qemuGuest.enable = true;
  services.spice-vdagentd.enable = true;

  virtualisation.vmVariant = {
    virtualisation = {
      memorySize = 4096;
      cores = 4;
      diskSize = 20480;
      graphics = true;
    };
  };
}
