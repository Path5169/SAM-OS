{ config, pkgs, lib, ... }:

{
  # Target Hardware: Intel Core 5 210H + Intel iGPU + NVIDIA RTX 4050 (6 GB)
  # + Realtek RTL8852BE-VT Wi-Fi 6 + Intel SOF Audio
  boot.initrd.availableKernelModules = [ "xhci_pci" "nvme" "usb_storage" "sd_mod" ];
  boot.kernelModules = [ "kvm-intel" "rtw89_8852be" ];

  hardware.enableRedistributableFirmware = true;
  hardware.cpu.intel.updateMicrocode = true;
  services.thermald.enable = true;
  services.power-profiles-daemon.enable = true;

  # Intel SOF Audio firmware for Raptor Lake / Series 2 mobile
  hardware.firmware = [ pkgs.sof-firmware pkgs.linux-firmware ];

  # Graphics & Hybrid PRIME Offload (iGPU primary for Wayland compositor; RTX 4050 for compute/offload)
  hardware.graphics = {
    enable = true;
    enable32Bit = true;
  };

  services.xserver.videoDrivers = [ "nvidia" ];
  hardware.nvidia = {
    modesetting.enable = true;
    open = true; # RTX 4050 Ada Lovelace uses dual-licensed MIT/GPLv2 open kernel modules
    powerManagement.enable = true;
    powerManagement.finegrained = true; # RTD3 D3cold when dGPU is idle
    nvidiaSettings = true;
    prime = {
      offload = {
        enable = true;
        enableOffloadCmd = true;
      };
      # Bus IDs must be verified via `lspci` during Live USB boot before physical install
      intelBusId = lib.mkDefault "PCI:0:2:0";
      nvidiaBusId = lib.mkDefault "PCI:1:0:0";
    };
  };

  hardware.bluetooth.enable = true;
  hardware.bluetooth.powerOnBoot = true;
}
